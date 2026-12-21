use anyhow::{Context, Result};
use marea_core::{geometry::Rect, settings::Fit};
use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::{
            Direct3D::{
                D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, D3D_SRV_DIMENSION_TEXTURE2DARRAY,
            },
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
    },
    core::Interface,
};

use crate::{
    decoder::{ColorSpace, Frame},
    desktop,
    gpu::Gpu,
};

#[repr(C)]
struct FrameConstants {
    uv_transform: [f32; 4],
    to_red: [f32; 4],
    to_green: [f32; 4],
    to_blue: [f32; 4],
}

pub struct FrameRenderer {
    gpu: Gpu,
    vertex: ID3D11VertexShader,
    pixel: ID3D11PixelShader,
    sampler: ID3D11SamplerState,
    constants: ID3D11Buffer,
    /// Views over the decoder's few surfaces, reused for the life of a video.
    views: Vec<(usize, u32, [Option<ID3D11ShaderResourceView>; 2])>,
}

/// The window behind the icons of one monitor.
pub struct Surface {
    window: HWND,
    swap_chain: IDXGISwapChain1,
    width: u32,
    height: u32,
}

/// How a picture is placed: part of the texture to read and part of the screen to paint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub uv_scale: [f32; 2],
    pub uv_offset: [f32; 2],
    pub viewport: [f32; 4],
}

pub fn place(fit: Fit, picture: (f32, f32), screen: (f32, f32)) -> Placement {
    let full = Placement { uv_scale: [1.0; 2], uv_offset: [0.0; 2], viewport: [0.0, 0.0, screen.0, screen.1] };
    let (horizontal, vertical) = (screen.0 / picture.0, screen.1 / picture.1);
    match fit {
        Fit::Stretch => full,
        Fit::Cover => {
            let scale = horizontal.max(vertical);
            let uv_scale = [horizontal / scale, vertical / scale];
            Placement { uv_scale, uv_offset: uv_scale.map(|s| (1.0 - s) / 2.0), ..full }
        }
        Fit::Contain => {
            let scale = horizontal.min(vertical);
            let (w, h) = (picture.0 * scale, picture.1 * scale);
            Placement { viewport: [(screen.0 - w) / 2.0, (screen.1 - h) / 2.0, w, h], ..full }
        }
    }
}

impl FrameRenderer {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        Ok(Self {
            vertex: gpu.vertex_shader(include_bytes!(concat!(env!("OUT_DIR"), "/vs_main.cso")))?,
            pixel: gpu.pixel_shader(include_bytes!(concat!(env!("OUT_DIR"), "/ps_main.cso")))?,
            sampler: gpu.linear_sampler()?,
            constants: gpu.constants::<FrameConstants>()?,
            gpu: gpu.clone(),
            views: Vec::new(),
        })
    }

    /// Must be called when a decoder goes away, or its surfaces would stay in memory.
    pub fn forget_views(&mut self) {
        self.views.clear();
    }

    pub fn draw(&mut self, surface: &Surface, frame: &Frame, picture: (u32, u32), color: ColorSpace, fit: Fit) -> Result<()> {
        let views = self.views_of(frame)?;
        let texture = Gpu::describe(&frame.texture);
        let placement = place(
            fit,
            (picture.0 as f32, picture.1 as f32),
            (surface.width as f32, surface.height as f32),
        );
        // Decoder textures are padded (1080 -> 1088 lines); only the picture is shown.
        let used = [picture.0 as f32 / texture.Width as f32, picture.1 as f32 / texture.Height as f32];
        let [red, green, blue] = color_matrix(color);
        let constants = FrameConstants {
            uv_transform: [
                placement.uv_scale[0] * used[0],
                placement.uv_scale[1] * used[1],
                placement.uv_offset[0] * used[0],
                placement.uv_offset[1] * used[1],
            ],
            to_red: red,
            to_green: green,
            to_blue: blue,
        };
        let [x, y, width, height] = placement.viewport;
        unsafe {
            let context = &self.gpu.context;
            let target = surface.target(&self.gpu)?;
            context.UpdateSubresource(&self.constants, 0, None, &constants as *const _ as *const _, 0, 0);
            if fit == Fit::Contain {
                context.ClearRenderTargetView(&target, &[0.0, 0.0, 0.0, 1.0]);
            }
            context.OMSetRenderTargets(Some(&[Some(target)]), None);
            context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: x,
                TopLeftY: y,
                Width: width,
                Height: height,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(&self.vertex, None);
            context.VSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            context.PSSetShader(&self.pixel, None);
            context.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            context.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            context.PSSetShaderResources(0, Some(&views));
            context.Draw(3, 0);
            context.PSSetShaderResources(0, Some(&[None, None]));
            surface.swap_chain.Present(0, DXGI_PRESENT(0)).ok().context("La pantalla no acepta la imagen")
        }
    }

    fn views_of(&mut self, frame: &Frame) -> Result<[Option<ID3D11ShaderResourceView>; 2]> {
        let key = (frame.texture.as_raw() as usize, frame.slice);
        if let Some((_, _, views)) = self.views.iter().find(|(t, s, _)| (*t, *s) == key) {
            return Ok(views.clone());
        }
        let view = |format| -> Result<Option<ID3D11ShaderResourceView>> {
            let description = D3D11_SHADER_RESOURCE_VIEW_DESC {
                Format: format,
                ViewDimension: D3D_SRV_DIMENSION_TEXTURE2DARRAY,
                Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2DArray: D3D11_TEX2D_ARRAY_SRV {
                        MostDetailedMip: 0,
                        MipLevels: 1,
                        FirstArraySlice: frame.slice,
                        ArraySize: 1,
                    },
                },
            };
            let mut view = None;
            unsafe { self.gpu.device.CreateShaderResourceView(&frame.texture, Some(&description), Some(&mut view))? };
            Ok(view)
        };
        let views = [view(DXGI_FORMAT_R8_UNORM)?, view(DXGI_FORMAT_R8G8_UNORM)?];
        if self.views.len() >= 64 {
            self.views.clear();
        }
        self.views.push((key.0, key.1, views.clone()));
        Ok(views)
    }
}

