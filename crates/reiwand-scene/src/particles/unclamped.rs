use super::{Bake, flocks};
use crate::{Scene, Tier, Value};

fn open(v: &Value<f32>) -> bool {
    matches!(v, Value::Bound(b) if b.clamp.is_none())
}

impl Scene {
    pub fn unclamped(&self) -> Vec<(String, String)> {
        let systems: Vec<(&String, &super::System)> = self.particles.iter().collect();
        let mut out: Vec<(String, String)> = Vec::new();
        for (i, f) in flocks(self).iter().enumerate() {
            let Some(bake) = Bake::new(self, i, Tier::T3, false, |_| None) else { continue };
            let layer = f.layer.as_ref().and_then(|id| self.layers().find(|l| &l.id == id));
            for (part, _) in f.parts.iter().zip(&bake.sizes).filter(|(_, size)| **size < 1.0) {
                let (id, s) = systems[part.system];
                let rates = s.emitters.iter().enumerate().filter(|(_, e)| open(&e.rate));
                let mut found: Vec<String> = rates.map(|(e, _)| format!("emitters/{e}/rate")).collect();
                if s.init.life.bound.as_ref().is_some_and(|b| b.iter().any(open)) {
                    found.push("init/life".into());
                }
                if let (Some(l), Some(inst)) = (layer, super::tune::instance(layer)) {
                    let fields = [("count", &inst.count), ("life", &inst.life)];
                    let fields = fields.into_iter().filter(|(_, v)| v.as_ref().is_some_and(open));
                    found.extend(fields.map(|(n, _)| format!("instance/{n} of the layer {}", l.id)));
                }
                for what in found.into_iter().map(|w| (id.clone(), w)) {
                    if !out.contains(&what) {
                        out.push(what);
                    }
                }
            }
        }
        out
    }
}
