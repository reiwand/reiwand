use crate::bench::Panel;
use crate::benchdesk::Chosen;
use crate::benchdesk::Desk;
use crate::benchkits::{Kit, full as kit};
use crate::benchplace::close;
use crate::benchstore::{Loaded, load_from, text};
use serde_json::{Value, json};

#[test]
fn a_broken_layout_goes_back_to_how_it_comes_and_the_others_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("workbench.json");
    let desk = Desk::default().put(close(&kit(Kit::Scene), Panel::Timeline).unwrap()).unwrap();
    let desk = desk.save_as("Mine").unwrap();
    let mut written: Value = serde_json::from_str(&text(&desk)).unwrap();
    written["content"]["factory"]["wallpaper"]["root"] = json!({ "group": { "panels": ["canvas"] } });
    written["content"]["own"][0]["view"]["closed"] = json!(["nothing"]);
    std::fs::write(&path, written.to_string()).unwrap();
    let Loaded::Mended(read, said) = load_from(&path) else { panic!("the file was not mended") };
    assert!(said.contains("Wallpaper") && said.contains("Mine"), "{said}");
    assert_eq!(read.factory.scene, desk.factory.scene);
    assert_eq!(read.factory.wallpaper, Desk::default().factory.wallpaper);
    assert!(read.own.is_empty() && read.chosen == Chosen::Factory(Kit::Scene));
}

#[test]
fn an_odd_value_anywhere_is_read_mended_or_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("workbench.json");
    let written: Value = serde_json::from_str(&text(&Desk::default().save_as("Mine").unwrap())).unwrap();
    let odd =
        [json!(null), json!(-1), json!(1e308), json!(u64::MAX), json!(""), json!([]), json!({}), json!("x")];
    let mut places = Vec::new();
    walk(&written, String::new(), &mut places);
    let mut tried = 0;
    for place in &places {
        for value in &odd {
            let mut broken = written.clone();
            *broken.pointer_mut(place).unwrap() = value.clone();
            std::fs::write(&path, broken.to_string()).unwrap();
            let _ = load_from(&path);
            tried += 1;
        }
    }
    let whole = written.to_string();
    for cut in (0..whole.len()).step_by(97) {
        std::fs::write(&path, &whole[..cut]).unwrap();
        assert!(matches!(load_from(&path), Loaded::Refused(_) | Loaded::Fresh), "cut at {cut}");
    }
    assert!(tried > 1000, "{tried}");
}

fn walk(value: &Value, here: String, out: &mut Vec<String>) {
    out.push(here.clone());
    match value {
        Value::Object(map) => map.iter().for_each(|(k, v)| walk(v, format!("{here}/{k}"), out)),
        Value::Array(list) => list.iter().enumerate().for_each(|(i, v)| walk(v, format!("{here}/{i}"), out)),
        _ => {}
    }
}
