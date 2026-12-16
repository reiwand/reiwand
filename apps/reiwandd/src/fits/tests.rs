use super::*;
use std::fs;

fn chosen(lib: &mut Library, known: Option<String>, uid: &str, shown: &Path) -> Option<String> {
    assert_eq!(kept_fit(lib, known.clone(), shown).unwrap(), None);
    lib.set_fit_many(&[uid], Some("center")).unwrap();
    let fit = kept_fit(lib, known.clone(), shown).unwrap();
    lib.set_fit_many(&[uid], None).unwrap();
    assert_eq!(kept_fit(lib, known, shown).unwrap(), None);
    fit
}

fn scanned(lib: &mut Library, dir: &Path, name: &str, provider: bool) -> (String, std::path::PathBuf) {
    let folder = dir.join(if provider { "provider" } else { "folder" });
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join(name);
    fs::write(&file, b"bytes").unwrap();
    let source = lib.add_folder(&folder, true).unwrap();
    if provider {
        lib.mark_providers(dir).unwrap();
    }
    lib.scan(&source, 1).unwrap();
    let path = fs::canonicalize(&file).unwrap();
    (lib.resolve_item(path.to_str().unwrap()).unwrap(), path)
}

#[test]
fn a_library_picture_shown_by_its_screen_takes_its_own_fit() {
    let dir = tempfile::tempdir().unwrap();
    let picture = dir.path().join("a.png");
    fs::write(&picture, b"png").unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    let uid = lib.import_file(&picture, 1).unwrap();
    assert_eq!(chosen(&mut lib, Some(uid.clone()), &uid, &picture).as_deref(), Some("center"));
}

#[test]
fn a_provider_picture_takes_its_own_fit_though_no_screen_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    let (uid, path) = scanned(&mut lib, dir.path(), "photo.jpg", true);
    assert_eq!(chosen(&mut lib, None, &uid, &path).as_deref(), Some("center"));
}

#[test]
fn a_picture_of_a_rotating_folder_takes_its_own_fit() {
    let dir = tempfile::tempdir().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    let (uid, path) = scanned(&mut lib, dir.path(), "b.jpg", false);
    assert_eq!(chosen(&mut lib, None, &uid, &path).as_deref(), Some("center"));
}

#[test]
fn a_video_takes_its_own_fit() {
    let dir = tempfile::tempdir().unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    let (uid, path) = scanned(&mut lib, dir.path(), "clip.webm", false);
    assert_eq!(chosen(&mut lib, None, &uid, &path).as_deref(), Some("center"));
}

#[test]
fn a_scene_takes_its_own_fit_before_the_screen_and_its_canvas() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("dawn.wpak");
    fs::write(&file, b"scene").unwrap();
    let mut lib = Library::open_in_memory().unwrap();
    let uid = lib.import_file(&file, 1).unwrap();
    let own = chosen(&mut lib, None, &uid, &file).and_then(|fit| fit.parse::<Fit>().ok());
    assert_eq!(own, Some(Fit::Center));
    let display = Display::default();
    assert_eq!(scene_order(own, Some(Fit::Tile), &display, Fit::Fill), Fit::Center);
    assert_eq!(scene_order(None, Some(Fit::Tile), &display, Fit::Fill), Fit::Tile);
    assert_eq!(scene_order(None, None, &display, Fit::Fill), Fit::Fill);
}

#[test]
fn a_file_outside_the_library_has_no_fit_of_its_own() {
    let lib = Library::open_in_memory().unwrap();
    assert_eq!(kept_fit(&lib, None, Path::new("/nowhere/page.html")).unwrap(), None);
}
