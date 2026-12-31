use crate::{Affine, EffectPlane, Layer, Lean};

pub(super) fn plane(layer: &Layer, world: Affine, lean: Option<Lean>) -> (Affine, Option<Lean>) {
    let [a, b, c, _, e, f] = world.0;
    let own = matches!(layer.effect_plane, Some(EffectPlane::Layer | EffectPlane::LayerSharp));
    let picture = own && !layer.effects.is_empty();
    if !picture || (b.abs() < 1e-6 && c.abs() < 1e-6) {
        return (world, lean);
    }
    let turn = Affine::translate([e, f]).then(Affine::rotate(b.atan2(a).to_degrees()));
    let turn = turn.then(Affine::translate([-e, -f]));
    (turn.inverse().then(world), Some(lean.unwrap_or(Lean::IDENTITY).then(Lean::of(turn))))
}
