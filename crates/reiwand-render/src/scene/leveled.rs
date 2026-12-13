use super::{Image, Pixels};
use crate::Renderer;
use crate::texture::cropped;
use reiwand_scene::Asset;
use std::sync::Arc;
use wgpu::TextureUsages as U;

pub(super) fn levels(
    asset: &Asset,
    (w, h): (u32, u32),
    mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<Vec<image::RgbaImage>, String> {
    let mut levels = Vec::with_capacity(asset.levels.own().len());
    for (k, file) in (1u32..).zip(asset.levels.own()) {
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
    Ok(levels)
}

pub(crate) fn held(
    asset: Asset,
    size: (u32, u32),
    files: Vec<Vec<u8>>,
) -> impl Fn() -> Option<Vec<image::RgbaImage>> + Send + Sync + 'static {
    move || {
        let mut next = files.iter();
        levels(&asset, size, |file| next.next().cloned().ok_or_else(|| file.to_owned())).ok()
    }
}

pub fn own_levels(
    asset: &Asset,
    pixels: Arc<Pixels>,
    mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<Arc<Pixels>, String> {
    let own = asset.levels.own();
    if own.is_empty() {
        return Ok(pixels);
    }
    let size = pixels.size();
    if own.len() as u32 >= 32 - size.0.max(size.1).leading_zeros() {
        return Err(format!("{} has more levels than its size allows", asset.path));
    }
    if pixels.late() {
        let files: Vec<_> = own.iter().map(|file| read(file)).collect::<Result<_, String>>()?;
        return Ok(Pixels::over(pixels, own.len(), held(asset.clone(), size, files)));
    }
    let image = pixels.image().ok_or_else(|| format!("{} cannot be read again", asset.path))?;
    Ok(Pixels::leveled(image, levels(asset, size, read)?))
}

impl Renderer {
    pub(crate) fn leveled(&self, image: &Image, pixels: &Pixels) -> Image {
        let (source, natural) = &**image;
        let (w, h) = source.size();
        let format = crate::packed::drawable(source.texture.format());
        let levels = pixels.levels();
        let count = 1 + levels.len() as u32;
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
        for (k, level) in (1u32..).zip(&levels) {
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
