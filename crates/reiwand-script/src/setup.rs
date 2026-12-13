use reiwand_scene::{Layer, MAX_SCRIPT_BYTES, MODEL_UNIT, Scene, ScriptApi, Site, sites};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;

pub type Source = (String, String);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub sources: Vec<Source>,
    pub seed: u64,
    pub locale: String,
    pub labels: Json,
    pub canvas: [u32; 2],
    pub listens: usize,
    pub mobile: bool,
    pub params: BTreeMap<String, BTreeMap<String, Json>>,
    pub uses: BTreeMap<String, Vec<ScriptApi>>,
    pub checked: bool,
    pub sites: Vec<Site>,
    pub layers: BTreeMap<String, Json>,
    pub templates: BTreeMap<String, Json>,
    pub top: Vec<String>,
    pub stage: Json,
    pub pools: BTreeMap<String, Json>,
    pub storage: Json,
    pub folders: Vec<String>,
    pub media: Vec<String>,
    pub wall: Option<(f64, String)>,
}

fn info(layer: &Layer, scene: &Scene) -> Json {
    let effects: Vec<Json> = (layer.effects.iter())
        .map(|e| {
            let params = scene.shader(&e.effect).into_iter().flat_map(|d| &d.params);
            let params: serde_json::Map<String, Json> = params
                .map(|p| {
                    let size = reiwand_scene::table_values(&p.prefill)
                        .map(|l| l.len())
                        .filter(|_| p.kind == reiwand_scene::ParamKind::Table);
                    (p.id.clone(), json!({ "kind": p.kind, "min": p.min, "max": p.max, "size": size }))
                })
                .collect();
            json!({ "effect": e.effect, "name": e.name, "params": params })
        })
        .collect();
    let kind =
        serde_json::to_value(&layer.kind).ok().and_then(|k| k.get("type").cloned()).unwrap_or_default();
    let mut initial = serde_json::to_value(layer).unwrap_or_default();
    if let Some(group) = initial.get_mut("layers") {
        *group = Json::Array(layer.children().iter().map(|c| json!(c.id)).collect());
    }
    json!({ "type": kind, "effects": effects, "initial": initial, "rig": rig(layer, scene) })
}

fn rig(layer: &Layer, scene: &Scene) -> Json {
    let (rig, hit, size, unit) = match &layer.kind {
        reiwand_scene::Kind::Mesh(m) => (scene.rigs.get(&m.mesh).map(|r| &**r), &m.rig.hit, m.size, 1.0),
        reiwand_scene::Kind::Model(m) => {
            (scene.solids.get(&m.model).and_then(|s| s.rig.as_deref()), &m.rig.hit, m.size, MODEL_UNIT)
        }
        _ => return Json::Null,
    };
    let Some(r) = rig else { return Json::Null };
    let bones: Vec<Json> = (r.joints.iter())
        .map(|j| {
            let ([x, y, _], q, s) = (j.rest.t, j.rest.r, j.rest.s);
            let turn = -2.0 * q[2].atan2(q[3]).to_degrees();
            json!({ "name": j.name, "parent": j.parent, "position": [x / unit, -y / unit], "rotation": turn, "scale": [s[0], s[1]] })
        })
        .collect();
    let size = size.or(scene.canvas.size.map(|v| v as f32));
    json!({ "size": size, "bones": bones, "shapes": r.shapes, "hit": hit })
}

fn nested(prefix: &str, layer: &Layer, scene: &Scene, out: &mut BTreeMap<String, Json>) {
    out.insert(prefix.to_owned(), info(layer, scene));
    layer.children().iter().for_each(|c| nested(&format!("{prefix}.{}", c.id), c, scene, out));
}

fn stage(scene: &Scene) -> Json {
    let c = &scene.canvas;
    let (ambient, sky) = (c.ambient, c.sky);
    let camera3d = scene
        .camera3d
        .as_ref()
        .map(|c| json!({ "fov": c.fov, "eye": c.eye, "center": c.center, "up": c.up }));
    json!({ "background": c.background, "camera": c.camera, "parallax": c.parallax, "bloom": c.bloom,
        "ambient": ambient, "sky": sky, "camera3d": camera3d })
}

impl Setup {
    pub fn new(scene: &Scene, sources: &[Source], seed: u64, (locale, labels): (&str, &Json)) -> Setup {
        let params = scene.scripts.iter().map(|s| {
            let defaults = s
                .params
                .iter()
                .map(|(id, p)| (id.clone(), serde_json::to_value(&p.default).unwrap_or_default()));
            (s.path.clone(), defaults.collect())
        });
        let text = |path: &str| sources.iter().find(|(p, _)| p == path).map_or("", |(_, t)| t.as_str());
        let mut templates = BTreeMap::new();
        scene.templates.iter().for_each(|(id, t)| nested(id, t, scene, &mut templates));
        Setup {
            sources: sources.to_vec(),
            seed,
            locale: locale.to_owned(),
            labels: if labels.is_object() { labels.clone() } else { json!({}) },
            canvas: scene.canvas.size,
            listens: scene.listens.len(),
            mobile: false,
            params: params.collect(),
            uses: scene.scripts.iter().map(|s| (s.path.clone(), s.effective(text(&s.path)))).collect(),
            checked: true,
            sites: sites(scene),
            layers: scene.layers().map(|l| (l.id.clone(), info(l, scene))).collect(),
            templates,
            top: scene.layers.iter().map(|l| l.id.clone()).collect(),
            stage: stage(scene),
            pools: scene
                .pools
                .iter()
                .map(|(id, p)| (id.clone(), serde_json::to_value(p).unwrap_or_default()))
                .collect(),
            storage: Json::Null,
            folders: Vec::new(),
            media: crate::heard::listeners(scene),
            wall: None,
        }
    }

    pub fn plain(sources: &[Source]) -> Setup {
        let (sources, seed, labels, canvas) = (sources.to_vec(), 1, json!({}), [1920, 1080]);
        Setup { sources, seed, labels, canvas, ..Setup::default() }
    }

    pub fn bytes(&self) -> usize {
        self.sources.iter().map(|(_, s)| s.len()).sum()
    }

    pub fn fits(&self) -> Result<(), String> {
        match self.sources.iter().find(|(_, s)| s.len() > MAX_SCRIPT_BYTES) {
            Some((path, _)) => Err(format!("{path} is larger than 1 MiB")),
            None if self.bytes() > MAX_SCRIPT_BYTES => {
                Err("the scripts take more than 1 MiB together".into())
            }
            None => Ok(()),
        }
    }
}
