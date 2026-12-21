use std::path::Path;

use anyhow::{Context, Result, bail};
use marea_core::wallpaper::VideoInfo;
use windows::{
    Win32::{
        Graphics::{
            Direct3D11::*,
            Dxgi::Common::DXGI_FORMAT_NV12,
        },
        Media::MediaFoundation::*,
        System::Com::StructuredStorage::PROPVARIANT,
    },
    core::{GUID, Interface, PCWSTR},
};

use crate::{
    gpu::{Gpu, unpack},
    wide,
};

const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const TICKS_PER_SECOND: f64 = 10_000_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorSpace {
    pub kr: f32,
    pub kb: f32,
    pub full_range: bool,
}

/// A decoded picture, still in video memory. Holding it keeps its decoder slot busy.
pub struct Frame {
    pub texture: ID3D11Texture2D,
    pub slice: u32,
    /// Presentation time in seconds, counted from the start of the file.
    pub time: f64,
    pub duration: f64,
    _sample: IMFSample,
}

pub struct VideoDecoder {
    reader: IMFSourceReader,
    gpu: Gpu,
    pub info: VideoInfo,
    pub color: ColorSpace,
}

impl VideoDecoder {
    pub fn open(gpu: &Gpu, path: &Path) -> Result<Self> {
        unsafe {
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 5)?;
            let attributes = attributes.unwrap();
            attributes.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, &gpu.media)?;
            attributes.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            attributes.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
            attributes.SetUINT32(&MF_SOURCE_READER_D3D11_BIND_FLAGS, D3D11_BIND_SHADER_RESOURCE.0 as u32)?;
            let reader = open_reader(path, &attributes)?;
            let wanted = MFCreateMediaType()?;
            wanted.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            wanted.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)?;
            reader
                .SetCurrentMediaType(VIDEO, None, &wanted)
                .context("Windows no tiene el códec de este vídeo")?;
            let info = read_info(&reader)?;
            let color = read_color(&reader.GetCurrentMediaType(VIDEO)?, info.height);
            Ok(Self { reader, gpu: gpu.clone(), info, color })
        }
    }

    /// `None` at the end of the file.
    pub fn next_frame(&mut self) -> Result<Option<Frame>> {
        loop {
            let (mut flags, mut time, mut sample) = (0u32, 0i64, None);
            unsafe {
                self.reader.ReadSample(VIDEO, 0, None, Some(&mut flags), Some(&mut time), Some(&mut sample))?;
            }
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                bail!("El vídeo está dañado");
            }
            if let Some(sample) = sample {
                return self.frame(sample, time).map(Some);
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                return Ok(None);
            }
        }
    }

    pub fn seek(&mut self, seconds: f64) -> Result<()> {
        let position = PROPVARIANT::from((seconds * TICKS_PER_SECOND) as i64);
        unsafe { self.reader.SetCurrentPosition(&GUID::zeroed(), &position)? };
        Ok(())
    }

    fn frame(&self, sample: IMFSample, time: i64) -> Result<Frame> {
        unsafe {
            let buffer: IMFDXGIBuffer = sample.GetBufferByIndex(0)?.cast().context("El vídeo no se decodifica en la gráfica")?;
            let mut texture: Option<ID3D11Texture2D> = None;
            buffer.GetResource(&ID3D11Texture2D::IID, &mut texture as *mut _ as *mut _)?;
            let (texture, slice) = self.readable(texture.unwrap(), buffer.GetSubresourceIndex()?)?;
            let duration = sample.GetSampleDuration().ok().filter(|d| *d > 0).map(|d| d as f64 / TICKS_PER_SECOND);
            Ok(Frame {
                texture,
                slice,
                time: time as f64 / TICKS_PER_SECOND,
                duration: duration.unwrap_or(1.0 / self.info.fps.max(1.0) as f64),
                _sample: sample,
            })
        }
    }

    /// Some drivers refuse to let shaders read decoder surfaces; those need one copy.
    fn readable(&self, texture: ID3D11Texture2D, slice: u32) -> Result<(ID3D11Texture2D, u32)> {
        let description = Gpu::describe(&texture);
        if description.BindFlags & D3D11_BIND_SHADER_RESOURCE.0 as u32 != 0 {
            return Ok((texture, slice));
        }
        let copy = self.gpu.texture(&D3D11_TEXTURE2D_DESC {
            Format: DXGI_FORMAT_NV12,
            ArraySize: 1,
            MipLevels: 1,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
            ..description
        })?;
        unsafe { self.gpu.context.CopySubresourceRegion(&copy, 0, 0, 0, 0, &texture, slice, None) };
        Ok((copy, 0))
    }
}

/// Opens a file with only its video track selected.
pub(crate) fn open_reader(path: &Path, attributes: &IMFAttributes) -> Result<IMFSourceReader> {
    unsafe {
        let url = wide(path);
        let reader = MFCreateSourceReaderFromURL(PCWSTR(url.as_ptr()), attributes)
            .with_context(|| format!("No se pudo abrir {}", path.display()))?;
        reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        reader.SetStreamSelection(VIDEO, true).context("El archivo no contiene vídeo")?;
        Ok(reader)
    }
}

pub(crate) fn read_info(reader: &IMFSourceReader) -> Result<VideoInfo> {
    unsafe {
        let media_type = reader.GetCurrentMediaType(VIDEO)?;
        let (width, height) = unpack(media_type.GetUINT64(&MF_MT_FRAME_SIZE)?);
        let (numerator, denominator) = media_type.GetUINT64(&MF_MT_FRAME_RATE).map(unpack).unwrap_or((30, 1));
        let duration = reader
            .GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
            .ok()
            .and_then(|v| u64::try_from(&v).ok())
            .unwrap_or(0);
        Ok(VideoInfo {
            width,
            height,
            fps: if numerator == 0 { 30.0 } else { numerator as f32 / denominator.max(1) as f32 },
            seconds: (duration as f64 / TICKS_PER_SECOND) as f32,
        })
    }
}

// The names come from the Windows headers.
#[allow(non_upper_case_globals)]
fn read_color(media_type: &IMFMediaType, height: u32) -> ColorSpace {
    let read = |key| unsafe { media_type.GetUINT32(key).unwrap_or(0) as i32 };
    let (kr, kb) = match MFVideoTransferMatrix(read(&MF_MT_YUV_MATRIX)) {
        MFVideoTransferMatrix_BT601 => (0.299, 0.114),
        MFVideoTransferMatrix_BT2020_10 | MFVideoTransferMatrix_BT2020_12 => (0.2627, 0.0593),
        MFVideoTransferMatrix_BT709 => (0.2126, 0.0722),
        _ if height < 720 => (0.299, 0.114),
        _ => (0.2126, 0.0722),
    };
    ColorSpace { kr, kb, full_range: read(&MF_MT_VIDEO_NOMINAL_RANGE) == MFNominalRange_0_255.0 }
}
