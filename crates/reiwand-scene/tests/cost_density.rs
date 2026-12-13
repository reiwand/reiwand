use reiwand_scene::{Quality, SCHEMA, Scene};

fn scene(effects: bool) -> Scene {
    let fx = if effects { serde_json::json!([{ "effect": "waves" }]) } else { serde_json::json!([]) };
    let text = serde_json::json!({ "schema": SCHEMA, "canvas": { "size": [1000, 500], "fit": "fill" },
        "assets": { "a": { "path": "a.png" } },
        "layers": [{ "id": "a", "type": "image", "image": "a", "size": [1000, 500], "effects": fx }] });
    Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap()
}

#[test]
fn a_magnified_scene_counts_its_layer_effects_at_the_density_of_their_pictures() {
    let (s, bare) = (scene(true), scene(false));
    assert_eq!(s.magnify((2000, 1000)), 2.0);
    assert!((s.magnify((500, 1000)) - 2.0).abs() < 1e-4);
    let base = bare.cost_at(Quality::Q3, 1.0);
    assert_eq!(bare.cost_at(Quality::Q3, 2.0), base);
    let (near, far) = (s.cost_at(Quality::Q3, 1.0) - base, s.cost_at(Quality::Q3, 2.0) - base);
    assert!(far > near * 0.3 && far <= near, "{far} against {near}: only the last pass stays on the screen");
    assert!(s.cost_at(Quality::Q2, 2.0) - bare.cost_at(Quality::Q2, 2.0) < far);
    assert_eq!(s.cost(Quality::Q3), near + base);
}

fn shrunk() -> Scene {
    let text = serde_json::json!({ "schema": SCHEMA, "canvas": { "size": [1000, 500], "fit": "fill" },
        "assets": { "a": { "path": "a.png" } },
        "layers": [{ "id": "a", "type": "image", "image": "a", "size": [1000, 500],
            "transform": { "scale": [0.5, 0.5] }, "effects": [{ "effect": "waves" }] }] });
    Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap()
}

#[test]
fn a_shrunk_picture_counts_its_real_texels() {
    let picture = shrunk();
    let a = picture.layers().next().unwrap();
    assert!((picture.thin(a, Quality::Q3, 1.0) - 2.0).abs() < 1e-4);
    assert!((picture.thin(a, Quality::Q2, 1.0) - 1.5).abs() < 1e-4, "the levels still lower it");
}

fn enlarged(kind: &str) -> Scene {
    let picture = match kind {
        "mesh" => {
            serde_json::json!({ "type": "mesh", "mesh": "m", "texture": "a" })
        }
        _ => serde_json::json!({ "type": "image", "image": "a" }),
    };
    let mut layer = serde_json::json!({ "id": "a", "size": [1000, 500],
        "transform": { "scale": [16, 16] }, "effects": [{ "effect": "waves" }] });
    picture.as_object().unwrap().iter().for_each(|(k, v)| layer[k] = v.clone());
    let text = serde_json::json!({ "schema": SCHEMA, "canvas": { "size": [1000, 500], "fit": "fill" },
        "assets": { "a": { "path": "a.png" }, "m": { "path": "m.glb" } }, "layers": [layer] });
    Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap()
}

#[test]
fn an_enlarged_picture_runs_on_its_own_texels_and_a_mesh_at_the_density_of_the_screen() {
    let thin = |s: &Scene, q: Quality| s.thin(s.layers().next().unwrap(), q, 1.0);
    let (image, mesh) = (enlarged("image"), enlarged("mesh"));
    assert!((thin(&image, Quality::Q3) - 1.0 / 16.0).abs() < 1e-4, "image {}", thin(&image, Quality::Q3));
    assert!(thin(&image, Quality::Q1) < thin(&image, Quality::Q3), "the levels still lower it");
    assert!((thin(&mesh, Quality::Q3) - 0.125).abs() < 1e-4, "mesh {}", thin(&mesh, Quality::Q3));
}
