use super::{
    EmitShape, MAX_CHILDREN, MAX_CONTROL, MAX_EACH_BIRTHS, MAX_EMITTERS2, MAX_PREWARM_EACH, Moment,
    Placement, System,
};
use crate::validate::{Check, Issue};
use crate::{MAX_PARTICLES, Scene};

impl Check<'_> {
    pub(super) fn group(&mut self, p: &str, s: &System) {
        self.uses(s.space == Placement::World || !s.points.is_empty() || !s.lock.is_empty(), "particles2");
        self.count(&format!("{p}/points"), s.points.len(), MAX_CONTROL);
        for (k, point) in s.points.iter().enumerate() {
            let q = format!("{p}/points/{k}");
            point.at.iter().for_each(|v| self.value(&format!("{q}/at"), v));
            self.number(&format!("{q}/angle"), &point.angle, -360.0, 360.0);
            if point.at.is_some() && point.follow.is_some() {
                self.issues.push(Issue::Source(q));
            }
        }
        if let Some(d) = s.perspective {
            self.uses(true, "particle_depth");
            self.range(&format!("{p}/perspective/focal"), d.focal, 1.0, 1e5);
            self.range(&format!("{p}/perspective/near"), d.near, 1.0, 1e5);
        }
        if s.lock.iter().enumerate().any(|(i, f)| s.lock[..i].contains(f)) {
            self.issues.push(Issue::Type(format!("{p}/lock")));
        }
        self.count(&format!("{p}/children"), s.children.len(), MAX_CHILDREN);
        for (k, c) in s.children.iter().enumerate() {
            let q = format!("{p}/children/{k}");
            self.uses(true, "particle_children");
            let known = self.scene.particles.contains_key(&c.system);
            self.known(&format!("{q}/system"), "particle system", &c.system, known);
            self.range(&format!("{q}/probability"), c.probability, 0.0, 1.0);
            c.max.iter().for_each(|m| self.range(&format!("{q}/max"), *m as f32, 1.0, MAX_PARTICLES as f32));
            self.place(&format!("{q}/offset"), c.offset);
            self.range(&format!("{q}/angle"), c.angle, -360.0, 360.0);
            self.range(&format!("{q}/scale"), c.scale, 0.0, 100.0);
            let child = self.scene.particles.get(&c.system).map_or(&[][..], |s| &s.emitters[..]);
            if c.on != Moment::Static && child.iter().any(|e| matches!(e.shape, EmitShape::Layer(_))) {
                self.issues.push(Issue::Hatched(format!("{q}/system")));
            }
            if child.iter().any(|e| e.table().is_some()) {
                self.issues.push(Issue::BornChild(format!("{q}/system")));
            }
            self.range(&format!("{q}/prewarm_each"), c.prewarm_each, 0.0, MAX_PREWARM_EACH);
            if c.prewarm_each > 0.0 {
                let steady =
                    |e: &super::Emitter| matches!(e.rate, crate::value::Value::Fixed(_)) && !e.audio_gate;
                let made: f32 = child
                    .iter()
                    .take(MAX_EMITTERS2)
                    .filter(|e| steady(e))
                    .map(|e| {
                        if let crate::value::Value::Fixed(r) = e.rate {
                            r.max(0.0) * c.prewarm_each
                        } else {
                            0.0
                        }
                    })
                    .sum();
                if c.on != Moment::Follow || !child.iter().all(steady) {
                    self.issues.push(Issue::Type(format!("{q}/prewarm_each")));
                } else {
                    self.count(&format!("{q}/prewarm_each"), made.ceil() as usize, MAX_EACH_BIRTHS);
                }
            }
            let repeated = c.inherit.iter().enumerate().any(|(i, f)| c.inherit[..i].contains(f));
            if repeated || (c.follow_inherit && c.on != Moment::Follow) {
                self.issues.push(Issue::Type(format!("{q}/inherit")));
            }
        }
    }

    pub(crate) fn lineage(&mut self) {
        let scene: &Scene = self.scene;
        let births = scene.particles.values().flat_map(|s| &s.emitters).filter_map(|e| e.table());
        self.count("/particles", births.map(|b| b.len()).sum(), super::MAX_SCENE_BIRTHS);
        for id in scene.particles.keys() {
            let mut level = vec![id.as_str()];
            for depth in 0.. {
                let next: Vec<&str> = level
                    .iter()
                    .filter_map(|s| scene.particles.get(*s))
                    .flat_map(|s| s.children.iter().map(|c| c.system.as_str()))
                    .collect();
                if next.is_empty() {
                    break;
                }
                if next.contains(&id.as_str()) {
                    self.issues.push(Issue::Circle(format!("/particles/{id}/children")));
                    break;
                }
                if depth >= 2 {
                    self.issues.push(Issue::Generations(format!("/particles/{id}/children")));
                    break;
                }
                level = next;
            }
        }
    }

    pub(super) fn place(&mut self, path: &str, [x, y]: [f32; 2]) {
        self.range(path, x, -1e6, 1e6);
        self.range(path, y, -1e6, 1e6);
    }
}
