use super::*;

#[test]
fn packages_are_read_again_after_an_upgrade_and_titles_follow_the_language() {
    let dir = TempDir::new().unwrap();
    let (db, root) = (dir.path().join("library.db"), dir.path().join("pictures"));
    let titles = BTreeMap::from([("en".to_string(), "Storm".to_string()), ("de".into(), "Sturm".into())]);
    build(&root, "storm", Rating::General, false, Text::Localized(titles));
    let mut library = Library::open(&db).unwrap();
    let source = library.add_folder(&root, true).unwrap();
    library.scan(&source, NOW).unwrap();
    assert_eq!(library.reread().unwrap(), 0);
    let mut items = library.search("", NOW, 0, 10).unwrap();
    let uid = items[0].uid.clone();
    let title = |library: &Library, languages: &[&str], items: &mut Vec<reiwand_library::Item>| {
        let languages: Vec<String> = languages.iter().map(|l| l.to_string()).collect();
        library.localize(items, &languages).unwrap();
        items[0].title.clone()
    };
    assert_eq!(
        (title(&library, &["de_DE"], &mut items), title(&library, &["fr"], &mut items)),
        ("Sturm".into(), "Storm".into())
    );
    let older = "UPDATE items SET pkg_read = NULL, facets = NULL, content = NULL, pkg_id = NULL, title = 'storm', \
        error = 'this package needs a newer version of Reiwand: it uses the feature meshes'";
    Connection::open(&db).unwrap().execute(older, []).unwrap();
    assert_eq!(library.reread().unwrap(), 1);
    let item = library.item(&uid).unwrap();
    let package = item.package.unwrap();
    assert_eq!(
        (item.meta.error, package.content.as_deref(), package.facets),
        (None, Some("general"), ["android", "desktop", "landscape", "localized"].map(String::from).to_vec())
    );
    assert!(["Storm", "Sturm"].contains(&item.title.as_str()), "{}", item.title);
    library.set_title(&uid, "Mine").unwrap();
    let mut items = vec![library.item(&uid).unwrap()];
    assert_eq!(title(&library, &["de"], &mut items), "Mine");
}

#[test]
fn packages_this_device_cannot_show_keep_their_details_and_say_why() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().join("pictures");
    build(&root, "phone", Rating::General, false, "Phone".into());
    build(&root, "mirror", Rating::General, false, "Mirror".into());
    let edit = |name: &str, change: fn(&mut serde_json::Value)| {
        let source = dir.path().join(name);
        let mut manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(source.join("manifest.json")).unwrap()).unwrap();
        change(&mut manifest);
        fs::write(source.join("manifest.json"), reiwand_fill::manifests::whole(&manifest.to_string()))
            .unwrap();
        reiwand_format::build(&source, root.join(format!("{name}.wpak")), &Limits::default()).unwrap();
    };
    edit("phone", |m| {
        (m["platforms"], m["requires"]) = (json!(["android"]), json!({"features": ["platforms"]}))
    });
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/blue-64x32.avif");
    fs::copy(fixture, dir.path().join("mirror").join("image.avif")).unwrap();
    edit("mirror", |m| (m["entry"], m["requires"]) = (json!("image.avif"), json!({"features": ["avif"]})));
    let mut library = Library::open(dir.path().join("library.db")).unwrap();
    let source = library.add_folder(&root, true).unwrap();
    library.scan(&source, NOW).unwrap();
    let found = |title: &str| library.search(title, NOW, 0, 1).unwrap().remove(0);
    let (phone, mirror) = (found("Phone"), found("Mirror"));
    assert_eq!(phone.meta.error.as_deref(), Some("this package is made for Android only"));
    assert_eq!(phone.package.unwrap().facets, ["android", "landscape"]);
    let error = mirror.meta.error.unwrap();
    assert!(
        error.contains("needs a newer version") && error.contains("avif (uses pictures in the AVIF"),
        "{error}"
    );
    assert_eq!(mirror.package.unwrap().id, "org.example.mirror");
}

#[test]
fn packages_refused_by_the_strike_book_are_read_again_when_effects_are_retried() {
    let dir = TempDir::new().unwrap();
    let (db, root) = (dir.path().join("library.db"), dir.path().join("pictures"));
    package(&root, "storm", Rating::General, false);
    package(&root, "calm", Rating::General, false);
    let mut library = Library::open(&db).unwrap();
    let source = library.add_folder(&root, true).unwrap();
    library.scan(&source, NOW).unwrap();
    let blocked = "invalid scene: /effects/s: its shader is not checked again: it stopped the graphics card";
    let other = "this package needs a newer version of Reiwand";
    let refuse = "UPDATE items SET error = ?1, pkg_id = NULL, title = 'storm' WHERE path LIKE '%storm%'";
    let connection = Connection::open(&db).unwrap();
    connection.execute(refuse, [blocked]).unwrap();
    connection.execute("UPDATE items SET error = ?1 WHERE path LIKE '%calm%'", [other]).unwrap();
    let storm = library.search("storm", NOW, 0, 10).unwrap().remove(0).uid;
    assert_eq!(library.recheck("not checked again").unwrap(), std::slice::from_ref(&storm));
    let item = library.item(&storm).unwrap();
    assert_eq!((item.meta.error, item.package.map(|p| p.id)), (None, Some("org.example.storm".into())));
    assert!(library.recheck("not checked again").unwrap().is_empty());
    let calm = library.search("calm", NOW, 0, 10).unwrap().remove(0);
    assert_eq!(calm.meta.error.as_deref(), Some(other), "only refusals from the book are read again");
}

