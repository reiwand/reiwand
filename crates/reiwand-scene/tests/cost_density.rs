use reiwand_scene::{Quality, SCHEMA, Scene};

fn scene(effects: bool) -> Scene {
    let fx = if effects { serde_json::json!([{ "effect": "waves" }]) } else { serde_json::json!([]) };
    let text = serde_json::json!({ "schema": SCHEMA, "canvas": { "size": [1000, 500], "fit": "fill" },
        "assets": { "a": { "path": "a.png" } },
        "layers": [{ "blend_space": "canvas", "id": "a", "type": "image", "image": "a", "size": [1000, 500], "effects": fx }] });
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
    assert!(far > 0.0 && far < near * 0.3, "{far} against {near}");
    assert!(s.cost_at(Quality::Q2, 2.0) - bare.cost_at(Quality::Q2, 2.0) < far);
    assert_eq!(s.cost(Quality::Q3), near + base);
}

fn shrunk(density: &str) -> Scene {
    let text = serde_json::json!({ "schema": SCHEMA, "canvas": { "size": [1000, 500], "fit": "fill" },
        "assets": { "a": { "path": "a.png" } },
        "layers": [{ "blend_space": "canvas", "id": "a", "type": "image", "image": "a", "size": [1000, 500],
            "transform": { "scale": [0.5, 0.5] }, "effects": [{ "effect": "waves" }], "effect_density": density }] });
    Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap()
}

#[test]
fn a_shrunk_picture_with_the_picture_density_counts_its_real_texels() {
    let (picture, screen) = (shrunk("picture"), shrunk("screen"));
    fn a(s: &Scene) -> &reiwand_scene::Layer {
        s.layers().next().unwrap()
    }
    assert_eq!(screen.thin(a(&screen), Quality::Q3, 1.0), 1.0);
    assert!((picture.thin(a(&picture), Quality::Q3, 1.0) - 2.0).abs() < 1e-4);
    assert!((picture.thin(a(&picture), Quality::Q2, 1.0) - 1.5).abs() < 1e-4, "the levels still lower it");
    assert!(picture.cost(Quality::Q3) > screen.cost(Quality::Q3));
}

#[test]
fn a_layer_with_effects_must_say_where_they_run() {
    let mut text: serde_json::Value =
        serde_json::from_str(&reiwand_fill::whole(&shrunk("screen").to_json().unwrap())).unwrap();
    text["layers"][0]["effect_density"] = serde_json::Value::Null;
    let read: Scene = serde_json::from_value(text).unwrap();
    let issues = read.validate(&Default::default());
    assert!(
        issues.contains(&reiwand_scene::Issue::Required("/layers/0/effect_density".into())),
        "{issues:?}"
    );
}
