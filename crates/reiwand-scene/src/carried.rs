use crate::effects::PassDef;
use naga::{Binding, Handle, Module, Scalar, ShaderStage, Type, TypeInner, VectorSize};
use std::collections::BTreeMap;

pub const MAX_CARRIED: u32 = 14;

type Slots = BTreeMap<u32, (Handle<Type>, Option<naga::Interpolation>, Option<naga::Sampling>)>;

fn gather(module: &Module, ty: Handle<Type>, binding: &Option<Binding>, out: &mut Slots) {
    match (binding, &module.types[ty].inner) {
        (Some(Binding::Location { location, interpolation, sampling, .. }), _) => {
            out.insert(*location, (ty, *interpolation, *sampling));
        }
        (None, TypeInner::Struct { members, .. }) => {
            members.iter().for_each(|m| gather(module, m.ty, &m.binding, out));
        }
        _ => {}
    }
}

fn pair(module: &Module, ty: Handle<Type>) -> bool {
    matches!(module.types[ty].inner, TypeInner::Vector { size: VectorSize::Bi, scalar: Scalar::F32 })
}

fn entry<'a>(module: &'a Module, name: &str, stage: ShaderStage) -> Option<&'a naga::Function> {
    module.entry_points.iter().find(|e| e.name == name && e.stage == stage).map(|e| &e.function)
}

fn given(module: &Module, n: usize, vertex: &str, place: &str) -> Result<Option<Slots>, String> {
    let Some(f) = entry(module, vertex, ShaderStage::Vertex) else { return Ok(None) };
    let mut slots = Slots::new();
    if let Some(r) = &f.result {
        gather(module, r.ty, &r.binding, &mut slots);
    }
    let last = slots.keys().next_back().copied().unwrap_or(0);
    if last > MAX_CARRIED {
        return Err(format!(
            "the vertex entry {vertex} of pass {n}{place} gives location {last}; locations go from 0 to {MAX_CARRIED}"
        ));
    }
    let number = |ty: Handle<Type>| match module.types[ty].inner {
        TypeInner::Scalar(s) | TypeInner::Vector { scalar: s, .. } => {
            matches!(s, Scalar::F32 | Scalar::I32 | Scalar::U32)
        }
        _ => false,
    };
    if let Some(at) = slots.iter().find(|(_, (ty, ..))| !number(*ty)).map(|(at, _)| at) {
        return Err(format!(
            "the vertex entry {vertex} of pass {n}{place} gives location {at} as something other than a number or a vector of 2 to 4 numbers"
        ));
    }
    Ok(Some(slots))
}

fn plain(
    how: Option<naga::Interpolation>,
    sampling: Option<naga::Sampling>,
) -> (naga::Interpolation, naga::Sampling) {
    (how.unwrap_or(naga::Interpolation::Perspective), sampling.unwrap_or(naga::Sampling::Center))
}

fn read(module: &Module, pass: &PassDef, n: usize, place: &str) -> Result<(), String> {
    let Some(f) = entry(module, &pass.entry, ShaderStage::Fragment) else { return Ok(()) };
    let vertex = pass.vertex.as_deref();
    let slots = vertex.map(|v| given(module, n, v, place)).transpose()?.flatten();
    let mut wanted = Slots::new();
    f.arguments.iter().for_each(|a| gather(module, a.ty, &a.binding, &mut wanted));
    let side = match (vertex, &slots) {
        (Some(v), Some(s)) => {
            format!("its vertex entry {v} gives locations 0 to {}", s.keys().next_back().unwrap_or(&0))
        }
        _ => "the pass has no vertex entry, so only uv (location 0) reaches it".into(),
    };
    for (at, (ty, how, sampling)) in &wanted {
        let found = match &slots {
            Some(s) => {
                s.get(at).map(|(t, h, s)| (module.types[*t].inner == module.types[*ty].inner, plain(*h, *s)))
            }
            None => (*at == 0).then(|| (pair(module, *ty), plain(None, None))),
        };
        let Some((same, given)) = found else {
            return Err(format!(
                "the pixel entry {} of pass {n}{place} reads location {at}, but {side}",
                pass.entry
            ));
        };
        if !same || given != plain(*how, *sampling) {
            return Err(format!(
                "the pixel entry {} of pass {n}{place} reads location {at} with another type or interpolation than reaches it",
                pass.entry
            ));
        }
    }
    Ok(())
}

pub(crate) fn check(module: &Module, passes: &[PassDef], place: &str) -> Result<(), String> {
    for (n, pass) in passes.iter().enumerate() {
        if let Some(v) = &pass.vertex {
            given(module, n, v, place)?;
        }
        read(module, pass, n, place)?;
    }
    Ok(())
}
