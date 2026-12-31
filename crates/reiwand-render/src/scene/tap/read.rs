use super::{Held, LayerStage};
use crate::{RenderError, Renderer};
use image::{DynamicImage, ImageBuffer, Rgba};
use std::sync::Arc;
use std::sync::atomic::AtomicU8;
use wgpu::TextureFormat as F;

impl Renderer {
    pub(crate) fn tapped(&self, view: &mut super::super::SceneView) -> Result<Vec<LayerStage>, RenderError> {
        let taps = std::mem::take(&mut view.taps);
        let mut stages = Vec::new();
        for t in taps.taken {
            let texture = match &t.held {
                Held::Image(texture) => Some(texture.clone()),
                Held::Copy(id) => view.caches.get(id).map(|c| c.tex.texture.clone()),
            };
            let Some(texture) = texture else { continue };
            let picture = self.read_texture(&texture)?;
            if let Held::Copy(id) = t.held
                && let Some(c) = view.caches.remove(&id)
            {
                view.pool.give(c.tex);
            }
            let format = format!("{:?}", texture.format());
            stages.push(LayerStage { name: t.name, straight: t.straight, format, picture });
        }
        Ok(stages)
    }

    fn read_texture(&self, texture: &wgpu::Texture) -> Result<Option<DynamicImage>, RenderError> {
        let bytes = match texture.format() {
            F::Rgba8Unorm | F::Rgba8UnormSrgb | F::Bgra8Unorm | F::Bgra8UnormSrgb => 4,
            F::Rgba16Float | F::Rgba16Unorm => 8,
            _ => return Ok(None),
        };
        if !texture.usage().contains(wgpu::TextureUsages::COPY_SRC) {
            return Ok(None);
        }
        let (w, h) = (texture.width(), texture.height());
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let stride = (w * bytes).div_ceil(align) * align;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("reiwand-render layer stage"),
            size: u64::from(stride) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let layout =
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: Some(h) };
        let to = wgpu::TexelCopyBufferInfo { buffer: &buffer, layout };
        encoder.copy_texture_to_buffer(texture.as_image_copy(), to, texture.size());
        let done = self.queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        self.map(&slice, &Arc::new(AtomicU8::new(0)), done)?;
        let rows: Vec<u8> = {
            let mapped = slice.get_mapped_range().map_err(|e| RenderError::Readback(e.to_string()))?;
            let row = (w * bytes) as usize;
            mapped.chunks_exact(stride as usize).flat_map(|r| r[..row].to_vec()).collect()
        };
        buffer.unmap();
        Ok(picture(texture.format(), (w, h), rows))
    }
}

fn picture(format: F, (w, h): (u32, u32), mut rows: Vec<u8>) -> Option<DynamicImage> {
    match format {
        F::Rgba16Float => {
            let half = |c: &[u8; 2]| half::f16::from_le_bytes(*c).to_f32();
            let wide =
                rows.as_chunks::<2>().0.iter().map(|c| (half(c).clamp(0.0, 1.0) * 65535.0).round() as u16);
            ImageBuffer::<Rgba<u16>, _>::from_raw(w, h, wide.collect()).map(DynamicImage::ImageRgba16)
        }
        F::Rgba16Unorm => {
            let wide = rows.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c));
            ImageBuffer::<Rgba<u16>, _>::from_raw(w, h, wide.collect()).map(DynamicImage::ImageRgba16)
        }
        F::Bgra8Unorm | F::Bgra8UnormSrgb => {
            rows.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
            image::RgbaImage::from_raw(w, h, rows).map(DynamicImage::ImageRgba8)
        }
        _ => image::RgbaImage::from_raw(w, h, rows).map(DynamicImage::ImageRgba8),
    }
}

#[cfg(test)]
mod tests {
    use super::picture;
    use wgpu::TextureFormat as F;

    #[test]
    fn stored_texels_are_written_as_they_are_and_floats_are_clipped_to_sixteen_bits() {
        let eight = picture(F::Bgra8UnormSrgb, (1, 1), vec![10, 20, 30, 40]).unwrap();
        assert_eq!(eight.to_rgba8().into_raw(), [30, 20, 10, 40]);
        let one = half::f16::from_f32(1.0).to_le_bytes();
        let over = half::f16::from_f32(2.5).to_le_bytes();
        let zero = half::f16::from_f32(0.0).to_le_bytes();
        let quarter = half::f16::from_f32(0.25).to_le_bytes();
        let texel = [one, over, zero, quarter].concat();
        let wide = picture(F::Rgba16Float, (1, 1), texel).unwrap();
        assert_eq!(wide.to_rgba16().into_raw(), [65535, 65535, 0, 16384]);
        let whole = picture(F::Rgba16Unorm, (1, 1), vec![1, 0, 0, 1, 255, 255, 2, 3]).unwrap();
        assert_eq!(whole.to_rgba16().into_raw(), [1, 256, 65535, 770]);
    }
}
