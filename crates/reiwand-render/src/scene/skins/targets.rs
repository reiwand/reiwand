use super::{DEPTH, FORMAT, RAW};
use crate::Renderer;
use crate::texture::{GpuImage, create_texture, create_viewed, gpu_image, next_id};
use wgpu::TextureUsages as U;

impl Renderer {
    pub(crate) fn skin_format(&self, looks: u8) -> wgpu::TextureFormat {
        if looks >= 2 && !self.reads_srgb_through_views() { RAW } else { FORMAT }
    }

    pub(crate) fn skin_targets(
        &self,
        size: (u32, u32),
        looks: u8,
    ) -> (GpuImage, GpuImage, wgpu::TextureView) {
        let usage = U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC;
        let viewed = self.reads_srgb_through_views();
        let formats = (self.skin_format(looks), if viewed { &[RAW][..] } else { &[] });
        let image = gpu_image(create_viewed(&self.device, "reiwand-render skin", size, formats, usage));
        let seen = wgpu::TextureViewDescriptor { format: Some(RAW), ..Default::default() };
        let raw = match viewed {
            true => GpuImage {
                view: image.texture.create_view(&seen),
                id: next_id(),
                format: RAW,
                ..image.clone()
            },
            false => image.clone(),
        };
        let depth =
            create_texture(&self.device, "reiwand-render skin depth", size, DEPTH, U::RENDER_ATTACHMENT);
        (image, raw, depth.create_view(&Default::default()))
    }
}
