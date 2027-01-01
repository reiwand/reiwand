use super::*;
use reiwand_library::Error;

#[test]
fn sorting_and_paging() {
    let Fixture { library, .. } = fixture();
    assert_eq!(ordered(&library, "sort:title", 0, 10), ["café", "forest", "night", "ocean waves", "square"]);
    assert_eq!(ordered(&library, "sort:title-", 0, 2), ["square", "ocean waves"]);
    assert_eq!(ordered(&library, "sort:title", 1, 2), ["forest", "night"]);
    assert_eq!(ordered(&library, "sort:rating-", 0, 3), ["night", "café", "ocean waves"]);
    assert_eq!(ordered(&library, "sort:added-", 0, 1), ["forest"]);
    assert_eq!(ordered(&library, "sort:used-", 0, 1), ["forest"]);
    assert_eq!(ordered(&library, "", 0, 1), ["forest"]);
    let mut shuffled = ordered(&library, "sort:random", 0, 10);
    shuffled.sort();
    assert_eq!(shuffled, titles(&library, ""));
    assert_eq!(library.count("sort:title kind:video", NOW).unwrap(), 2);
}

#[test]
fn normalized_queries_name_manual_playlists_by_uid_and_fix_random_seeds() {
    let Fixture { mut library, .. } = fixture();
    let picks = library.playlist("Picks").unwrap().uid;
    let normalized =
        library.normalize_query("-in:\"picks\"  \"ocean waves\" Kind:VIDEO sort:Random-", 7).unwrap();
    assert_eq!(normalized, format!("-in:{picks} \"ocean waves\" kind:VIDEO sort:Random:7-"));
    assert_eq!(library.normalize_query(&normalized, 9).unwrap(), normalized);
    assert_eq!(
        library.normalize_query("in:Picks sort:random", 3).unwrap(),
        format!("in:{picks} sort:random:3")
    );
    assert_eq!(titles(&library, &format!("in:{picks}")), ["forest", "ocean waves"]);
    library.create_playlist("Sea", Some("tag:sea"), &Default::default()).unwrap();
    assert!(titles(&library, "in:Sea").is_empty());
    let error = |query: &str| library.normalize_query(query, 1).unwrap_err().to_string();
    assert_eq!(error("in:sea"), "invalid query: in: needs a manual playlist");
    assert_eq!(error("in:nothing"), "invalid query: no playlist named \"nothing\"");
    assert!(matches!(library.normalize_query("size:big", 1), Err(Error::Query(_))));
}

fn filled(names: impl Iterator<Item = String>) -> (Library, TempDir) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("library.db");
    let library = Library::open(&path).unwrap();
    let mut raw = Connection::open(&path).unwrap();
    let tx = raw.transaction().unwrap();
    for (n, name) in names.enumerate() {
        let sql = "INSERT INTO items(uid, kind, path, title, size, mtime, qhash, added_at) \
            VALUES (?1, 'image', ?2, ?3, 1, 1, x'00', 1)";
        tx.execute(sql, (format!("U{n:05}"), format!("/p/{n}.png"), name)).unwrap();
    }
    tx.commit().unwrap();
    (library, dir)
}

#[test]
fn seeded_random_order_shuffles_with_any_seed_and_pages_without_repeats_or_gaps() {
    let (library, _dir) = filled((0..300).map(|n| format!("{n:03}")));
    let added: Vec<String> = (0..300).map(|n| format!("{n:03}")).collect();
    let mut seen = Vec::new();
    for seed in [0, 1, 2, 12345, 2147483647, u32::MAX] {
        let query = format!("sort:random:{seed}");
        let whole = ordered(&library, &query, 0, 300);
        assert_eq!(whole, ordered(&library, &query, 0, 300), "{seed} gives one order");
        let paged: Vec<String> = (0..10).flat_map(|page| ordered(&library, &query, page * 30, 30)).collect();
        assert_eq!(paged, whole, "{seed} pages");
        let mut all = whole.clone();
        all.sort();
        assert_eq!(all, added, "{seed} keeps every item once");
        let at: Vec<i32> = whole.iter().map(|title| title.parse().unwrap()).collect();
        let steps: Vec<i32> = at.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let near = steps.iter().filter(|step| step.abs() == 1).count();
        let same = steps.windows(2).filter(|pair| pair[0] == pair[1]).count();
        assert!(near < 15 && same < 15, "{seed} is no shuffle: {near} neighbours, {same} equal steps");
        let back = ordered(&library, &format!("{query}-"), 0, 300);
        assert!(back.iter().eq(whole.iter().rev()), "{seed} turns around");
        assert!(!seen.contains(&whole), "{seed} repeats the order of another seed");
        seen.push(whole);
    }
    for query in ["sort:random:", "sort:random:x", "sort:random:4294967296", "sort:random:-1"] {
        assert!(matches!(library.search(query, NOW, 0, 10), Err(Error::Query(_))), "{query}");
    }
}