#[test]
fn a_package_is_found_by_its_title_in_every_language_under_every_filter() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().join("pictures");
    let titles = BTreeMap::from([
        ("en".to_string(), "Turning crate".to_string()),
        ("de".into(), "Drehende Kiste".into()),
    ]);
    build(&root, "crate", Rating::General, false, Text::Localized(titles));
    let mut library = Library::open_in_memory().unwrap();
    let source = library.add_folder(&root, true).unwrap();
    library.scan(&source, NOW).unwrap();
    let found = |library: &Library, query: &str| library.search(query, NOW, 0, 10).unwrap().len();
    for filter in ["", "kind:image", "kind:video", "kind:scene", "kind:web", "kind:package", "fav:"] {
        let every = found(&library, filter);
        for word in ["Kiste", "Drehende", "Turning", "crate"] {
            assert_eq!(found(&library, &format!("{filter} {word}")), every, "{filter} {word}");
        }
        assert_eq!(found(&library, &format!("{filter} Nadie")), 0, "{filter}");
    }
    assert_eq!(found(&library, "Kiste"), 1);
    let uid = library.search("", NOW, 0, 1).unwrap()[0].uid.clone();
    library.set_title(&uid, "Mine").unwrap();
    assert_eq!((found(&library, "Kiste"), found(&library, "Mine")), (0, 1));
}

#[test]
fn a_package_no_longer_read_keeps_its_id_version_and_kind_also_when_read_again() {
    let dir = TempDir::new().unwrap();
    let (db, root) = (dir.path().join("library.db"), dir.path().join("pictures"));
    fs::create_dir_all(&root).unwrap();
    let manifest = Manifest {
        schema: SCHEMA.into(),
        id: "org.example.dusk".into(),
        version: "1.22.0".into(),
        title: "Dusk".into(),
        license: "CC0-1.0".into(),
        kind: Kind::Scene,
        entry: "scene.json".into(),
        content: Some(Content { rating: Rating::General, descriptors: Vec::new() }),
        photosensitive: Some(false),
        origin: Some(Origin::default()),
        ..Default::default()
    };
    let mut zip = zip::ZipWriter::new(fs::File::create(root.join("dusk.wpak")).unwrap());
    for (name, text) in [
        ("manifest.json", manifest.to_json().unwrap()),
        ("scene.json", r#"{"schema": "reiwand.scene/2"}"#.into()),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut zip, text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    let mut library = Library::open(&db).unwrap();
    let source = library.add_folder(&root, true).unwrap();
    library.scan(&source, NOW).unwrap();
    let kept = |library: &Library| {
        let item = library.search("", NOW, 0, 1).unwrap().remove(0);
        let package = item.package.map(|p| (p.id, p.version, p.kind));
        (item.meta.error.is_some_and(|e| e.contains("reiwand.scene/2")), package)
    };
    let dusk = (true, Some(("org.example.dusk".into(), "1.22.0".into(), "scene".into())));
    assert_eq!(kept(&library), dusk);
    let lost = "UPDATE items SET pkg_read = NULL, pkg_id = NULL, pkg_version = NULL, pkg_type = NULL, license = NULL";
    Connection::open(&db).unwrap().execute(lost, []).unwrap();
    assert_eq!(library.reread().unwrap(), 1);
    assert_eq!(kept(&library), dusk);
    build(&root, "fine", Rating::General, false, "Fine".into());
    library.scan(&source, NOW).unwrap();
    let found =
        |query: &str| library.search(query, NOW, 0, 10).unwrap().into_iter().map(|i| (i.title, i.unread));
    let (unread, fine) = (found("unread:yes").collect::<Vec<_>>(), found("unread:no").collect::<Vec<_>>());
    assert_eq!((unread, fine), (vec![("dusk".to_string(), true)], vec![("Fine".to_string(), false)]));
}

#[test]
fn a_package_whose_analysis_failed_is_analysed_again_after_an_upgrade() {
    let dir = TempDir::new().unwrap();
    let (db, root) = (dir.path().join("library.db"), dir.path().join("pictures"));
    package(&root, "clip", Rating::General, false);
    let mut library = Library::open(&db).unwrap();
    let source = library.add_folder(&root, true).unwrap();
    library.scan(&source, NOW).unwrap();
    let uid = library.search("", NOW, 0, 1).unwrap().remove(0).uid;
    let failed = reiwand_library::Meta {
        error: Some("Read-only file system (os error 30) at path \"/tmp/.tmpAb12Cd.mp4\"".into()),
        ..Default::default()
    };
    library.set_meta(&uid, &failed).unwrap();
    assert_eq!(library.reread().unwrap(), 0);
    assert!(library.unanalyzed(10).unwrap().is_empty(), "the same version does not try the analysis again");
    Connection::open(&db).unwrap().execute("UPDATE items SET pkg_read = '1.4.0'", []).unwrap();
    assert_eq!(library.reread().unwrap(), 1);
    let again: Vec<String> = library.unanalyzed(10).unwrap().into_iter().map(|i| i.uid).collect();
    assert_eq!((again, library.item(&uid).unwrap().meta.error), (vec![uid], None));
}
