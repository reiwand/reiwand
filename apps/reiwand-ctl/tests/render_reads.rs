use std::path::Path;
use std::process::Command;

const SOURCE: &str = r#"import { scene, console } from "reiwand";
const button = scene.layer("button");
let n = 0;
export function update() {
    n += 1;
    console.log("update", n, JSON.stringify([button.scale, button.opacity, button.position]));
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

#[test]
fn a_layer_asked_for_at_load_has_its_values_on_the_first_update_of_a_render() {
    if let Err(e) = reiwand_render::Renderer::shared() {
        if std::env::var_os("REIWAND_REQUIRE_GPU").is_some() {
            panic!("GPU required but unavailable: {e}");
        }
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("scene");
    let run = |args: &[&str]| {
        let done = ctl(home.path()).arg("scene").arg(args[0]).arg(&folder).args(&args[1..]).output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8_lossy(&done.stderr).into_owned()
    };
    run(&["new"]);
    run(&["act", "add_layer", r#"{"kind":"solid","id":"button"}"#]);
    let script = home.path().join("probe.js");
    std::fs::write(&script, SOURCE).unwrap();
    run(&["act", "import_script", &serde_json::json!({ "file": script }).to_string()]);
    let out = home.path().join("out.png");
    let told = run(&[
        "render",
        "-o",
        out.to_str().unwrap(),
        "--simulate",
        "--fps",
        "60",
        "--frames",
        "3",
        "--size",
        "64",
    ]);
    let first = told.lines().find(|l| l.contains("update")).unwrap_or_default();
    assert!(first.ends_with("update 1 [[1,1],1,[0,0]]"), "{told}");
    assert!(!told.contains("null"), "{told}");
}
