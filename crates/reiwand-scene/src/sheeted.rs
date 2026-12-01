use crate::validate::{Check, Issue};
use crate::{Kind, Layer, Within};

impl Check<'_> {
    pub(crate) fn sheeted(&mut self, p: &str, layer: &Layer) {
        for (i, e) in layer.effects.iter().enumerate().filter(|(_, e)| e.over == Within::Sheet) {
            let mut fail = |at: &str, reason: &str| {
                let (path, reason) = (format!("{p}/effects/{i}/{at}"), reason.to_owned());
                self.issues.push(Issue::Effect { path, reason });
            };
            if !matches!(layer.kind, Kind::Mesh(_)) {
                fail("over", "over \"sheet\" is valid only on mesh layers");
            }
            if e.mask.as_ref().is_some_and(|m| m.layer.is_some() || m.shape.is_some()) {
                fail("mask", "over \"sheet\" takes only a picture mask");
            }
        }
    }
}
