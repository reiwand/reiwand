use super::measure;
use crate::Renderer;
use reiwand_scene::Scene;

const FLOCK: &str = r##"{ "schema": "reiwand.scene/2",
  "canvas": { "size": [320, 180], "background": "#102030" },
  "assets": { "photo": { "path": "p.png" } },
  "layers": [
    { "id": "lone", "type": "particles", "system": "last" },
    { "id": "flock", "type": "particles", "system": "root", "brightness": 1.5, "instance": { "brightness": 1.2 } } ],
  "particles": {
    "root": { "capacity": 8, "seed": 1, "emitters": [{ "shape": { "point": [80, 90] }, "bursts": [{ "count": 4 }] }],
      "init": { "life": [90, 90], "speed": [0, 0], "size": [30, 30] }, "render": { "brightness": 2 },
      "children": [{ "system": "glass", "on": "static" }, { "system": "last", "on": "static" }] },
    "glass": { "capacity": 8, "seed": 2, "emitters": [{ "shape": { "point": [80, 0] }, "bursts": [{ "count": 4 }] }],
      "init": { "life": [90, 90], "speed": [0, 0], "size": [30, 30] },
      "render": { "brightness": { "keys": [[0, 1], [2, 3]], "loop": "pingpong" },
        "refract": { "normal": "photo", "units": "size", "amount": 0.2, "color": "light" } },
      "children": [{ "system": "last", "on": "static" }] },
    "last": { "capacity": 8, "seed": 3, "emitters": [{ "shape": { "point": [40, 40] }, "bursts": [{ "count": 4 }] }],
      "init": { "life": [90, 90], "speed": [0, 0], "size": [20, 20] }, "render": { "brightness": 0.5 } } } }"##;

#[test]
fn a_steady_frame_of_a_flock_is_evaluated_without_allocating() {
    let Ok(own) = Renderer::new() else { return };
    let scene = Scene::load(&crate::whole::whole(FLOCK), &Default::default()).unwrap();
    let (view, _, [_, evaluated], _) = measure(&own, scene);
    assert!(view.left_out().is_empty() && view.stats().created == 0, "{:?}", view.stats());
    assert_eq!(evaluated, 0, "evaluating a steady frame allocated");
}
