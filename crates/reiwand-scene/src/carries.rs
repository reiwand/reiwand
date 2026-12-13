use crate::{Kind, Layer, Scene};
use serde_json::Value as Json;
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct PictureUses {
    pub always: BTreeSet<String>,
    pub layers: HashMap<String, Vec<String>>,
}

fn strings(value: &Json, found: &mut dyn FnMut(&str)) {
    match value {
        Json::String(text) => found(text),
        Json::Array(list) => list.iter().for_each(|v| strings(v, found)),
        Json::Object(map) => map.values().for_each(|v| strings(v, found)),
        _ => {}
    }
}

fn without(mut value: Json, keys: &[&str]) -> Json {
    if let Some(map) = value.as_object_mut() {
        keys.iter().for_each(|key| drop(map.remove(*key)));
    }
    value
}

fn told(layer: &Layer) -> bool {
    !matches!(layer.kind, Kind::Particles { .. } | Kind::Light(_) | Kind::Model(_))
}

impl Scene {
    pub fn picture_uses(&self, picture: impl Fn(&str) -> bool) -> PictureUses {
        let mut uses = PictureUses::default();
        let rest =
            without(serde_json::to_value(self).unwrap_or_default(), &["assets", "layers", "templates"]);
        strings(&rest, &mut |id| uses.always.extend(picture(id).then(|| id.to_owned())));
        for layer in self.drawable() {
            let own = without(serde_json::to_value(layer).unwrap_or_default(), &["layers"]);
            let mut named = BTreeSet::new();
            strings(&own, &mut |id| named.extend(picture(id).then(|| id.to_owned())));
            match told(layer) {
                true if !named.is_empty() => uses.layers.entry(layer.id.clone()).or_default().extend(named),
                true => {}
                false => uses.always.extend(named),
            }
        }
        uses
    }
}