impl Surface {
    /// `rect` is in virtual screen coordinates.
    pub fn new(gpu: &Gpu, rect: &Rect) -> Result<Self> {
        let window = desktop::create_wallpaper_window(rect)?;
        let created = unsafe {
            let factory: IDXGIFactory2 = gpu.device.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
            factory.CreateSwapChainForHwnd(
                &gpu.device,
                window,
                &DXGI_SWAP_CHAIN_DESC1 {
                    Width: rect.width() as u32,
                    Height: rect.height() as u32,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    Scaling: DXGI_SCALING_STRETCH,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    ..Default::default()
                },
                None,
                None,
            )
        };
        match created {
            Ok(swap_chain) => Ok(Self { window, swap_chain, width: rect.width() as u32, height: rect.height() as u32 }),
            Err(error) => {
                desktop::destroy_window(window);
                Err(error).context("No se pudo dibujar en el escritorio")
            }
        }
    }

    pub fn is_alive(&self) -> bool {
        desktop::window_exists(self.window)
    }

    pub fn show(&self) {
        desktop::show_window(self.window);
    }

    fn target(&self, gpu: &Gpu) -> Result<ID3D11RenderTargetView> {
        unsafe {
            let back: ID3D11Texture2D = self.swap_chain.GetBuffer(0)?;
            let mut target = None;
            gpu.device.CreateRenderTargetView(&back, None, Some(&mut target))?;
            Ok(target.unwrap())
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        desktop::destroy_window(self.window);
    }
}

/// Rows that turn (Y, Cb, Cr, 1) as sampled (0..=1) into red, green and blue.
fn color_matrix(color: ColorSpace) -> [[f32; 4]; 3] {
    let ColorSpace { kr, kb, full_range } = color;
    let kg = 1.0 - kr - kb;
    let (y_scale, y_zero, c_scale) =
        if full_range { (1.0, 0.0, 1.0) } else { (255.0 / 219.0, 16.0 / 255.0, 255.0 / 224.0) };
    let c_zero = 128.0 / 255.0;
    let row = |cb: f32, cr: f32| {
        let (cb, cr) = (cb * c_scale, cr * c_scale);
        [y_scale, cb, cr, -y_zero * y_scale - c_zero * (cb + cr)]
    };
    [
        row(0.0, 2.0 * (1.0 - kr)),
        row(-2.0 * kb * (1.0 - kb) / kg, -2.0 * kr * (1.0 - kr) / kg),
        row(2.0 * (1.0 - kb), 0.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_crops_the_sides_of_a_wider_picture() {
        let p = place(Fit::Cover, (2000.0, 1000.0), (1000.0, 1000.0));
        assert_eq!((p.uv_scale, p.uv_offset), ([0.5, 1.0], [0.25, 0.0]));
    }

    #[test]
    fn contain_centres_the_picture() {
        let p = place(Fit::Contain, (2000.0, 1000.0), (1000.0, 1000.0));
        assert_eq!(p.viewport, [0.0, 250.0, 1000.0, 500.0]);
    }

    #[test]
    fn limited_range_white_and_black_are_exact() {
        let rows = color_matrix(ColorSpace { kr: 0.2126, kb: 0.0722, full_range: false });
        let shade = |y: f32| rows.map(|r| r[0] * y / 255.0 + (r[1] + r[2]) * 128.0 / 255.0 + r[3]);
        for (y, expected) in [(16.0, 0.0), (235.0, 1.0)] {
            for channel in shade(y) {
                assert!((channel - expected).abs() < 1e-4, "{channel} != {expected}");
            }
        }
    }
}
