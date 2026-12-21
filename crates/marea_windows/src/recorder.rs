//! Captures a window into a seamless H.264 loop without the frames ever leaving the GPU.

use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};
use marea_core::ports::Progress;
use windows::{
    Graphics::{
        Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession},
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        SizeInt32,
    },
    Win32::{
        Foundation::HWND,
        Graphics::{
            Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, D3D11_SRV_DIMENSION_TEXTURE2D},
            Direct3D11::*,
            Dxgi::{Common::*, IDXGIDevice},
        },
        Media::MediaFoundation::*,
        System::WinRT::{
            Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
            Graphics::Capture::IGraphicsCaptureItemInterop,
        },
    },
    core::{Interface, PCWSTR, factory},
};

use crate::{
    gpu::{Gpu, pack},
    wide,
};

/// The last second of the capture melts into the first one.
const BLEND_SECONDS: u32 = 1;
/// Required by the format but ignored: quality rules.
const NOMINAL_BITRATE: u32 = 24_000_000;
const STALL_LIMIT: Duration = Duration::from_secs(5);

pub struct LoopSettings {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub seconds: u32,
    pub quality: u32,
}

pub fn record_loop(window: HWND, output: &Path, settings: &LoopSettings, progress: Progress) -> Result<()> {
    let gpu = Gpu::new()?;
    let mut capture = WindowCapture::start(&gpu, window, settings)?;
    let converter = Converter::new(&gpu, settings)?;
    let encoder = Encoder::new(&gpu, output, settings)?;

    let blend = (BLEND_SECONDS * settings.fps) as usize;
    let length = (settings.seconds * settings.fps) as usize;
    let mut head: Vec<ID3D11Texture2D> = Vec::with_capacity(blend);
    for index in 0..length + blend {
        let picture = capture.next()?;
        if index < blend {
            head.push(capture.keep(&picture)?);
            continue;
        }
        let melt = (index + 1).checked_sub(length + 1).map(|k| (&head[k], (k + 1) as f32 / (blend + 1) as f32));
        encoder.write(&converter.convert(&picture, melt)?, index - blend)?;
        if !progress(index as f32 / (length + blend) as f32) {
            bail!("Grabación cancelada");
        }
    }
    encoder.finish()
}

/// Delivers exactly `fps` pictures per second of real time.
struct WindowCapture {
    gpu: Gpu,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    current: ID3D11Texture2D,
    interval: f64,
    /// Time of the last accepted picture.
    last_time: Option<f64>,
    /// Repeats still owed for intervals in which nothing new was drawn.
    pending: u32,
}

impl WindowCapture {
    fn start(gpu: &Gpu, window: HWND, settings: &LoopSettings) -> Result<Self> {
        unsafe {
            let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
            let item: GraphicsCaptureItem = interop.CreateForWindow(window).context("No se pudo capturar la escena")?;
            let device: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&gpu.device.cast::<IDXGIDevice>()?)?.cast()?;
            let size = SizeInt32 { Width: settings.width as i32, Height: settings.height as i32 };
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&device, DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, size)?;
            let session = pool.CreateCaptureSession(&item)?;
            session.SetIsCursorCaptureEnabled(false)?;
            let _ = session.SetIsBorderRequired(false);
            session.StartCapture()?;
            let current = gpu.texture(&picture_description(settings.width, settings.height))?;
            Ok(Self {
                gpu: gpu.clone(),
                pool,
                session,
                current,
                interval: 1.0 / settings.fps as f64,
                last_time: None,
                pending: 0,
            })
        }
    }

    /// The same texture every time, with new contents.
    fn next(&mut self) -> Result<ID3D11Texture2D> {
        if self.pending > 0 {
            self.pending -= 1;
            return Ok(self.current.clone());
        }
        let waiting = Instant::now();
        loop {
            if let Ok(frame) = self.pool.TryGetNextFrame() {
                let time = frame.SystemRelativeTime()?.Duration as f64 / 1e7;
                // The compositor delivers with jitter; whole intervals are what count.
                let steps = self.last_time.map_or(1, |last| ((time - last) / self.interval).round() as i64);
                if steps >= 1 {
                    self.last_time = Some(time);
                    self.pending = (steps - 1).min(10) as u32;
                    let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
                    unsafe {
                        let texture: ID3D11Texture2D = access.GetInterface()?;
                        self.gpu.context.CopyResource(&self.current, &texture);
                    }
                    frame.Close()?;
                    return Ok(self.current.clone());
                }
                frame.Close()?;
            }
            if waiting.elapsed() > STALL_LIMIT {
                bail!("La escena dejó de dibujarse durante la grabación");
            }
            thread::sleep(Duration::from_millis(2));
        }
    }

    fn keep(&self, picture: &ID3D11Texture2D) -> Result<ID3D11Texture2D> {
        let copy = self.gpu.texture(&Gpu::describe(picture))?;
        unsafe { self.gpu.context.CopyResource(&copy, picture) };
        Ok(copy)
    }
}

