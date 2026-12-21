use anyhow::{Context, Result};
use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0},
            Direct3D11::*,
            Dxgi::IDXGIDevice3,
        },
        Media::MediaFoundation::*,
        System::Com::{COINIT_MULTITHREADED, CoInitializeEx},
    },
    core::Interface,
};

/// One Direct3D device shared by the video decoder, the encoder and the renderer,
/// so frames never leave video memory.
#[derive(Clone)]
pub struct Gpu {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    pub media: IMFDXGIDeviceManager,
}

impl Gpu {
    pub fn new() -> Result<Self> {
        unsafe {
            // Already initialised with another mode is fine: Media Foundation works in both.
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_LITE).context("Media Foundation no está disponible")?;
            let (mut device, mut context) = (None, None);
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .context("No se pudo abrir la tarjeta gráfica")?;
            let (device, context) = (device.unwrap(), context.unwrap());
            let _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);

            let (mut token, mut media) = (0, None);
            MFCreateDXGIDeviceManager(&mut token, &mut media)?;
            let media = media.unwrap();
            media.ResetDevice(&device, token)?;
            Ok(Self { device, context, media })
        }
    }

    pub fn is_lost(&self) -> bool {
        unsafe { self.device.GetDeviceRemovedReason().is_err() }
    }

    /// Gives cached video memory back while nothing is being shown.
    pub fn trim(&self) {
        unsafe {
            self.context.ClearState();
            self.context.Flush();
            if let Ok(device) = self.device.cast::<IDXGIDevice3>() {
                device.Trim();
            }
        }
    }

    pub fn pixel_shader(&self, code: &[u8]) -> Result<ID3D11PixelShader> {
        let mut shader = None;
        unsafe { self.device.CreatePixelShader(code, None, Some(&mut shader))? };
        Ok(shader.unwrap())
    }

    pub fn vertex_shader(&self, code: &[u8]) -> Result<ID3D11VertexShader> {
        let mut shader = None;
        unsafe { self.device.CreateVertexShader(code, None, Some(&mut shader))? };
        Ok(shader.unwrap())
    }

    pub fn linear_sampler(&self) -> Result<ID3D11SamplerState> {
        let description = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT,
            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            MaxLOD: f32::MAX,
            ..Default::default()
        };
        let mut sampler = None;
        unsafe { self.device.CreateSamplerState(&description, Some(&mut sampler))? };
        Ok(sampler.unwrap())
    }

    /// `T` must be plain floats with a size that is a multiple of 16 bytes.
    pub fn constants<T>(&self) -> Result<ID3D11Buffer> {
        let description = D3D11_BUFFER_DESC {
            ByteWidth: size_of::<T>() as u32,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let mut buffer = None;
        unsafe { self.device.CreateBuffer(&description, None, Some(&mut buffer))? };
        Ok(buffer.unwrap())
    }

    pub fn texture(&self, description: &D3D11_TEXTURE2D_DESC) -> Result<ID3D11Texture2D> {
        let mut texture = None;
        unsafe { self.device.CreateTexture2D(description, None, Some(&mut texture)).context("Falta memoria de vídeo")? };
        Ok(texture.unwrap())
    }

    pub fn describe(texture: &ID3D11Texture2D) -> D3D11_TEXTURE2D_DESC {
        let mut description = D3D11_TEXTURE2D_DESC::default();
        unsafe { texture.GetDesc(&mut description) };
        description
    }
}

pub fn pack(high: u32, low: u32) -> u64 {
    (high as u64) << 32 | low as u64
}

pub fn unpack(value: u64) -> (u32, u32) {
    ((value >> 32) as u32, value as u32)
}
