use crate::validate::{Check, Issue};
use crate::value::{Binding, Param, Value};
use crate::{Kind, Layer, MAX_EFFECTS, ParamDef, ParamKind};

impl Check<'_> {
    pub(super) fn effects(&mut self, p: &str, layer: &Layer) {
        self.count(&format!("{p}/effects"), layer.effects.len(), MAX_EFFECTS);
        let input = match &layer.kind {
            Kind::Text(t) => t.effect_input.is_some(),
            _ => true,
        };
        let written = [
            ("effect_density", layer.effect_density.is_some()),
            ("effect_edge", layer.effect_edge.is_some()),
            ("effect_output", layer.effect_output.is_some()),
            ("effect_plane", layer.effect_plane.is_some()),
            ("effect_area", layer.effect_area.is_some()),
            ("effect_input", input),
        ];
        for (name, _) in written.iter().filter(|(_, w)| !layer.effects.is_empty() && !w) {
            self.issues.push(Issue::Required(format!("{p}/{name}")));
        }
        for (i, effect) in layer.effects.iter().enumerate() {
            let e = format!("{p}/effects/{i}");
            self.value(&format!("{e}/enabled"), &effect.enabled);
            if let Some(mask) = &effect.mask {
                self.mask(&format!("{e}/mask"), mask);
                self.uses(mask.layer.is_some() || mask.shape.is_some(), "effect_masks");
            }
            let scene = self.scene;
            let Some(d) = scene.effect(&effect.effect) else {
                let declared = scene.effects.contains_key(&effect.effect);
                self.known(&format!("{e}/effect"), "effect", &effect.effect, declared);
                continue;
            };
            if !d.stage.is_layer() {
                self.issues.push(Issue::Type(format!("{e}/effect")));
            }
            self.variants(&e, d, effect);
            let wanted = d.params.iter().map(|p| &p.id).chain(d.options.iter().map(|o| &o.id));
            for id in wanted.filter(|id| !effect.params.contains_key(*id)) {
                self.issues.push(Issue::Absent { path: format!("{e}/params"), id: id.clone() });
            }
            for (id, value) in &effect.params {
                let path = format!("{e}/params/{id}");
                if let Some(o) = d.options.iter().find(|o| &o.id == id) {
                    let auto = matches!(value, Value::Fixed(Param::Auto));
                    if auto && o.when_bound.is_none() {
                        self.issues.push(Issue::Type(path));
                    }
                    continue;
                }
                let Some(def) = d.params.iter().find(|p| &p.id == id) else {
                    self.known(&path, "parameter", id, false);
                    continue;
                };
                self.value(&path, value);
                let lut = def.kind == ParamKind::Lut;
                match value {
                    Value::Fixed(v) if !def.accepts(v) => self.issues.push(Issue::Type(path)),
                    Value::Fixed(Param::Number(n)) => {
                        self.range(&path, *n, def.min.unwrap_or(f32::MIN), def.max.unwrap_or(f32::MAX))
                    }
                    Value::Fixed(Param::Text(id))
                        if def.kind.asset()
                            && !(id.is_empty() && def.prefill == Param::Text(String::new())) =>
                    {
                        self.texture(&path, id, lut)
                    }
                    Value::Bound(b) if matches!(def.kind, ParamKind::Emitters | ParamKind::Table) => {
                        self.emitted(&path, def, b)
                    }
                    Value::Bound(b) if b.layer.is_some() => self.fed(&path, def, b),
                    Value::Bound(b) if def.kind.asset() => {
                        match (&b.map, b.prop.as_ref().and_then(|p| self.props.get(p))) {
                            (Some(map), _) => map.iter().for_each(|(k, v)| match v {
                                Param::Text(id) => self.texture(&format!("{path}/map/{k}"), id, lut),
                                _ => self.issues.push(Issue::Type(format!("{path}/map/{k}"))),
                            }),
                            (None, Some(p)) if def.kind != ParamKind::Lut && p.kind() == "file" => {}
                            _ => self.issues.push(Issue::Type(path)),
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn emitted(&mut self, path: &str, def: &ParamDef, b: &Binding<Param>) {
        let listed = b.keys.is_some() || (b.prop.is_some() && b.map.is_some());
        let shaped = [b.scale, b.offset, b.exponent].iter().any(Option::is_some) || b.invert;
        let more = b.clamp.is_some() || b.bounds.is_some() || b.smooth.is_some() || b.base.is_some();
        if !listed || shaped || more || b.tracked() {
            self.issues.push(Issue::Type(path.into()));
        }
        let keys = b.keys.iter().flatten().enumerate().map(|(i, k)| (format!("{path}/keys/{i}/1"), &k.v));
        let map = b.map.iter().flatten().map(|(k, v)| (format!("{path}/map/{k}"), v));
        for (at, value) in keys.chain(map) {
            if !def.accepts(value) {
                self.issues.push(Issue::Type(at));
            }
        }
    }
}