impl Drop for WindowCapture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

fn picture_description(width: u32, height: u32) -> D3D11_TEXTURE2D_DESC {
    D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        ..Default::default()
    }
}

#[repr(C)]
struct BlendConstants {
    uv_transform: [f32; 4],
    blend: [f32; 4],
}

/// RGB to NV12 (BT.709), optionally mixing in a second picture.
struct Converter {
    gpu: Gpu,
    width: u32,
    height: u32,
    vertex: ID3D11VertexShader,
    luma: ID3D11PixelShader,
    chroma: ID3D11PixelShader,
    sampler: ID3D11SamplerState,
    constants: ID3D11Buffer,
}

impl Converter {
    fn new(gpu: &Gpu, settings: &LoopSettings) -> Result<Self> {
        Ok(Self {
            width: settings.width,
            height: settings.height,
            vertex: gpu.vertex_shader(include_bytes!(concat!(env!("OUT_DIR"), "/vs_main.cso")))?,
            luma: gpu.pixel_shader(include_bytes!(concat!(env!("OUT_DIR"), "/ps_luma.cso")))?,
            chroma: gpu.pixel_shader(include_bytes!(concat!(env!("OUT_DIR"), "/ps_chroma.cso")))?,
            sampler: gpu.linear_sampler()?,
            constants: gpu.constants::<BlendConstants>()?,
            gpu: gpu.clone(),
        })
    }

    fn convert(&self, picture: &ID3D11Texture2D, melt: Option<(&ID3D11Texture2D, f32)>) -> Result<ID3D11Texture2D> {
        let output = self.gpu.texture(&D3D11_TEXTURE2D_DESC {
            Format: DXGI_FORMAT_NV12,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..picture_description(self.width, self.height)
        })?;
        let (second, weight) = melt.unwrap_or((picture, 0.0));
        let constants = BlendConstants { uv_transform: [1.0, 1.0, 0.0, 0.0], blend: [weight, 0.0, 0.0, 0.0] };
        unsafe {
            let context = &self.gpu.context;
            context.UpdateSubresource(&self.constants, 0, None, &constants as *const _ as *const _, 0, 0);
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(&self.vertex, None);
            context.VSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            context.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            context.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            context.PSSetShaderResources(0, Some(&[Some(self.view(picture)?), Some(self.view(second)?)]));
            for (format, shader, divisor) in
                [(DXGI_FORMAT_R8_UNORM, &self.luma, 1.0), (DXGI_FORMAT_R8G8_UNORM, &self.chroma, 2.0)]
            {
                context.OMSetRenderTargets(Some(&[Some(self.target(&output, format)?)]), None);
                context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                    Width: self.width as f32 / divisor,
                    Height: self.height as f32 / divisor,
                    MaxDepth: 1.0,
                    ..Default::default()
                }]));
                context.PSSetShader(shader, None);
                context.Draw(3, 0);
            }
            context.OMSetRenderTargets(None, None);
            context.PSSetShaderResources(0, Some(&[None, None]));
        }
        Ok(output)
    }

    fn view(&self, texture: &ID3D11Texture2D) -> Result<ID3D11ShaderResourceView> {
        let description = D3D11_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1 } },
        };
        let mut view = None;
        unsafe { self.gpu.device.CreateShaderResourceView(texture, Some(&description), Some(&mut view))? };
        Ok(view.unwrap())
    }

    fn target(&self, texture: &ID3D11Texture2D, format: DXGI_FORMAT) -> Result<ID3D11RenderTargetView> {
        let description = D3D11_RENDER_TARGET_VIEW_DESC {
            Format: format,
            ViewDimension: D3D11_RTV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_RENDER_TARGET_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_RTV { MipSlice: 0 } },
        };
        let mut target = None;
        unsafe { self.gpu.device.CreateRenderTargetView(texture, Some(&description), Some(&mut target))? };
        Ok(target.unwrap())
    }
}

