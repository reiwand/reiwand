use super::*;

fn again() -> Option<impl FnMut(&str) -> Result<Vec<u8>, String>> {
    Some(|path: &str| file(path).ok_or_else(|| path.to_owned()))
}

#[test]
fn a_waiting_picture_brings_its_own_levels_when_it_is_shown() {
    let Some(r) = renderer() else { return };
    let scene = scene_with(true);
    let assets = carried(&scene, 2 * 4096 + 2048);
    let c = &assets.images["c"];
    assert_eq!((c.late(), c.resident(), c.own(), c.bytes()), (true, false, 1, 4096 + 1024));
    let mut view = r.scene_view(&scene, &assets, &props([false, false, true])).unwrap();
    let runtime = Runtime::new(Arc::new(scene), props([false, false, true]));
    assert_eq!(drawn(r, &mut view, &runtime), [NONE, NONE, GREEN], "half size reads its own level");
}

#[test]
fn an_installed_picture_draws_its_own_levels_and_can_be_read_again() {
    let Some(r) = renderer() else { return };
    let scene = scene_with(true);
    let mut assets = carried(&scene, u64::MAX);
    assert_eq!(assets.images["c"].own(), 1, "the loader of installed packages reads the own levels");
    assets.reloadable(&scene, again);
    let shown = props([false, false, true]);
    let runtime = Runtime::new(Arc::new(scene.clone()), shown.clone());
    let mut view = r.scene_view(&scene, &assets, &shown).unwrap();
    assert_eq!(drawn(r, &mut view, &runtime), [NONE, NONE, GREEN], "half size reads its own level");
    assert!(!assets.images["c"].resident(), "the decoded copy leaves once it is on the card");
    drop(view);
    let mut view = r.scene_view(&scene, &assets, &shown).unwrap();
    assert_eq!(drawn(r, &mut view, &runtime), [NONE, NONE, GREEN], "read again from the package");
}

#[test]
fn a_package_that_can_be_read_again_keeps_no_decoded_copy_of_what_it_does_not_show() {
    let Some(r) = renderer() else { return };
    let scene = scene();
    let mut assets = carried(&scene, 2 * 4096);
    assets.reloadable(&scene, again);
    let mut view = r.scene_view(&scene, &assets, &props([true, false, false])).unwrap();
    let mut runtime = Runtime::new(Arc::new(scene), props([true, false, false]));
    let resident = |assets: &SceneAssets| NAMES.map(|id| assets.images[id].resident());
    assert_eq!(resident(&assets), [true, true, false], "what fitted while loading waits for the first frame");
    assert_eq!(drawn(r, &mut view, &runtime), [RED, NONE, NONE]);
    assert_eq!(resident(&assets), [false; 3], "after it only the graphics card holds the shown one");
    runtime.set_props(props([false, true, true]));
    assert_eq!(drawn(r, &mut view, &runtime), [NONE, GREEN, BLUE]);
    assert_eq!(resident(&assets), [false; 3]);
}
