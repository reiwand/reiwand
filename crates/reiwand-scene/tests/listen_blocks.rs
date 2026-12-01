use reiwand_scene::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn listening(channels: &[&str], kind: &str) -> Result<Scene, SceneError> {
    let listen = |c: &&str| json!({ "kind": kind, "unit": "amplitude", "channel": c, "analysis": "blocks" });
    let listens: Vec<_> = channels.iter().map(listen).collect();
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [64, 32] }, "listens": listens, "layers": [] });
    Scene::load(&reiwand_fill::whole(&text.to_string()), &BTreeMap::new())
}

#[test]
fn a_listen_on_blocks_hands_over_the_tables_as_they_are_shown() {
    let scene = listening(&["left", "right"], "absolute").unwrap();
    let mut rt = Runtime::new(Arc::new(scene), Values::new());
    let mut blocks = [[0.0; BANDS]; 2];
    (blocks[0][5], blocks[1][5]) = (0.9, 0.3);
    rt.advance(1.0 / 60.0);
    rt.set_audio(AudioFrame { blocks, silent: false, ..AudioFrame::default() });
    let heard: Vec<f32> = rt.heard().iter().map(|b| b[5]).collect();
    assert_eq!(heard, [0.9, 0.3], "{heard:?}");
}

#[test]
fn a_listen_on_blocks_takes_only_absolute_amplitude() {
    let found = format!("{:?}", listening(&["left"], "relative").unwrap_err());
    assert!(found.contains("/listens/0/kind"), "{found}");
}

#[test]
fn a_listen_on_blocks_leaves_the_mean_to_the_processed_outputs() {
    let found = format!("{:?}", listening(&["left", "average"], "absolute").unwrap_err());
    assert!(found.contains("/listens/1/channel") && found.contains("OneSide"), "{found}");
}
