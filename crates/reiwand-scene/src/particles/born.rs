use super::births::{Births, BirthsEnd, MAX_BIRTHS};
use super::{EmitShape, Emitter, System};
use crate::validate::{Check, Issue};
use crate::value::Value;

const BELOW_ONE: f32 = 0.999_999_94;

impl Check<'_> {
    pub(super) fn births(&mut self, q: &str, e: &Emitter) {
        let Some(b) = e.table() else { return };
        self.uses(true, "particle_births");
        let fixed = [
            ("shape", !matches!(e.shape, EmitShape::Point(_))),
            ("rate", !matches!(e.rate, Value::Fixed(r) if r == 0.0)),
            ("bursts", !e.bursts.is_empty()),
            ("duration", e.duration.is_some()),
            ("periodic", e.periodic.is_some()),
            ("max_per_step", e.max_per_step.is_some()),
            ("audio_gate", e.audio_gate),
        ];
        fixed
            .iter()
            .filter(|(_, on)| *on)
            .for_each(|(name, _)| self.issues.push(Issue::Births(format!("{q}/{name}"))));
        let q = format!("{q}/births");
        if b.is_empty() {
            self.issues.push(Issue::Empty(format!("{q}/time")));
            return;
        }
        self.count(&format!("{q}/time"), b.len(), MAX_BIRTHS);
        let short = b.lengths().into_iter().filter(|(_, n)| *n != b.len());
        let short: Vec<_> = short.map(|(name, _)| format!("{q}/{name}")).collect();
        if !short.is_empty() {
            short.into_iter().for_each(|path| self.issues.push(Issue::BirthColumn(path)));
            return;
        }
        self.columns(&q, b);
        let (first, last) = (b.time[0], b.time[b.len() - 1]);
        match b.end {
            BirthsEnd::Stop => self.range(&format!("{q}/period"), b.period, 0.0, 0.0),
            BirthsEnd::Repeat => {
                self.range(&format!("{q}/period"), b.period, (last - first).max(1.0 / 60.0), 86_400.0)
            }
        }
    }

    fn columns(&mut self, q: &str, b: &Births) {
        let singles = [
            ("time", &b.time, 0.0, 86_400.0),
            ("size", &b.size, 0.0, 4096.0),
            ("life", &b.life, 1e-3, 600.0),
            ("rotation", &b.rotation, -3600.0, 3600.0),
            ("spin", &b.spin, -1e5, 1e5),
            ("frame", &b.frame, 0.0, 4096.0),
            ("alpha", &b.alpha, 0.0, 1.0),
            ("random", &b.random, 0.0, BELOW_ONE),
            ("depth", &b.depth, -1e5, 1e5),
            ("depth_speed", &b.depth_speed, -1e5, 1e5),
        ];
        for (name, column, min, max) in singles {
            column.iter().enumerate().for_each(|(k, v)| self.range(&format!("{q}/{name}/{k}"), *v, min, max));
        }
        let pairs = [("offset", &b.offset, 1e6), ("velocity", &b.velocity, 1e5)];
        for (name, column, max) in pairs {
            for (k, v) in column.iter().enumerate() {
                (0..2).for_each(|i| self.range(&format!("{q}/{name}/{k}/{i}"), v[i], -max, max));
            }
        }
        for (k, c) in b.color.iter().enumerate() {
            (0..3).for_each(|i| self.range(&format!("{q}/color/{k}/{i}"), c[i], 0.0, 1.0));
        }
        if let Some(k) = b.time.windows(2).position(|w| w[1] < w[0]) {
            self.issues.push(Issue::BirthOrder(format!("{q}/time/{}", k + 1)));
        }
    }

    pub(super) fn born(&mut self, p: &str, s: &System) {
        if s.emitters.iter().all(|e| e.table().is_none()) {
            return;
        }
        let i = &s.init;
        let drawn = [
            ("init/turbulent", i.turbulent.is_some()),
            ("init/offset_noise", i.offset_noise.is_some()),
            ("init/radial", i.radial.is_some()),
            ("init/inherit", i.inherit.is_some()),
            ("init/depth", i.depth.is_some()),
            ("init/depth_speed", i.depth_speed.is_some()),
            ("init/tilt", i.tilt.turned()),
        ];
        drawn
            .iter()
            .filter(|(_, on)| *on)
            .for_each(|(name, _)| self.issues.push(Issue::Births(format!("{p}/{name}"))));
        if s.perspective.is_some() {
            return;
        }
        for (e, b) in s.emitters.iter().enumerate().filter_map(|(e, em)| em.table().map(|b| (e, b))) {
            for (name, column) in [("depth", &b.depth), ("depth_speed", &b.depth_speed)] {
                if let Some(k) = column.iter().position(|v| *v != 0.0) {
                    self.issues.push(Issue::Type(format!("{p}/emitters/{e}/births/{name}/{k}")));
                }
            }
        }
    }
}
