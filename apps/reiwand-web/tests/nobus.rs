use reiwand_web::{Isolation, scope, spawn};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// A fake systemd-run that drops its own options and runs the command after `--`.
const FAKE: &str = "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\nshift\nexec \"$@\"\n";

fn seen(limits: bool, out: &Path) -> String {
    let isolation = Isolation { limits, ..Isolation::default() };
    let script = format!("env > '{}'", out.display());
    let (_link, mut child) = spawn(Path::new("/bin/sh"), isolation, |c| {
        c.args(["-c", &script]);
    })
    .unwrap();
    assert!(child.wait().unwrap().success());
    std::fs::read_to_string(out).unwrap()
}

fn check(env: &str, how: &str) {
    let lines: Vec<&str> = env.lines().collect();
    assert!(
        lines.contains(&"DBUS_SESSION_BUS_ADDRESS=unix:path=/dev/null"),
        "{how}: the helper may reach the session bus"
    );
    for name in ["DBUS_SYSTEM_BUS_ADDRESS=", "AT_SPI_BUS_ADDRESS="] {
        assert!(!lines.iter().any(|l| l.starts_with(name)), "{how}: the helper keeps {name}");
    }
}

#[test]
fn the_web_helper_starts_without_a_message_bus_with_or_without_a_scope() {
    let dir = tempfile::tempdir().unwrap();
    let (bin, runtime) = (dir.path().join("bin"), dir.path().join("run"));
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(runtime.join("systemd")).unwrap();
    std::fs::write(runtime.join("systemd/private"), "").unwrap();
    let fake = bin.join("systemd-run");
    std::fs::write(&fake, FAKE).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    unsafe {
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus");
        std::env::set_var("DBUS_SYSTEM_BUS_ADDRESS", "unix:path=/run/dbus/system_bus_socket");
        std::env::set_var("AT_SPI_BUS_ADDRESS", "unix:path=/run/user/1000/at-spi/bus");
        std::env::set_var("PATH", format!("{}:/usr/bin:/bin", bin.display()));
        std::env::set_var("XDG_RUNTIME_DIR", &runtime);
    }
    check(&seen(false, &dir.path().join("plain")), "without a scope");
    assert_eq!(scope(), Some(fake));
    check(&seen(true, &dir.path().join("scoped")), "in a scope");
}
