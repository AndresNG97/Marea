use std::path::Path;

use anyhow::{Context, Result, ensure};
use image::{ImageBuffer, Rgb, RgbImage, imageops::FilterType};
use marea_core::{ports::VideoInspector, wallpaper::VideoInfo};
use windows::Win32::Media::MediaFoundation::*;

use crate::{
    decoder::{VideoDecoder, open_reader, read_info},
    gpu::Gpu,
};

const THUMBNAIL_WIDTH: u32 = 640;
const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

pub struct MediaFoundationInspector;

impl VideoInspector for MediaFoundationInspector {
    /// Decodes a real frame on the GPU: the only proof that the engine will be able to play it.
    fn inspect(&self, video: &Path) -> Result<VideoInfo> {
        let mut decoder = VideoDecoder::open(&Gpu::new()?, video)?;
        decoder.next_frame()?.context("El vídeo está vacío")?;
        Ok(decoder.info)
    }

    fn save_thumbnail(&self, video: &Path, thumbnail: &Path) -> Result<()> {
        unsafe {
            Gpu::new()?; // starts Media Foundation on this thread
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 1)?;
            let attributes = attributes.unwrap();
            attributes.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
            let reader = open_reader(video, &attributes)?;
            let wanted = MFCreateMediaType()?;
            wanted.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            wanted.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            reader.SetCurrentMediaType(VIDEO, None, &wanted)?;
            let info = read_info(&reader)?;

            // The very first frames are often a fade from black.
            let mut picture = None;
            for _ in 0..(info.fps * 1.5) as usize + 1 {
                let (mut flags, mut sample) = (0u32, None);
                reader.ReadSample(VIDEO, 0, None, Some(&mut flags), None, Some(&mut sample))?;
                picture = sample.or(picture);
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    break;
                }
            }
            let buffer = picture.context("El vídeo está vacío")?.ConvertToContiguousBuffer()?;
            let (mut data, mut length) = (std::ptr::null_mut(), 0);
            buffer.Lock(&mut data, None, Some(&mut length))?;
            let pixels = std::slice::from_raw_parts(data, length as usize).to_vec();
            buffer.Unlock()?;

            let stride = info.width as usize * 4;
            ensure!(pixels.len() >= stride * info.height as usize, "Fotograma incompleto");
            let full: RgbImage = ImageBuffer::from_fn(info.width, info.height, |x, y| {
                let at = y as usize * stride + x as usize * 4;
                Rgb([pixels[at + 2], pixels[at + 1], pixels[at]])
            });
            let height = (THUMBNAIL_WIDTH * info.height / info.width).max(1);
            image::imageops::resize(&full, THUMBNAIL_WIDTH, height, FilterType::Triangle)
                .save(thumbnail)
                .context("No se pudo guardar la miniatura")
        }
    }
}
