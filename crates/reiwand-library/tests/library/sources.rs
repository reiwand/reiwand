use super::*;

fn source(kind: SourceKind, value: &str, weight: u32) -> PlaylistSource {
    PlaylistSource::new(kind, value, weight)
}

#[test]
fn a_playlist_of_sources_resolves_to_weighted_shares_in_their_order() {
    let dir = TempDir::new().unwrap();
    let (mut library, _, [a, b, c]) = folder_with_three_items(&dir);
    library.add_tag(&a.uid, "sea").unwrap();
    let list = library.create_playlist("Mornings", None, &Rules::default()).unwrap();
    library.add_to_playlist(&list, &[&b.uid, &c.uid]).unwrap();
    let mixed = [source(SourceKind::Library, "tag:sea", 3), source(SourceKind::Hand, "", 1)];
    library.set_playlist_sources(&list, &mixed).unwrap();
    let info = library.playlist(&list).unwrap();
    assert_eq!((info.sources.as_slice(), info.query), (mixed.as_slice(), None));
    let resolved = resolve(&library, &list, false);
    assert_eq!(resolved.items, [a.path.clone(), b.path.clone(), c.path.clone()]);
    assert_eq!(resolved.shares, [Share { len: 1, weight: 3 }, Share { len: 2, weight: 1 }]);
    assert!(resolved.mixed());
    let titles: Vec<String> =
        library.playlist_items(&list, NOW).unwrap().into_iter().map(|i| i.title).collect();
    assert_eq!(titles, ["a", "b", "c"]);
}

#[test]
fn a_source_with_nothing_playable_keeps_its_place_with_no_turns() {
    let dir = TempDir::new().unwrap();
    let (mut library, _, [a, ..]) = folder_with_three_items(&dir);
    library.add_tag(&a.uid, "sea").unwrap();
    let list = library.create_playlist("Sea", Some("tag:sea"), &Rules::default()).unwrap();
    let sources = [source(SourceKind::Library, "tag:sea", 2), source(SourceKind::Provider, "unsplash", 5)];
    library.set_playlist_sources(&list, &sources).unwrap();
    let resolved = resolve(&library, &list, false);
    assert_eq!(resolved.shares, [Share { len: 1, weight: 2 }, Share { len: 0, weight: 5 }]);
    assert!(!resolved.mixed(), "an empty source still took turns");
    assert_eq!(resolved.turns(), 1);
}

#[test]
fn a_provider_source_takes_the_photos_of_that_provider_and_a_folder_source_follows_its_folder() {
    let dir = TempDir::new().unwrap();
    let mut library = open(&dir);
    let cache = dir.path().join("cache/providers");
    write(&cache.join("unsplash/p1.jpg"), b"p1");
    write(&cache.join("unsplash/p2.jpg"), b"p2");
    let mine = write(&dir.path().join("mine/m.jpg"), b"m");
    let provider = library.add_folder(cache.join("unsplash"), false).unwrap();
    library.mark_providers(&cache).unwrap();
    library.scan(&provider, NOW).unwrap();
    let folder = library.add_folder(dir.path().join("mine"), false).unwrap();
    library.scan(&folder, NOW).unwrap();
    let list = library.create_playlist("Mix", None, &Rules::default()).unwrap();
    let path = mine.parent().unwrap().to_str().unwrap();
    let sources = [source(SourceKind::Provider, "unsplash", 3), source(SourceKind::Folder, path, 1)];
    library.set_playlist_sources(&list, &sources).unwrap();
    let resolved = resolve(&library, &list, false);
    assert_eq!(resolved.shares, [Share { len: 2, weight: 3 }, Share { len: 1, weight: 1 }]);
    assert_eq!(resolved.items[2], mine);
}

#[test]
fn sources_are_checked_before_anything_is_stored() {
    let dir = TempDir::new().unwrap();
    let (mut library, ..) = folder_with_three_items(&dir);
    let list = library.create_playlist("Checked", Some("kind:image"), &Rules::default()).unwrap();
    let hand = source(SourceKind::Hand, "", 1);
    let wrong: [(&str, Vec<PlaylistSource>); 9] = [
        ("none", vec![]),
        ("nine", vec![source(SourceKind::Library, "kind:image", 1); 9]),
        ("weight 0", vec![source(SourceKind::Library, "kind:image", 0)]),
        ("weight 11", vec![source(SourceKind::Library, "kind:image", 11)]),
        ("two by hand", vec![hand.clone(), hand.clone()]),
        ("provider id", vec![source(SourceKind::Provider, "Not An Id", 1)]),
        ("relative folder", vec![source(SourceKind::Folder, "pictures", 1)]),
        ("empty search", vec![source(SourceKind::Library, " ", 1)]),
        ("hand with a value", vec![source(SourceKind::Hand, "x", 1)]),
    ];
    for (what, sources) in wrong {
        let error = library.set_playlist_sources(&list, &sources).unwrap_err();
        assert!(matches!(error, Error::Invalid("source", _)), "{what}: {error}");
    }
    assert!(library.set_playlist_sources(&list, &[source(SourceKind::Library, "nokey:x", 1)]).is_err());
    let eight = vec![source(SourceKind::Library, "kind:image", 10); 8];
    library.set_playlist_sources(&list, &eight).unwrap();
    assert_eq!(library.playlist_sources(&list).unwrap(), eight);
}

