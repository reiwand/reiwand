use super::*;

#[test]
fn keys_follow_path_mtime_and_size() {
    let key = key(Path::new("/pictures/a.png"), 1_700_000_000, 42);
    let expected = blake3::hash(b"/pictures/a.png\x001700000000\x0042").to_hex().to_string();
    assert_eq!(key, expected);
    assert_eq!(key.len(), 64);
    assert_ne!(super::key(Path::new("/pictures/a.png"), 1_700_000_001, 42), key);
}

#[test]
fn thumbnails_of_removed_or_changed_items_go_and_failed_decodes_wait() {
    let dir = tempfile::tempdir().unwrap();
    let picture = dir.path().join("a.png");
    fs::write(&picture, b"png").unwrap();
    let mut lib = reiwand_library::Library::open_in_memory().unwrap();
    let uid = lib.import_file(&picture, 1).unwrap();
    let item = lib.item(&uid).unwrap();
    let thumbs = Thumbs::new(dir.path());
    let written = || {
        let path = thumbs.path(&item, 256);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"jpg").unwrap();
        path
    };
    let (path, retry) = (written(), Response { retry: true, ..Response::default() });
    assert!(!thumbs.later(&item) && !thumbs.settle(&item, Some(&item), &retry));
    assert!(path.exists() && thumbs.later(&item));
    assert!(thumbs.settle(&item, None, &Response::default()) && !path.exists());
    let (path, changed) = (written(), Item { mtime: item.mtime + 1, ..item.clone() });
    assert!(thumbs.settle(&item, Some(&changed), &Response::default()) && !path.exists());
}

#[test]
fn pruning_deletes_the_oldest_files_first() {
    let dir = tempfile::tempdir().unwrap();
    let thumbs = Thumbs::new(dir.path());
    let small = thumbs.root.join("256");
    fs::create_dir_all(&small).unwrap();
    for (n, age) in [(1, 30), (2, 20), (3, 10)] {
        let path = small.join(format!("{n}.jpg"));
        fs::write(&path, [0; 400]).unwrap();
        let at = SystemTime::now() - Duration::from_secs(age);
        File::options().write(true).open(&path).unwrap().set_modified(at).unwrap();
    }
    thumbs.added(1, 0);
    assert!(!small.join("3.jpg").exists());
    thumbs.prune(1000);
    assert_eq!(thumbs.used.load(Ordering::Relaxed), 0);
    fs::write(small.join("4.jpg"), [0; 400]).unwrap();
    fs::write(small.join("5.jpg"), [0; 400]).unwrap();
    thumbs.prune(1000);
    assert_eq!(thumbs.used.load(Ordering::Relaxed), 800);
    fs::write(small.join("6.jpg"), [0; 400]).unwrap();
    thumbs.prune(1000);
    assert!(thumbs.used.load(Ordering::Relaxed) <= 900);
}

#[test]
fn a_cover_smaller_than_asked_is_kept_apart_and_drawn_again_once_drawing_is_allowed() {
    let dir = tempfile::tempdir().unwrap();
    let scene = dir.path().join("a.wpak");
    fs::write(&scene, b"wpak").unwrap();
    let mut lib = reiwand_library::Library::open_in_memory().unwrap();
    let uid = lib.import_file(&scene, 1).unwrap();
    let item = lib.item(&uid).unwrap();
    let thumbs = Thumbs::new(dir.path());
    let written = |size: u32| {
        let path = thumbs.path(&item, size);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"jpg").unwrap();
        path
    };
    let (large, small) = (written(2048), written(256));
    let short = Response { written: vec![2048, 256], short: Some(512), ..Response::default() };
    assert!(!thumbs.settle(&item, Some(&item), &short));
    assert_eq!(thumbs.cached(&item, 256), Some(small.clone()), "a cover as large as asked is kept");
    let kept = thumbs.cached(&item, 2048).unwrap();
    assert!(kept != large && !large.exists(), "a cover smaller than asked kept its name");
    assert!(thumbs.ready(&item, 2048, false) && !thumbs.ready(&item, 2048, true));
    let large = written(2048);
    let drawn = Response { written: vec![2048], ..Response::default() };
    assert!(!thumbs.settle(&item, Some(&item), &drawn));
    assert_eq!(thumbs.cached(&item, 2048), Some(large), "the drawn cover is not the short one");
    assert!(!kept.exists() && thumbs.ready(&item, 2048, true));
    thumbs.remove(&item);
    assert!(thumbs.cached(&item, 2048).is_none() && thumbs.cached(&item, 256).is_none());
}