struct Encoder {
    writer: IMFSinkWriter,
    stream: u32,
    fps: u32,
}

impl Encoder {
    fn new(gpu: &Gpu, output: &Path, settings: &LoopSettings) -> Result<Self> {
        unsafe {
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 3)?;
            let attributes = attributes.unwrap();
            attributes.SetUnknown(&MF_SINK_WRITER_D3D_MANAGER, &gpu.media)?;
            attributes.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            attributes.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
            let url = wide(output);
            let writer = MFCreateSinkWriterFromURL(PCWSTR(url.as_ptr()), None, &attributes)?;

            let video_type = |subtype| -> Result<IMFMediaType> {
                let media_type = MFCreateMediaType()?;
                media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                media_type.SetGUID(&MF_MT_SUBTYPE, subtype)?;
                media_type.SetUINT64(&MF_MT_FRAME_SIZE, pack(settings.width, settings.height))?;
                media_type.SetUINT64(&MF_MT_FRAME_RATE, pack(settings.fps, 1))?;
                media_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
                media_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                media_type.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
                media_type.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
                media_type.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
                media_type.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
                Ok(media_type)
            };
            let encoded = video_type(&MFVideoFormat_H264)?;
            encoded.SetUINT32(&MF_MT_AVG_BITRATE, NOMINAL_BITRATE)?;
            encoded.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
            let stream = writer.AddStream(&encoded)?;
            // A target bitrate starves the first picture, which would flicker on every lap.
            let mut tuning = None;
            MFCreateAttributes(&mut tuning, 2)?;
            let tuning = tuning.unwrap();
            tuning.SetUINT32(&CODECAPI_AVEncCommonRateControlMode, eAVEncCommonRateControlMode_Quality.0 as u32)?;
            tuning.SetUINT32(&CODECAPI_AVEncCommonQuality, settings.quality.clamp(1, 100))?;
            writer
                .SetInputMediaType(stream, &video_type(&MFVideoFormat_NV12)?, &tuning)
                .context("La gráfica no puede codificar vídeo a este tamaño")?;
            writer.BeginWriting()?;
            Ok(Self { writer, stream, fps: settings.fps })
        }
    }

    fn write(&self, texture: &ID3D11Texture2D, index: usize) -> Result<()> {
        let ticks = |i: usize| i as i64 * 10_000_000 / self.fps as i64;
        unsafe {
            let buffer = MFCreateDXGISurfaceBuffer(&ID3D11Texture2D::IID, texture, 0, false)?;
            buffer.SetCurrentLength(buffer.cast::<IMF2DBuffer>()?.GetContiguousLength()?)?;
            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(ticks(index))?;
            sample.SetSampleDuration(ticks(index + 1) - ticks(index))?;
            self.writer.WriteSample(self.stream, &sample).context("Falló la codificación del vídeo")
        }
    }

    fn finish(self) -> Result<()> {
        unsafe { self.writer.Finalize().context("No se pudo cerrar el vídeo") }
    }
}
