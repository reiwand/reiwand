use std::path::Path;
use std::process::Command;

const SOURCE: &str = r#"import { console } from "reiwand";
const loaded = Date.now();
export function clock() {
    const d = new Date();
    const told = [d.getHours(), d.getMinutes(), d.getSeconds()].join(":");
    console.log(told, d.getTime(), loaded, d.getTimezoneOffset(), performance.now(), d.toString(), Date());
    return told;
}
"#;

fn ctl(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_reiwand-ctl"));
    command
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("REIWAND_PRIVATE_BUS_ONLY", "1")
        .env("LANG", "C.UTF-8");
    command
}

fn rendered(home: &Path, folder: &Path, name: &str, zone: &str) -> (Vec<u8>, String) {
    let out = home.join(name);
    let mut render = ctl(home);
    render.env("TZ", zone).args(["scene", "render"]).arg(folder).arg("-o").arg(&out);
    render.args(["--time-of-day", "2026-01-01 13:30:15", "--frames", "3", "--fps", "1", "--size", "64"]);
    let done = render.output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    (std::fs::read(&out).unwrap(), String::from_utf8_lossy(&done.stderr).into_owned())
}

#[test]
fn two_renders_at_the_same_given_wall_clock_are_the_same_picture_and_console() {
    if let Err(e) = reiwand_render::Renderer::shared() {
        if std::env::var_os("REIWAND_REQUIRE_GPU").is_some() {
            panic!("GPU required but unavailable: {e}");
        }
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("scene");
    let act = |args: &[&str]| {
        let done = ctl(home.path()).arg("scene").arg(args[0]).arg(&folder).args(&args[1..]).output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    };
    act(&["new"]);
    let script = home.path().join("clock.js");
    std::fs::write(&script, SOURCE).unwrap();
    act(&["act", "import_script", &serde_json::json!({ "file": script }).to_string()]);
    act(&["act", "add_layer", r#"{"kind":"text","id":"clock"}"#]);
    let bound = r#"{"pointer":"/scene/layers/0/text","value":{"script":"scripts/clock.js","fn":"clock"}}"#;
    act(&["act", "set", bound]);
    let first = rendered(home.path(), &folder, "first.gif", "UTC");
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let second = rendered(home.path(), &folder, "second.gif", "Asia/Tokyo");
    assert!(
        first.1.contains("13:30:15 1767274215000 1767274215000 0 0 Thu Jan 01 2026 13:30:15 GMT+0000"),
        "{}",
        first.1
    );
    assert!(first.1.contains("13:30:16 1767274216000 1767274215000 0 1000 "), "{}", first.1);
    assert_eq!(first.1, second.1);
    assert!(first.0 == second.0, "the pictures differ");
}
