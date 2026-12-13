use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn after_a_flatpak_update_the_tray_offers_one_restart_that_refreshes_plasma() {
    let ui = "../../integrations/plasma-tray/contents/ui";
    let script = read(&format!("{ui}/flatpak.js"));
    let manifest = read("../../packaging/flatpak/io.github.reiwand.Reiwand.yml");
    assert!(
        script.contains("const APP = \"io.github.reiwand.Reiwand\";")
            && manifest.contains("io.github.reiwand.Reiwand")
    );
    for step in
        ["systemd-run --user", "reiwand-plasma \" + APP + \" | sh", "kill $p", "restart plasma-plasmashell"]
    {
        assert!(script.contains(step), "the guided restart lacks {step}");
    }
    assert!(script.contains("for c in $p $(pgrep -P $p"), "the guided restart does not look past bwrap");
    assert!(
        !script.contains("flatpak kill \" + APP"),
        "flatpak kill also ends the app and its unsaved edits"
    );
    assert!(
        script.contains("flatpak === true")
            && script.contains("(compare(installedVersion, running) ?? 0) > 0")
    );
    let daemon = read(&format!("{ui}/Daemon.qml"));
    assert!(daemon.contains("Flatpak.newer(installed, current.version, current.flatpak_commit != null)"));
    let main = read(&format!("{ui}/main.qml"));
    assert!(main.contains("source: \"FlatpakProbe.qml\"") && !main.contains("plasma5support"));
    let updated = read(&format!("{ui}/Updated.qml"));
    assert!(
        updated.contains("updated.daemon.probe.restart()") && updated.contains("daemon.stale || flatpak")
    );
}

#[test]
fn restarting_plasma_under_the_flatpak_refreshes_its_copies_first() {
    let ui = "../../integrations/plasma-tray/contents/ui";
    let script = read(&format!("{ui}/flatpak.js"));
    assert!(script.contains("function refresh() {\n    return detached();\n}"));
    assert!(script.contains("return detached(stop);"));
    assert!(script.contains("[\"flatpak run --command=reiwand-plasma \" + APP + \" | sh\", ...steps,"));
    let probe = read(&format!("{ui}/FlatpakProbe.qml"));
    assert!(probe.contains("connectSource(Flatpak.refresh());"));
    let daemon = read(&format!("{ui}/Daemon.qml"));
    assert!(
        daemon.contains("if (current.flatpak_commit != null && probe)\n            return probe.refresh();")
    );
    let updated = read(&format!("{ui}/Updated.qml"));
    assert!(updated.contains("updated.copies ? i18n(\"This tray is still %1"));
}

#[test]
fn the_tray_restarts_the_service_through_the_service_and_never_through_a_unit_alone() {
    let ui = "../../integrations/plasma-tray/contents/ui";
    let daemon = read(&format!("{ui}/Daemon.qml"));
    assert!(
        daemon.contains("restarter.begin();") && !daemon.contains("\"arguments\": [\"reiwandd.service\"")
    );
    let restart = read(&format!("{ui}/Restart.qml"));
    for step in [
        "\"NameHasOwner\", [\"io.github.reiwand.Daemon\"]",
        "daemon.call(\"Restart\", [], \"Daemon1\"",
        "\"member\": \"StartServiceByName\"",
        "onTriggered: settle(i18n(",
    ] {
        assert!(restart.contains(step), "the tray restart lacks {step}");
    }
    assert!(!restart.contains("error.message"), "the tray restart shows the service's raw text");
}

#[test]
fn every_permission_of_the_flatpak_has_its_reason_on_the_flatpak_page() {
    let manifest = read("../../packaging/flatpak/io.github.reiwand.Reiwand.yml");
    let page = read("../../docs/user/flatpak.md");
    let args = manifest.lines().skip_while(|line| *line != "finish-args:").skip(1);
    let args: Vec<&str> = args.map_while(|line| line.strip_prefix("  - ")).collect();
    assert!(args.len() > 10, "the finish-args of the manifest were not found");
    for arg in args {
        let row = page.lines().find(|line| line.starts_with(&format!("| `{arg}` | ")));
        let reason = row.map(|row| row.trim_end_matches('|').rsplit('|').next().unwrap_or("").trim());
        assert!(reason.is_some_and(|r| r.len() > 10), "docs/user/flatpak.md gives no reason for {arg}");
    }
}
