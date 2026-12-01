use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

fn field(sense: Option<&str>) -> Value {
    let mut n = json!({ "strength": { "min": 40, "max": 160 }, "phase": { "min": 0, "max": 600 },
        "scale": 0.003, "drift": 20, "mask": [1, 0.6, 0] });
    if let Some(s) = sense {
        n["sample_y"] = json!(s);
    }
    json!({ "noise_field": n })
}

fn forces(p: &Project, system: &str) -> Vec<Value> {
    p.doc["scene"]["particles"][system]["forces"].as_array().unwrap().clone()
}

#[test]
fn a_noise_field_reads_y_downwards_until_an_action_turns_it_upwards() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("particles", "org.example.sense", "Sense", "en").unwrap();
    let mut p = Project::create(&root.path().join("sense"), doc).unwrap();
    let system = p.doc["scene"]["particles"].as_object().unwrap().keys().next().unwrap().clone();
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
