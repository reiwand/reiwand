use super::{Instance, System, Tunable};
use crate::resolve::Context;
use crate::value::Value;
use crate::{Kind, Layer};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tuned {
    pub alpha: f32,
    pub size: f32,
    pub count: f32,
    pub speed: f32,
    pub life: f32,
    pub time_scale: f32,
    pub brightness: f32,
    pub color: Option<[f32; 4]>,
}

pub(super) fn instance(layer: Option<&Layer>) -> Option<&Instance> {
    match &layer?.kind {
        Kind::Particles { instance, .. } => instance.as_deref(),
        _ => None,
    }
}

pub(crate) fn tuned(cx: &Context, layer: Option<&Layer>, s: &System) -> Tuned {
    let own = instance(layer);
    let script = layer.and_then(|l| cx.script.particles.get(&l.id)).map(|c| c.instance).unwrap_or_default();
    let free = |t: Tunable| !s.lock.contains(&t);
    let pick = |t: Tunable, set: Option<f32>, v: Option<&Value<f32>>, max: f32| {
        let v = set.filter(|_| free(t)).or_else(|| v.map(|v| v.get(cx))).unwrap_or(1.0);
        if v.is_finite() { v.clamp(0.0, max) } else { 1.0 }
    };
    let field = |f: fn(&Instance) -> &Option<Value<f32>>| own.and_then(|i| f(i).as_ref());
    let color = script.color.filter(|_| free(Tunable::Color));
    Tuned {
        alpha: pick(Tunable::Alpha, script.alpha, field(|i| &i.alpha), 1.0),
        size: pick(Tunable::Size, script.size, field(|i| &i.size), 100.0),
        count: pick(Tunable::Count, script.count, field(|i| &i.count), own.map_or(1.0, Instance::peak)),
        speed: pick(Tunable::Speed, script.speed, field(|i| &i.speed), 100.0),
        life: pick(Tunable::Life, script.life, field(|i| &i.life), 100.0),
        time_scale: pick(Tunable::TimeScale, script.time_scale, field(|i| &i.time_scale), 100.0),
        brightness: pick(Tunable::Brightness, script.brightness, field(|i| &i.brightness), 16.0),
        color: color.or_else(|| own.and_then(|i| i.color.as_ref()).map(|c| c.get(cx).0)),
    }
}

pub(crate) fn bounded(cx: &Context, v: Option<&Value<f32>>) -> f32 {
    v.map_or(1.0, |b| b.get(cx).clamp(0.0, 16.0))
}

pub(crate) fn shine(
    cx: &Context,
    layer: &Layer,
    flock: usize,
    (at, all): (&mut std::ops::Range<usize>, &mut Vec<f32>),
) -> f32 {
    let (whole, start) = (bounded(cx, layer.brightness.as_ref()), all.len());
    let Kind::Particles { system, render, .. } = &layer.kind else { return whole };
    let Some(root) = cx.scene.particles.get(system) else { return whole };
    let whole = whole * tuned(cx, Some(layer), root).brightness;
    let own = render.as_deref().unwrap_or(&root.render);
    let parts = cx.flocks.get(flock).map_or(&[][..], |f| &f.parts);
    let born = parts.iter().skip(1).filter_map(|p| cx.scene.particles.values().nth(p.system));
    let looks = std::iter::once(own).chain(born.map(|s| &s.render));
    all.extend(looks.map(|r| whole * bounded(cx, r.brightness.as_ref())));
    *at = start..all.len();
    all[start]
}

pub(crate) fn moved(cx: &Context, layer: Option<&Layer>, s: &System, k: usize) -> Option<[f32; 2]> {
    if s.lock.contains(&Tunable::Points) {
        return None;
    }
    let script = layer.and_then(|l| cx.script.particles.get(&l.id)?.points.get(&(k as u8)).copied());
    script.or_else(|| instance(layer)?.points.get(k)?.as_ref().map(|v| v.get(cx).0))
}
