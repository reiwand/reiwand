use crate::tr::tr;
use std::path::{Path, PathBuf};

pub fn boxed() -> bool {
    std::env::var_os("FLATPAK_ID").is_some_and(|id| !id.is_empty()) || Path::new("/.flatpak-info").exists()
}

pub fn shared() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(".local/share/reiwand/edits")
}

pub fn kept(folder: &Path) -> anyhow::Result<()> {
    if !boxed() {
        return Ok(());
    }
    let mounts = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    anyhow::ensure!(
        lasting(&mounts, &resolved(folder)),
        crate::tr::faults::Said(tr("Inside the Flatpak this folder is lost when the app closes and the service cannot see it. Choose a folder in %1 or one you shared with the Flatpak.")
            .replace("%1", &shared().to_string_lossy()))
    );
    Ok(())
}

fn resolved(folder: &Path) -> PathBuf {
    let full = std::path::absolute(folder).unwrap_or_else(|_| folder.into());
    let found = full.ancestors().find_map(|a| Some((a, std::fs::canonicalize(a).ok()?)));
    found.map_or(full.clone(), |(a, real)| real.join(full.strip_prefix(a).unwrap_or(Path::new(""))))
}

fn unescaped(field: &str) -> String {
    field.replace("\\040", " ").replace("\\011", "\t").replace("\\012", "\n").replace("\\134", "\\")
}

fn lasting(mountinfo: &str, path: &Path) -> bool {
    if path.components().any(|c| c == std::path::Component::ParentDir) {
        return false;
    }
    let mounts = mountinfo.lines().filter_map(|line| {
        let (head, tail) = line.split_once(" - ")?;
        let fields: Vec<&str> = head.split(' ').collect();
        let (point, options) = (PathBuf::from(unescaped(fields.get(4)?)), fields.get(5)?);
        let kind = tail.split(' ').next()?;
        Some((point, kind != "tmpfs" && !options.split(',').any(|o| o == "ro")))
    });
    let covering = mounts.filter(|(point, _)| path.starts_with(point));
    covering
        .fold(None, |best: Option<(PathBuf, bool)>, (point, ok)| match &best {
            Some((b, _)) if b.components().count() > point.components().count() => best,
            _ => Some((point, ok)),
        })
        .is_some_and(|(_, ok)| ok)
}

#[cfg(test)]
mod tests {
    use super::lasting;
    use std::path::Path;

    const BOX: &str = "\
1 0 0:30 / / rw,nosuid - tmpfs tmpfs rw
2 1 259:2 /u/.var/app/io.github.reiwand.Reiwand /u/.var/app/io.github.reiwand.Reiwand rw - ext4 /dev/x rw
3 1 259:2 /u/.local/share/reiwand/edits /u/.local/share/reiwand/edits rw - ext4 /dev/x rw
4 1 259:2 /u/Pictures /u/Pictures ro,nosuid - ext4 /dev/x rw
5 1 259:2 /u/My\\040Scenes /u/My\\040Scenes rw - ext4 /dev/x rw
6 1 0:31 / /tmp rw - tmpfs tmpfs rw";

    #[test]
    fn the_shared_edits_and_the_app_data_are_kept() {
        assert!(lasting(BOX, Path::new("/u/.local/share/reiwand/edits/dusk-hills-copy")));
        assert!(lasting(BOX, Path::new("/u/.var/app/io.github.reiwand.Reiwand/data/scene")));
        assert!(lasting(BOX, Path::new("/u/My Scenes/dusk")));
    }

    #[test]
    fn the_sandbox_home_temporary_and_read_only_folders_are_not() {
        assert!(!lasting(BOX, Path::new("/u/reiwand/dusk-hills-copy")));
        assert!(!lasting(BOX, Path::new("/u/.local/share/reiwand/other")));
        assert!(!lasting(BOX, Path::new("/tmp/copy")));
        assert!(!lasting(BOX, Path::new("/u/Pictures/copy")));
        assert!(!lasting("", Path::new("/u/x")));
        let back = "/u/.local/share/reiwand/edits/new/../../../../reiwand/x";
        assert!(!lasting(BOX, Path::new(back)), "a folder that climbs out of the kept one is taken as kept");
    }
}
