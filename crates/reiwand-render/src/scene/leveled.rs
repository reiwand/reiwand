use super::{Image, Pixels};
use crate::Renderer;
use crate::texture::cropped;
use reiwand_scene::Asset;
use std::sync::Arc;
use wgpu::TextureUsages as U;

pub fn own_levels(
    asset: &Asset,
    pixels: Arc<Pixels>,
    mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<Arc<Pixels>, String> {
    let own = asset.levels.own();
    if own.is_empty() {
        return Ok(pixels);
    }
    let image = pixels.image().ok_or_else(|| format!("{} cannot be read again", asset.path))?;
    let (w, h) = image.dimensions();
    if own.len() as u32 >= 32 - w.max(h).leading_zeros() {
        return Err(format!("{} has more levels than its size allows", asset.path));
    }
    let mut levels = Vec::with_capacity(own.len());
    for (k, file) in (1u32..).zip(own) {
        let reader = image::ImageReader::new(std::io::Cursor::new(read(file)?));
        let level = crate::decode_asset(reader, crate::picture_limits(), asset.linear)
            .map_err(|e| format!("{file} {e}"))?;
        let wanted = ((w >> k.min(31)).max(1), (h >> k.min(31)).max(1));
        if level.dimensions() != wanted {
            let (a, b) = level.dimensions();
            return Err(format!(
                "{file} is {a}x{b}, level {k} of {} must be {}x{}",
                asset.path, wanted.0, wanted.1
            ));
        }
        levels.push(level);
    }
    Ok(Pixels::leveled(image, levels))
}

impl Renderer {
    pub(crate) fn leveled(&self, image: &Image, pixels: &Pixels) -> Image {
        let (source, natural) = &**image;
        let (w, h) = source.size();
        let format = crate::packed::drawable(source.texture.format());
        let count = 1 + pixels.levels().len() as u32;
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("reiwand-scene own levels"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_DST,
            view_formats: &[],
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let to = texture.create_view(&super::mips::level(0));
        self.pipes().shrink(&self.device, &mut encoder, &source.view, &to, format);
        self.queue.submit([encoder.finish()]);
        for (k, level) in (1u32..).zip(pixels.levels()) {
            let (lw, lh) = level.dimensions();
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: k,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                level.as_raw(),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * lw),
                    rows_per_image: Some(lh),
                },
                wgpu::Extent3d { width: lw, height: lh, depth_or_array_layers: 1 },
            );
        }
        Arc::new((cropped(texture, source.crop), *natural))
    }
}