#[test]
fn the_search_of_a_playlist_and_its_sources_stay_one_story() {
    let dir = TempDir::new().unwrap();
    let (mut library, ..) = folder_with_three_items(&dir);
    let list = library.create_playlist("Story", None, &Rules::default()).unwrap();
    assert_eq!(library.playlist_sources(&list).unwrap(), [source(SourceKind::Hand, "", 1)]);
    library.set_playlist_sources(&list, &[source(SourceKind::Library, "kind:video", 4)]).unwrap();
    assert_eq!(library.playlist(&list).unwrap().query.as_deref(), Some("kind:video"));
    let mut info = library.playlist(&list).unwrap();
    info.query = Some("kind:image".into());
    library.update_playlist(&info).unwrap();
    assert_eq!(library.playlist_sources(&list).unwrap(), [source(SourceKind::Library, "kind:image", 1)]);
    info.name = "Renamed".into();
    library.update_playlist(&info).unwrap();
    assert_eq!(library.playlist_sources(&list).unwrap(), [source(SourceKind::Library, "kind:image", 1)]);
    info.query = None;
    library.update_playlist(&info).unwrap();
    assert_eq!(library.playlist_sources(&list).unwrap(), [source(SourceKind::Hand, "", 1)]);
    library.remove_playlist(&list).unwrap();
    assert!(library.playlist_sources(&list).is_err());
}

fn tables(path: &Path) -> Vec<String> {
    let raw = Connection::open(path).unwrap();
    let mut statement =
        raw.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").unwrap();
    statement.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
}

fn version(path: &Path) -> u32 {
    Connection::open(path).unwrap().pragma_query_value(None, "user_version", |r| r.get(0)).unwrap()
}

#[test]
fn a_library_of_1_1_reads_its_playlists_as_sources_and_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("library.db");
    let raw = Connection::open(&path).unwrap();
    raw.execute_batch(include_str!("../fixtures/library-schema-8.sql")).unwrap();
    let rules = serde_json::to_string(&Rules::default()).unwrap();
    raw.execute(
        "INSERT INTO playlists(uid, name, query, rules) VALUES ('01A', 'Hand', NULL, ?1), ('01B', 'Sea', 'tag:sea', ?1)",
        [&rules],
    )
    .unwrap();
    raw.pragma_update(None, "user_version", 9).unwrap();
    drop(raw);
    let before = tables(&path);
    let library = Library::open(&path).unwrap();
    assert_eq!(library.playlist_sources("Hand").unwrap(), [source(SourceKind::Hand, "", 1)]);
    assert_eq!(library.playlist_sources("Sea").unwrap(), [source(SourceKind::Library, "tag:sea", 1)]);
    assert_eq!(library.playlist("Sea").unwrap().query.as_deref(), Some("tag:sea"));
    drop(library);
    assert_eq!((tables(&path), version(&path)), (before, SCHEMA_VERSION));
}

#[test]
fn a_library_with_sources_keeps_what_1_1_reads_and_its_version() {
    let dir = TempDir::new().unwrap();
    let (mut library, _, [a, b, _]) = folder_with_three_items(&dir);
    let path = dir.path().join("data/library.db");
    assert!(!tables(&path).contains(&"playlist_sources".to_string()), "a table appeared before any source");
    let list = library.create_playlist("Mixed", None, &Rules::default()).unwrap();
    library.add_to_playlist(&list, &[&a.uid, &b.uid]).unwrap();
    let sources = [source(SourceKind::Provider, "unsplash", 3), source(SourceKind::Hand, "", 1)];
    library.set_playlist_sources(&list, &sources).unwrap();
    drop(library);
    assert_eq!(version(&path), SCHEMA_VERSION, "the schema version moved");
    let old = Library::open_read_only(&path).unwrap();
    let info = old.playlist(&list).unwrap();
    assert_eq!(info.query, None, "a build of 1.1 would show a search the playlist no longer is");
    let hand: Vec<String> = old.playlist_items(&list, NOW).unwrap().into_iter().map(|i| i.uid).collect();
    assert_eq!(hand, [a.uid.clone(), b.uid.clone()]);
    assert_eq!(info.sources, sources);
}

#[test]
fn a_search_set_by_a_build_of_1_1_wins_over_the_sources_it_did_not_know() {
    let dir = TempDir::new().unwrap();
    let (mut library, ..) = folder_with_three_items(&dir);
    let list = library.create_playlist("Edited", None, &Rules::default()).unwrap();
    let sources = [source(SourceKind::Provider, "unsplash", 3), source(SourceKind::Hand, "", 1)];
    library.set_playlist_sources(&list, &sources).unwrap();
    drop(library);
    let path = dir.path().join("data/library.db");
    Connection::open(&path).unwrap().execute("UPDATE playlists SET query = 'kind:video'", []).unwrap();
    let library = open(&dir);
    assert_eq!(library.playlist_sources(&list).unwrap(), [source(SourceKind::Library, "kind:video", 1)]);
}