#[test]
fn titles_sort_with_their_accents_folded_and_the_enye_after_the_n() {
    let names =
        ["Zenith", "Árbol", "aurora", "ñu", "Nz", "ola", "Éter", "nA", "E\u{301}bano", "ÑANDÚ", "が", "か"];
    let (library, _dir) = filled(names.iter().map(|name| name.to_string()));
    let wanted =
        ["Árbol", "aurora", "E\u{301}bano", "Éter", "nA", "Nz", "ÑANDÚ", "ñu", "ola", "Zenith", "か", "が"];
    assert_eq!(ordered(&library, "sort:title", 0, 20), wanted);
    assert!(ordered(&library, "sort:title-", 0, 20).iter().eq(wanted.iter().rev()));
}

#[test]
fn source_photos_named_by_their_file_go_after_the_named_ones_by_source() {
    let Fixture { mut library, source, _dir: dir } = fixture();
    let root = dir.path().join("providers");
    for name in ["b/0aaa.jpg", "a/zzz.jpg", "a/0bbb.jpg", "b/yyy.jpg"] {
        write(&root.join(name));
    }
    for folder in ["a", "b"] {
        let uid = library.add_folder(root.join(folder), true).unwrap();
        library.scan(&uid, NOW).unwrap();
    }
    assert_eq!(library.mark_providers(&root).unwrap(), 2);
    let yyy = library.search("yyy", NOW, 0, 1).unwrap().remove(0).uid;
    library.set_title(&yyy, "Lake").unwrap();
    let named = ["café", "forest", "Lake", "night", "ocean waves", "square"];
    assert_eq!(ordered(&library, "sort:title", 0, 6), named);
    assert!(ordered(&library, "sort:title-", 0, 6).iter().eq(named.iter().rev()));
    for query in ["sort:title", "sort:title-"] {
        let mut photos = ordered(&library, query, 6, 10);
        assert_eq!(photos.pop().as_deref(), Some("0aaa"), "{query}");
        photos.sort();
        assert_eq!(photos, ["0bbb", "zzz"], "{query}");
    }
    assert_eq!(library.count(&format!("source:{source} sort:title"), NOW).unwrap(), 4);
}

#[test]
fn items_resolve_from_uids_unique_suffixes_and_paths() {
    let Fixture { library, _dir: dir, .. } = fixture();
    let raw = Connection::open(dir.path().join("library.db")).unwrap();
    raw.execute_batch(
        "UPDATE items SET uid = '01AAAAAAAAAAAAAAAAAAXYZ123' WHERE title = 'café'; \
        UPDATE items SET uid = '01BBBBBBBBBBBBBBBBBBXYZ123' WHERE title = 'night'",
    )
    .unwrap();
    let night = "01BBBBBBBBBBBBBBBBBBXYZ123";
    for reference in [night, "01bbbbbbbbbbbbbbbbbbxyz123", "bxyz123", "BBXYZ123"] {
        assert_eq!(library.resolve_item(reference).unwrap(), night, "{reference}");
    }
    let error = library.resolve_item("xyz123").unwrap_err();
    assert_eq!(error.to_string(), "invalid item: \"xyz123\" matches 2 items; use more characters");
    assert!(matches!(library.resolve_item("xyz12"), Err(Error::Invalid("item", _))));
    assert!(matches!(library.resolve_item("ZZZZZZ"), Err(Error::NotFound("item", _))));
    let pictures = dir.path().join("pictures");
    assert_eq!(library.resolve_item(pictures.join("./night.webm").to_str().unwrap()).unwrap(), night);
    let square =
        library.resolve_item(fs::canonicalize(&pictures).unwrap().join("square.webp").to_str().unwrap());
    assert_eq!(library.item(&square.unwrap()).unwrap().title, "square");
    assert!(matches!(
        library.resolve_item(pictures.join("none.png").to_str().unwrap()),
        Err(Error::NotFound(..))
    ));
}

#[test]
fn first_leads_with_the_given_items_and_provider_splits_photo_sources() {
    let Fixture { mut library, source, _dir } = fixture();
    let uid = |title: &str| {
        library.search("", NOW, 0, 10).unwrap().into_iter().find(|i| i.title == title).unwrap().uid
    };
    let (night, ocean) = (uid("night"), uid("ocean waves"));
    assert_eq!(
        ordered(&library, &format!("first:{night},{ocean}"), 0, 3),
        ["night", "ocean waves", "forest"]
    );
    assert_eq!(ordered(&library, &format!("kind:video first:{ocean},{night}"), 0, 2), ["night", "forest"]);
    assert_eq!(library.count(&format!("first:{night}"), NOW).unwrap(), library.count("", NOW).unwrap());
    assert!(matches!(library.search("-first:x", NOW, 0, 1), Err(Error::Query(_))));
    assert!(matches!(library.search("first:,", NOW, 0, 1), Err(Error::Query(_))));
    assert!(titles(&library, "provider:yes").is_empty());
    assert_eq!(library.mark_providers(_dir.path()).unwrap(), 1);
    assert_eq!(library.mark_providers(_dir.path()).unwrap(), 0);
    assert_eq!(titles(&library, "provider:yes"), titles(&library, &format!("source:{source}")));
    assert_eq!(titles(&library, "provider:no"), ["forest"]);
}
