use reiwand_scene::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

#[test]
fn a_listen_reads_the_channel_it_names() {
    let listen = |channel: &str| json!({ "kind": "absolute", "unit": "amplitude", "channel": channel });
    let listens = json!([listen("left"), listen("right"), listen("average")]);
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [64, 32] }, "listens": listens, "layers": [] });
    let scene = Scene::load(&reiwand_fill::whole(&text.to_string()), &BTreeMap::new()).unwrap();
    let mut rt = Runtime::new(Arc::new(scene), Values::new());
    let mut power = [[0.0; BANDS]; 2];
    (power[0][3], power[1][3]) = (0.64, 0.04);
    rt.advance(1.0);
    rt.set_audio(AudioFrame { power, silent: false, ..AudioFrame::default() });
    let heard: Vec<f32> = rt.heard().iter().map(|b| b[3]).collect();
    assert!((heard[0] - 0.8).abs() < 1e-3 && (heard[1] - 0.2).abs() < 1e-3, "{heard:?}");
    assert!((heard[2] - 0.5).abs() < 1e-3, "{heard:?}");
}

#[test]
fn a_given_row_replaces_what_one_listen_hands_over_until_the_scene_hears_again() {
    let listen = |channel: &str| json!({ "kind": "absolute", "unit": "amplitude", "channel": channel });
    let listens = json!([listen("left"), listen("right")]);
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [64, 32] }, "listens": listens, "layers": [] });
    let scene = Scene::load(&reiwand_fill::whole(&text.to_string()), &BTreeMap::new()).unwrap();
    let mut rt = Runtime::new(Arc::new(scene), Values::new());
    let row: [f32; BANDS] = std::array::from_fn(|i| i as f32 * 3.0);
    rt.give_heard(1, row);
    rt.give_heard(7, row);
    assert_eq!(rt.heard(), [[0.0; BANDS], row]);
    let mut power = [[0.0; BANDS]; 2];
    (power[0][3], power[1][3]) = (0.64, 0.04);
    rt.advance(1.0);
    rt.set_audio(AudioFrame { power, silent: false, ..AudioFrame::default() });
    rt.give_heard(0, row);
    assert_eq!(rt.heard()[0], row);
    assert!((rt.heard()[1][3] - 0.2).abs() < 1e-3, "the other listen hears as usual");
    rt.advance(1.0);
    rt.set_audio(AudioFrame { power, silent: false, ..AudioFrame::default() });
    assert!((rt.heard()[0][3] - 0.8).abs() < 1e-3, "a frame without a row hears as usual");
    rt.give_heard(0, row);
    rt.give_reduced(0, &[2.0; 32]);
    rt.give_reduced(9, &[2.0; 16]);
    assert_eq!(rt.heard_reduced(), [(0, vec![2.0; 32])]);
    rt.rehear();
    assert!(rt.heard_reduced().is_empty() && (rt.heard()[0][3] - 0.8).abs() < 1e-3);
}
