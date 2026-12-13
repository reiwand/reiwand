use super::*;
use reiwand_scene::LayerRead;

#[test]
fn a_script_reads_512_layers_and_is_told_when_it_asks_for_more() {
    let source = r#"import { scene } from "reiwand";
        for (let i = 0; i < 514; i++) scene.layer("l" + i);
        export function update() {}"#;
    let mut script = load(source);
    let out = update(&mut script, 0.0).unwrap();
    let told =
        "warn main.js: scripts read at most 512 layers and rigs: l512 and those asked for after it read null";
    assert_eq!((out.watch.len(), out.watch.last().map(String::as_str)), (512, Some("l511")));
    assert_eq!(out.console, [told]);
}

#[test]
fn a_value_another_script_wrote_is_read_back_from_then_on() {
    let early = r#"import { scene } from "reiwand";
        const m = scene.layer("m");
        export function update() { scene.layer("early").text = String(m.opacity); }"#;
    let late = r#"import { scene } from "reiwand";
        const m = scene.layer("m");
        export function update() { m.opacity = 0.25; scene.layer("late").text = String(m.opacity); }"#;
    let mut script = plain(&[("early.js", early), ("late.js", late)], 1).unwrap();
    let reads = [("m".to_string(), LayerRead { opacity: 0.5, ..LayerRead::default() })];
    let mut told = |time: f64| {
        let out = script.update(&Frame { reads: &reads, ..Frame::at(time) }).unwrap();
        (layer(&out, "early").text.unwrap(), layer(&out, "late").text.unwrap())
    };
    assert_eq!(told(0.0), ("0.5".to_string(), "0.25".to_string()));
    assert_eq!(told(1.0), ("0.25".to_string(), "0.25".to_string()));
}
