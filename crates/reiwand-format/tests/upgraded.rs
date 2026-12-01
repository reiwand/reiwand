mod common;

use reiwand_format::upgrade::{Upgraded, backup_of, package};
use reiwand_format::{Kind, Limits, build, open};
use serde_json::{Value, json};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

fn scene() -> Value {
    let system = json!({ "capacity": 4, "emitters": [{ "shape": { "point": [0, 0] }, "rate": 1 }],
        "init": { "life": [1, 1], "speed": [0, 0], "size": [2, 2] },
        "forces": [{ "oscillate": { "what": "position", "from": "top", "freq": [1, 2], "scale": [0, 4],
            "phase": [0, 1], "mask": [1, 1], "number": "force", "y": "quarter_turn", "counted_from": "birth" } }],
        "perspective": { "focal": 500, "near": 1, "drag": "plane" } });
    let layers = json!([{ "blend_space": "canvas", "id": "p", "type": "particles", "system": "s" }]);
    let text = json!({ "schema": "reiwand.scene/9", "canvas": { "size": [64, 32] }, "layers": layers,
        "particles": { "s": system } });
    serde_json::from_str(&common::whole(&text.to_string())).unwrap()
}

fn previous(mut doc: Value) -> String {
    doc["schema"] = json!("reiwand.scene/8");
    let wave = doc["particles"]["s"]["forces"][0]["oscillate"].as_object_mut().unwrap();
    ["number", "y", "counted_from"].iter().for_each(|k| drop(wave.remove(*k)));
    doc.to_string()
}

fn rewritten(from: &Path, to: &Path, scene: &str) {
    let mut archive = zip::ZipArchive::new(fs::File::open(from).unwrap()).unwrap();
    let mut out = zip::ZipWriter::new(fs::File::create(to).unwrap());
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).unwrap();
        let name = file.name().unwrap().into_owned();
        let mut data = Vec::new();
        file.read_to_end(&mut data).unwrap();
        out.start_file(name.clone(), zip::write::SimpleFileOptions::default()).unwrap();
        out.write_all(if name == "scene.json" { scene.as_bytes() } else { &data }).unwrap();
    }
    out.finish().unwrap();
}

fn entry(path: &Path, name: &str) -> String {
    let mut text = String::new();
    zip::ZipArchive::new(fs::File::open(path).unwrap())
        .unwrap()
        .by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

#[test]
fn a_package_of_the_previous_scene_format_is_converted_once_and_its_file_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, built, old) =
        (tmp.path().join("src"), tmp.path().join("built.wpak"), tmp.path().join("old.wpak"));
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("manifest.json"), common::manifest(Kind::Scene).to_json().unwrap()).unwrap();
    fs::write(src.join("scene.json"), scene().to_string()).unwrap();
    build(&src, &built, &Limits::default()).unwrap();
    rewritten(&built, &old, &previous(scene()));
    let before = fs::read(&old).unwrap();
    assert!(open(&old, &Limits::default()).is_err(), "the reader reads only the current format");
    let Upgraded::Done { backup } = package(&old).unwrap() else { panic!("the package was not converted") };
    assert_eq!(backup, backup_of(&old));
    assert_eq!(fs::read(&backup).unwrap(), before, "the old file is kept beside it");
    open(&old, &Limits::default()).unwrap();
    let read: Value = serde_json::from_str(&entry(&old, "scene.json")).unwrap();
    assert_eq!(read, scene());
    assert_eq!(package(&old).unwrap(), Upgraded::Nothing, "a second run changes nothing");
    assert_eq!(package(&built).unwrap(), Upgraded::Nothing, "a current package is left as it is");
}
