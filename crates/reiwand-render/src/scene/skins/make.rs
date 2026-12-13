use super::{BONES, DEPTH, FORMAT, PIECES, RAW, Skinner};
use crate::texture::{GpuImage, create_texture, create_viewed, gpu_image, next_id};
use crate::{RenderError, Renderer};
use reiwand_scene::{MORPH_WIDTH, Rigged, Wrapping};
use wgpu::{BufferUsages as B, TextureUsages as U};

pub(crate) struct Skin {
    pub(crate) digest: u64,
    pub(crate) generation: u64,
    pub(crate) relief: Option<reiwand_scene::Relief>,
    pub(crate) image: GpuImage,
    pub(crate) raw: GpuImage,
    pub(crate) depth: wgpu::TextureView,
    pub(crate) vertices: wgpu::Buffer,
    pub(crate) indices: wgpu::Buffer,
    pub(crate) bones: wgpu::Buffer,
    pub(crate) pieces: wgpu::Buffer,
    pub(crate) morphs: wgpu::TextureView,
    pub(crate) own: Option<GpuImage>,
    pub(crate) atlased: bool,
    pub(crate) looks: u8,
    pub(crate) extent: [f32; 2],
    pub(crate) group: Option<(u64, wgpu::BindGroup)>,
    pub(crate) merged: Option<([u64; super::wave::WAVE], wgpu::BindGroup)>,
    pub(crate) scratch: Vec<[f32; 4]>,
    pub(crate) calls: Vec<Call>,
    pub(crate) sheeted: bool,
    pub(crate) placed: Option<super::Grid>,
    pub(crate) sharp: Option<u8>,
}

#[derive(Clone, Copy)]
pub(crate) struct Call {
    pub(crate) pipe: usize,
    pub(crate) stencil: u32,
    pub(crate) first: u32,
    pub(crate) count: u32,
    pub(crate) order: u32,
}

fn embedded(r: &Renderer, rig: &Rigged, atlased: bool) -> (Option<GpuImage>, Option<Vec<f32>>) {
    let mut pictures = super::atlas::pictures(rig, atlased);
    let upload = |p: &image::RgbaImage| r.upload_rgba(p.as_raw(), p.width(), p.height(), p.width() * 4).ok();
    if !atlased || pictures.is_empty() {
        return (pictures.drain(..).next().as_ref().and_then(upload), None);
    }
    match super::atlas::pack(pictures, r.max_edge()) {
        Some(atlas) => (upload(&atlas.rgba), Some(super::atlas::placed(rig, &atlas.rects))),
        None => (None, None),
    }
}

impl Renderer {
    pub(crate) fn skinner(&self) -> &Skinner {
        self.skinner.get_or_init(|| super::skinner(&self.device))
    }

    pub(crate) fn skin_targets(&self, size: (u32, u32)) -> (GpuImage, GpuImage, wgpu::TextureView) {
        let usage = U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC;
        let made = create_viewed(&self.device, "reiwand-render skin", size, (FORMAT, &[RAW]), usage);
        let image = gpu_image(made);
        let raw = GpuImage {
            view: image
                .texture
                .create_view(&wgpu::TextureViewDescriptor { format: Some(RAW), ..Default::default() }),
            id: next_id(),
            format: RAW,
            ..image.clone()
        };
        let depth =
            create_texture(&self.device, "reiwand-render skin depth", size, DEPTH, U::RENDER_ATTACHMENT);
        (image, raw, depth.create_view(&Default::default()))
    }

    pub(crate) fn fresh_skin(
        &self,
        rig: &Rigged,
        size: (u32, u32),
        atlased: bool,
    ) -> Result<Skin, RenderError> {
        self.scoped(|| {
            let (image, raw, depth) = self.skin_targets(size);
            let fill = |label, bytes: &[u8], usage| {
                crate::filled::filled((&self.device, &self.queue), label, bytes, usage)
            };
            let (own, placed) = embedded(self, rig, atlased);
            let laid = placed.as_deref().unwrap_or(&rig.vertices);
            let vertices = fill("reiwand-render skin vertices", bytemuck::cast_slice(laid), B::VERTEX);
            let indices = fill("reiwand-render skin indices", bytemuck::cast_slice(&rig.indices), B::INDEX);
            let zeros = |n: usize| vec![0u8; n * 16];
            let bones = fill("reiwand-render skin bones", &zeros(BONES), B::UNIFORM);
            let pieces = fill("reiwand-render skin pieces", &zeros(PIECES), B::UNIFORM);
            let texels = rig.morphs.len().max(1);
            let size = ((texels.min(MORPH_WIDTH)) as u32, texels.div_ceil(MORPH_WIDTH) as u32);
            let morphs = create_texture(
                &self.device,
                "reiwand-render skin shapes",
                size,
                wgpu::TextureFormat::Rgba32Float,
                U::TEXTURE_BINDING | U::COPY_DST,
            );
            let mut data: Vec<[f32; 4]> = rig.morphs.clone();
            data.resize((size.0 * size.1) as usize, [0.0; 4]);
            self.queue.write_texture(
                morphs.as_image_copy(),
                bytemuck::cast_slice(&data),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(size.0 * 16),
                    rows_per_image: None,
                },
                wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            );
            let view = |t: &wgpu::Texture| t.create_view(&Default::default());
            Skin {
                digest: rig.digest,
                generation: 0,
                relief: None,
                image,
                raw,
                depth,
                vertices,
                indices,
                bones,
                pieces,
                morphs: view(&morphs),
                own,
                atlased,
                looks: 0,
                extent: super::size::extent(rig),
                group: None,
                merged: None,
                scratch: Vec::with_capacity(PIECES),
                calls: Vec::new(),
                sheeted: false,
                placed: None,
                sharp: None,
            }
        })
    }

    pub(crate) fn bind_skin(
        &self,
        skin: &mut Skin,
        (id, picture, padded): (u64, &wgpu::TextureView, Option<&crate::GpuImage>),
        wrap: Wrapping,
    ) {
        if skin.group.as_ref().is_some_and(|(found, _)| *found == id) {
            return;
        }
        let exact = padded.and_then(|p| self.exact(p));
        let picture = exact.as_ref().map_or(picture, |e| &e.view);
        skin.group = Some((id, self.skin_group(skin, picture, wrap)));
    }

    pub(crate) fn skin_group(
        &self,
        skin: &Skin,
        picture: &wgpu::TextureView,
        wrap: Wrapping,
    ) -> wgpu::BindGroup {
        let entries = [
            wgpu::BindGroupEntry { binding: 0, resource: skin.bones.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: skin.pieces.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&skin.morphs) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(picture) },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(self.sampler_of(wrap, skin.sharp)),
            },
        ];
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("reiwand-render skin"),
            layout: &self.skinner().layout,
            entries: &entries,
        })
    }

    fn sampler_of(&self, wrap: Wrapping, sharp: Option<u8>) -> &wgpu::Sampler {
        let pipes = self.pipes();
        let sharp = sharp.filter(|_| wrap == Wrapping::Clamp).map(|n| usize::from(n) - 2);
        if let Some(k) = sharp {
            return &pipes.sharp[k];
        }
        match wrap {
            Wrapping::Clamp => &pipes.sampler,
            Wrapping::Repeat => &pipes.wrap,
            Wrapping::Mirror => &pipes.mirror,
        }
    }
}
