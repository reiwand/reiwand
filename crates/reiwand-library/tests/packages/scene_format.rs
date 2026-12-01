use super::*;
use std::io::{Read, Write};

fn scene(schema: &str) -> String {
    let system = json!({ "capacity": 4, "emitters": [{ "shape": { "point": [0, 0] }, "rate": 1 }],
        "init": { "life": [1, 1], "speed": [0, 0], "size": [2, 2] },
        "forces": [{ "oscillate": { "what": "position", "from": "top", "freq": [1, 2], "scale": [0, 4],
            "phase": [0, 1], "mask": [1, 1], "number": "force", "y": "quarter_turn", "counted_from": "birth" } }] });
    let layers = json!([{ "blend_space": "canvas", "id": "p", "type": "particles", "system": "s" }]);
    let text = json!({ "schema": "reiwand.scene/9", "canvas": { "size": [64, 32] }, "layers": layers,
        "particles": { "s": system } });
    let mut doc: serde_json::Value = serde_json::from_str(&reiwand_fill::whole(&text.to_string())).unwrap();
    if schema != "reiwand.scene/9" {
        doc["schema"] = json!(schema);
        let wave = doc["particles"]["s"]["forces"][0]["oscillate"].as_object_mut().unwrap();
        ["number", "y", "counted_from"].iter().for_each(|k| drop(wave.remove(*k)));
    }
    doc.to_string()
}

fn previous(path: &Path) {
    let mut archive = zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
    let mut files = Vec::new();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).unwrap();
        let mut data = Vec::new();
        file.read_to_end(&mut data).unwrap();
        files.push((file.name().unwrap().into_owned(), data));
    }
    let mut out = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, data) in files {
        out.start_file(name.clone(), zip::write::SimpleFileOptions::default()).unwrap();
        let old = scene("reiwand.scene/8");
        out.write_all(if name == "scene.json" { old.as_bytes() } else { &data }).unwrap();
    }
    out.finish().unwrap();
}

#[test]
fn a_scene_of_the_previous_format_is_converted_when_the_library_reads_it_after_an_upgrade() {
    let dir = TempDir::new().unwrap();
    let (db, root, source) =
        (dir.path().join("library.db"), dir.path().join("pictures"), dir.path().join("dots"));
    let manifest = Manifest {
        schema: SCHEMA.into(),
        id: "org.example.dots".into(),
        version: "1.0.0".into(),
        title: "Dots".into(),
        license: "CC0-1.0".into(),
        kind: Kind::Scene,
        entry: "scene.json".into(),
        content: Some(Content { rating: Rating::General, descriptors: Vec::new() }),
        origin: Some(Origin::default()),
        photosensitive: Some(false),
        ..Default::default()
    };
    fs::create_dir_all(&source).unwrap();
    fs::create_dir_all(&root).unwrap();
    fs::write(source.join("manifest.json"), manifest.to_json().unwrap()).unwrap();
    fs::write(source.join("scene.json"), scene("reiwand.scene/9")).unwrap();
    let wpak = root.join("dots.wpak");
    reiwand_format::build(&source, &wpak, &Limits::default()).unwrap();
    let mut library = Library::open(&db).unwrap();
    let folder = library.add_folder(&root, true).unwrap();
    library.scan(&folder, NOW).unwrap();
    previous(&wpak);
    let kept = fs::read(&wpak).unwrap();
    Connection::open(&db).unwrap().execute("UPDATE items SET pkg_read = NULL", []).unwrap();
    assert_eq!(library.reread().unwrap(), 1);
    let item = library.search("", NOW, 0, 10).unwrap().remove(0);
    assert_eq!(item.meta.error, None);
    assert!(reiwand_format::open(&wpak, &Limits::default()).is_ok());
    assert_eq!(fs::read(reiwand_format::upgrade::backup_of(&wpak)).unwrap(), kept);
}
