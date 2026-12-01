use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

fn field(sense: Option<&str>) -> Value {
    sensed("sample_y", sense)
}

fn sensed(key: &str, sense: Option<&str>) -> Value {
    let mut n = json!({ "strength": { "min": 40, "max": 160 }, "phase": { "min": 0, "max": 600 },
        "scale": 0.003, "drift": 20, "mask": [1, 0.6, 0] });
    if let Some(s) = sense {
        n[key] = json!(s);
    }
    json!({ "noise_field": n })
}

fn project(state: &tempfile::TempDir) -> (tempfile::TempDir, Project, String) {
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("particles", "org.example.sense", "Sense", "en").unwrap();
    let p = Project::create(&root.path().join("sense"), doc).unwrap();
    let system = p.doc["scene"]["particles"].as_object().unwrap().keys().next().unwrap().clone();
    (root, p, system)
}

fn forces(p: &Project, system: &str) -> Vec<Value> {
    p.doc["scene"]["particles"][system]["forces"].as_array().unwrap().clone()
}

#[test]
fn a_noise_field_reads_y_downwards_until_an_action_turns_it_upwards() {
    let state = tempfile::tempdir().unwrap();
    let (_root, mut p, system) = project(&state);
    run(&mut p, json!({"particles": {"force": {"system": system, "force": field(None)}}})).unwrap();
    let index = forces(&p, &system).len() - 1;
    assert_eq!(forces(&p, &system)[index]["noise_field"]["sample_y"], json!("down"));
    let turned =
        json!({"particles": {"force": {"system": system, "index": index, "force": field(Some("up"))}}});
    run(&mut p, turned).unwrap();
    assert_eq!(forces(&p, &system)[index]["noise_field"]["sample_y"], json!("up"));
    let wrong =
        json!({"particles": {"force": {"system": system, "index": index, "force": field(Some("sideways"))}}});
    assert!(run(&mut p, wrong).is_err());
    assert_eq!(
        forces(&p, &system)[index]["noise_field"]["sample_y"],
        json!("up"),
        "a refused word changes nothing"
    );
}

#[test]
fn a_noise_field_reads_depth_away_from_the_viewer_until_an_action_turns_it_toward() {
    let state = tempfile::tempdir().unwrap();
    let (_root, mut p, system) = project(&state);
    let depth = |p: &Project| forces(p, &system).last().unwrap()["noise_field"]["sample_depth"].clone();
    run(&mut p, json!({"particles": {"force": {"system": system, "force": sensed("sample_depth", None)}}}))
        .unwrap();
    let index = forces(&p, &system).len() - 1;
    assert_eq!(depth(&p), json!("away"));
    let force = |s: &str| json!({"particles": {"force": {"system": system, "index": index, "force": sensed("sample_depth", Some(s))}}});
    run(&mut p, force("toward")).unwrap();
    assert_eq!(depth(&p), json!("toward"));
    assert!(run(&mut p, force("sideways")).is_err());
    assert_eq!(depth(&p), json!("toward"), "a refused word changes nothing");
}

#[test]
fn a_noise_field_drifts_during_the_prewarm_until_an_action_starts_its_clock_with_the_first_frame() {
    let state = tempfile::tempdir().unwrap();
    let (_root, mut p, system) = project(&state);
    let clock = |p: &Project| forces(p, &system).last().unwrap()["noise_field"]["clock"].clone();
    run(&mut p, json!({"particles": {"force": {"system": system, "force": sensed("clock", None)}}})).unwrap();
    let index = forces(&p, &system).len() - 1;
    assert_eq!(clock(&p), json!("with_prewarm"));
    let force = |s: &str| json!({"particles": {"force": {"system": system, "index": index, "force": sensed("clock", Some(s))}}});
    run(&mut p, force("after_prewarm")).unwrap();
    assert_eq!(clock(&p), json!("after_prewarm"));
    assert!(run(&mut p, force("sometimes")).is_err());
    assert_eq!(clock(&p), json!("after_prewarm"), "a refused word changes nothing");
}
