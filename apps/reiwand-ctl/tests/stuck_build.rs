use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const HUNG: Duration = Duration::from_secs(90);

fn has_gpu() -> bool {
    reiwand_render::Renderer::shared().is_ok() || std::env::var_os("REIWAND_REQUIRE_GPU").is_some()
}

#[test]
fn a_render_whose_package_shader_build_holds_the_driver_ends_with_a_message() {
    if !has_gpu() {
        return eprintln!("no graphics card: skipped");
    }
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    let scene = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/authoring/examples/own-effect");
    let mut child = Command::new(env!("CARGO_BIN_EXE_reiwand-ctl"))
        .args(["scene", "render"])
        .arg(&scene)
        .arg("--out")
        .arg(home.join("frame.png"))
        .args(["--time", "0", "--frames", "2", "--fps", "10", "--pointer", "0.5,0.5", "--screen", "320x180"])
        .env("REIWAND_TEST_STALL_BUILDS", "1000")
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("REIWAND_PRIVATE_BUS_ONLY", "1")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > HUNG {
            child.kill().unwrap();
            panic!("the render still hung after {} s", HUNG.as_secs());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(
        said.contains("Error: the render stopped: a package shader was still building after 2 s"),
        "{said}"
    );
    let book = std::fs::read_to_string(home.join("cache/reiwand/stopped-effects")).unwrap_or_default();
    let struck: Vec<&str> = book.lines().filter(|l| !l.contains(" trying ")).collect();
    assert!(!struck.is_empty() && struck.iter().all(|l| l.split(' ').nth(1) == Some("1")), "{book}");
}
