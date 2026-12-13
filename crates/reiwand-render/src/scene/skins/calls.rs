use super::make::Call;
use reiwand_scene::{Posed, Relief, Rigged};

pub(super) fn calls((rig, posed): (&Rigged, &Posed), relief: Option<Relief>) -> Vec<Call> {
    let deep = relief.map_or(0, |r| 2 + 2 * usize::from(r.cull));
    let mut out = Vec::new();
    for round in if deep > 0 { [0, 4].as_slice() } else { &[0] } {
        for (order, d) in (0u32..).zip(&posed.draws) {
            let Some(piece) = rig.pieces.get(d.piece as usize) else { continue };
            out.push(Call {
                pipe: usize::from(d.clip.is_some()) + deep + round,
                stencil: u32::from(d.clip.unwrap_or(d.part)) % 255 + 1,
                first: piece.first,
                count: piece.count,
                order,
            });
        }
    }
    out
}

pub(super) fn cleared(view: &wgpu::TextureView) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    let store = wgpu::StoreOp::Discard;
    let depth_ops = Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store });
    let stencil_ops = Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store });
    wgpu::RenderPassDepthStencilAttachment { view, depth_ops, stencil_ops }
}
