use crate::gpu::renderer;
use crate::molds::{SIZE, quad, scene};
use reiwand_core::Fit;
use reiwand_render::{Layer, Renderer, SceneAssets};
use reiwand_scene::{Mesh, Quality, Runtime, ScriptOutputs, Values};
use serde_json::{Value, json};
use std::sync::Arc;

struct Show {
    r: &'static Renderer,
    view: reiwand_render::SceneView,
    runtime: Runtime,
}

impl Show {
    fn new(r: &'static Renderer, layers: Value) -> Show {
        let pool = json!({ "type": "mesh", "max": 4, "max_vertices": 64 });
        let scene = scene(json!({ "pools": { "bar": pool, "wall": pool }, "layers": layers }));
        let view = r.scene_view(&scene, &SceneAssets::default(), &Values::new()).unwrap();
        Show { r, view, runtime: Runtime::new(Arc::new(scene), Values::new()) }
    }

    fn give(&mut self, generation: u64, wide: f32) -> bool {
        let (vertices, indices) =
            if wide > 0.0 { quad(0.0, 0.0, wide, 90.0, [1.0; 4]) } else { Default::default() };
        let mesh = Mesh { generation, shapes: u32::from(wide > 0.0), vertices, indices };
        let (vertices, indices) = quad(0.0, 0.0, 160.0, 90.0, [0.6, 0.6, 0.6, 1.0]);
        let wall = Mesh { generation: 1, shapes: 1, vertices, indices };
        let meshes = [("bar".into(), Arc::new(mesh)), ("wall".into(), Arc::new(wall))].into();
        self.runtime.set_script(ScriptOutputs { meshes, ..ScriptOutputs::default() })
    }

    fn row(&mut self) -> Vec<u8> {
        self.runtime.advance(1.0 / 60.0);
        let frame = self.runtime.frame(self.view.view(SIZE), Quality::Q3);
        let image =
            self.r.render_scene(&mut self.view, &self.runtime, &frame, SIZE, Quality::Q3, &[]).unwrap();
        let layer = Layer {
            image: Some(image),
            fit: Fit::Stretch,
            background: [0; 3],
            opacity: 1.0,
            uv: None,
            relief: None,
            flip: [false; 2],
            grade: None,
        };
        let (mut target, mut out) = (self.r.create_target(SIZE.0, SIZE.1).unwrap(), Vec::new());
        self.r.render_layers(&mut target, &[layer], &mut out).unwrap();
        out[(45 * SIZE.0 * 4) as usize..(46 * SIZE.0 * 4) as usize].to_vec()
    }
}

fn shown() -> Vec<(&'static str, Value)> {
    let bar = |more: Value| {
        let mut l = json!({ "id": "bar", "type": "video", "video": "bar" });
        l.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        l
    };
    let solid = |id: &str, more: Value| {
        let mut l = json!({ "id": id, "type": "solid", "color": "#40a060", "size": [160, 90],
            "transform": { "position": [80, 45] } });
        l.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        l
    };
    let small = |id: &str| {
        solid(
            id,
            json!({ "size": [4, 4], "transform": { "position": [4, 4] },
            "opacity": { "keys": [[0, 0.2], [1, 1]], "loop": "pingpong" } }),
        )
    };
    let tint = json!([{ "effect": "tint", "params": { "color": "#ff8080", "blend": "multiply" } }]);
    let hidden = bar(json!({ "visible": false }));
    let masked = json!([{ "effect": "tint", "params": { "color": "#ff0000" },
        "mask": { "layer": "bar", "channel": "a" } }]);
    let given = json!([{ "effect": "blend_texture", "params": { "amount": 1, "blend": "normal", "texture": { "layer": "bar" } } }]);
    let lamp = json!({ "id": "lamp", "type": "light", "light": "spot", "color": "#ffffff", "intensity": 2,
        "radius": 800, "z": 120, "cone": [80, 90], "texture": { "layer": "bar" },
        "transform": { "position": [80, 45], "tilt": [89, 0] } });
    vec![
        ("alone", json!([bar(json!({}))])),
        ("under something that moves", json!([bar(json!({})), small("s")])),
        ("with an effect", json!([small("s"), bar(json!({ "effects": tint }))])),
        ("kept", json!([small("s"), bar(json!({ "cache": true }))])),
        (
            "in a group",
            json!([small("s"), { "id": "g", "type": "group", "opacity": 0.5, "layers": [bar(json!({}))] }]),
        ),
        (
            "as a mask",
            json!([small("s"), hidden, solid("w", json!({ "mask": { "layer": "bar", "channel": "a" } }))]),
        ),
        ("as the mask of an effect", json!([hidden, solid("w", json!({ "effects": masked }))])),
        ("as the picture of an effect", json!([hidden, solid("w", json!({ "effects": given }))])),
        (
            "through a light",
            json!([hidden, { "id": "w", "type": "video", "video": "wall", "lighting": { "roughness": 1, "reflection": 0, "emissive": 0, "strength": 1 } }, lamp]),
        ),
    ]
}

#[test]
fn a_shape_a_script_changes_is_seen_in_that_frame_wherever_its_pool_is_shown() {
    let Some(r) = renderer() else { return };
    for (name, layers) in shown() {
        let fresh = |wide: f32| {
            let mut one = Show::new(r, layers.clone());
            one.give(1, wide);
            one.row()
        };
        let (narrow, wide, none) = (fresh(40.0), fresh(120.0), fresh(0.0));
        assert!(narrow != wide && wide != none, "{name}: the case shows nothing");
        let mut show = Show::new(r, layers.clone());
        let steps = [
            (1, 40.0, &narrow),
            (1, 40.0, &narrow),
            (2, 120.0, &wide),
            (3, 40.0, &narrow),
            (3, 40.0, &narrow),
            (4, 0.0, &none),
            (5, 120.0, &wide),
        ];
        for (k, (generation, width, want)) in steps.into_iter().enumerate() {
            show.give(generation, width);
            let found = show.row();
            let most = found.iter().zip(want).map(|(a, b)| a.abs_diff(*b)).max();
            assert!(most <= Some(2), "{name}, step {k}: {most:?} from the shape drawn anew");
        }
    }
}

#[test]
fn a_pool_that_does_not_change_asks_for_no_frame_and_is_not_drawn_again() {
    let Some(r) = renderer() else { return };
    for (name, layers) in shown().into_iter().filter(|(_, l)| !l.to_string().contains("keys")) {
        let mut show = Show::new(r, layers);
        assert!(show.give(1, 40.0), "{name}: a new shape asks for a frame");
        show.row();
        assert!(!show.give(1, 40.0), "{name}: the same shape asks for no frame");
        show.row();
        let stats = show.view.stats();
        assert_eq!((stats.passes, stats.draws), (0, 0), "{name}: a still shape was drawn again");
        assert!(show.give(2, 120.0), "{name}: a changed shape asks for a frame");
        show.row();
        assert!(show.view.stats().passes > 0, "{name}: a changed shape was not drawn");
    }
}
