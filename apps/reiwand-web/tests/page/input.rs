use super::helper::{Page, available, renderers, start};
use reiwand_web::{Allowed, Isolation, ToWeb};
use serde_json::json;
use std::time::{Duration, Instant};

fn moved(page: &mut Page, at: (f64, f64)) {
    page.link.send(&ToWeb::Pointer { view: 1, at: Some(at) }, &[]).unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    let want = json!([at.0 as i64, at.1 as i64, true]);
    while Instant::now() < end && page.said.get("move").and_then(|m| m.last()) != Some(&want) {
        page.pump(Instant::now() + Duration::from_millis(20));
    }
    assert_eq!(page.said.get("move").and_then(|m| m.last()), Some(&want));
}

#[test]
fn a_real_click_reaches_the_page_once_and_only_when_allowed() {
    if !available() {
        return eprintln!("skipped: no Qt WebEngine 6.8 or newer");
    }
    let dir = tempfile::tempdir().unwrap();
    let mut page =
        Page::open(start(dir.path(), 9), Isolation { network: true, devices: false, limits: false });
    assert_eq!(page.wait("visits", 20), "1");
    moved(&mut page, (40.0, 30.0));
    page.link.send(&ToWeb::Press { view: 1, at: (100.0, 50.0), button: 1 }, &[]).unwrap();
    assert_eq!(page.wait("click", 10), json!([100, 50, true]));
    moved(&mut page, (41.0, 31.0));
    assert_eq!(page.said["click"].len(), 1, "{:?}", page.said["click"]);
    let allowed = Allowed { audio: true, pointer: true, clicks: false };
    page.link.send(&ToWeb::Allowed(allowed), &[]).unwrap();
    page.link.send(&ToWeb::Press { view: 1, at: (10.0, 10.0), button: 1 }, &[]).unwrap();
    moved(&mut page, (20.0, 20.0));
    assert_eq!(page.said["click"].len(), 1, "a click arrived while clicks are off");
    assert_eq!(page.crashed, 0);
    assert!(page.child.try_wait().unwrap().is_none(), "the helper stopped");
}

#[test]
fn the_pointer_reaches_a_page_that_loaded_again_after_its_renderer_crashed() {
    if !available() {
        return eprintln!("skipped: no Qt WebEngine 6.8 or newer");
    }
    let dir = tempfile::tempdir().unwrap();
    let mut page =
        Page::open(start(dir.path(), 9), Isolation { network: true, devices: false, limits: false });
    assert_eq!(page.wait("visits", 20), "1");
    moved(&mut page, (40.0, 30.0));
    let killed = renderers(page.child.id());
    assert!(!killed.is_empty(), "no renderer process");
    killed.iter().for_each(|pid| unsafe {
        libc::kill(*pid as i32, libc::SIGKILL);
    });
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end && page.crashed == 0 {
        page.pump(Instant::now() + Duration::from_millis(20));
    }
    assert_eq!(page.crashed, 1, "the renderer did not stop");
    page.said.remove("visits");
    page.wait("visits", 30);
    page.said.remove("move");
    moved(&mut page, (60.0, 70.0));
    moved(&mut page, (61.0, 71.0));
    assert!(page.child.try_wait().unwrap().is_none(), "the helper stopped");
}

#[test]
fn a_page_hears_its_bands_and_their_absolute_level() {
    if !available() {
        return eprintln!("skipped: no Qt WebEngine 6.8 or newer");
    }
    let dir = tempfile::tempdir().unwrap();
    let mut page =
        Page::open(start(dir.path(), 9), Isolation { network: true, devices: false, limits: false });
    assert_eq!(page.wait("visits", 20), "1");
    let heard = || ToWeb::Audio {
        left: vec![1.0; 64],
        right: vec![1.0; 64],
        absolute: [vec![0.25; 64], vec![0.5; 64]],
    };
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end && !page.said.contains_key("audio") {
        page.link.send(&heard(), &[]).unwrap();
        page.pump(Instant::now() + Duration::from_millis(50));
    }
    let said = page.said.get("audio").and_then(|a| a.last());
    assert_eq!(
        said,
        Some(&json!([64, 1, 64, 0.25, 0.5])),
        "the quiet side reads a quarter, the loud one a half"
    );
}
