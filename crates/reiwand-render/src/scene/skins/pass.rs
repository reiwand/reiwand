use super::Skin;
use super::calls::cleared;
use crate::Renderer;

impl Renderer {
    pub(crate) fn skin_pass(&self, encoder: &mut wgpu::CommandEncoder, skin: &Skin, group: &wgpu::BindGroup) {
        let color = wgpu::RenderPassColorAttachment {
            view: if skin.looks >= 2 { &skin.raw.view } else { &skin.image.view },
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("reiwand-render skin"),
            color_attachments: &[Some(color)],
            depth_stencil_attachment: Some(cleared(&skin.depth)),
            ..Default::default()
        });
        let skinner = self.skinner();
        let pipes = if skin.looks >= 2 { &skinner.raws } else { &skinner.pipes };
        pass.set_bind_group(0, group, &[]);
        pass.set_vertex_buffer(0, skin.vertices.slice(..));
        pass.set_index_buffer(skin.indices.slice(..), wgpu::IndexFormat::Uint32);
        let mut set = None;
        for c in &skin.calls {
            if set != Some(c.pipe) {
                set = Some(c.pipe);
                pass.set_pipeline(&pipes[c.pipe]);
            }
            pass.set_stencil_reference(c.stencil);
            pass.draw_indexed(c.first..c.first + c.count, 0, c.order..c.order + 1);
        }
    }
}
