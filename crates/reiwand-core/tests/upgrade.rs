use reiwand_core::Config;
use reiwand_core::upgrade::{upgrade, upgraded};

fn earlier() -> String {
    let template = Config::template();
    assert!(template.contains("picture_cache_mb = 5120\n"));
    let old = template.replace("picture_cache_mb = 5120\n", "").replace("format = 2", "format = 1");
    old.replace("[library]\n", "[library]\n# my folders\n")
}

#[test]
fn the_file_of_the_previous_format_is_converted_and_kept_beside() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, earlier()).unwrap();
    assert!(Config::load(&path).is_err());
    let kept = upgrade(&path).unwrap().unwrap();
    assert_eq!(kept, dir.path().join("config.toml.format-1"));
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), earlier());
    assert_eq!(Config::load(&path).unwrap(), Config::default());
    assert!(std::fs::read_to_string(&path).unwrap().contains("# my folders\n"));
    assert_eq!(upgrade(&path).unwrap(), None);
}

#[test]
fn a_file_of_any_other_version_is_left_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    for other in
        ["format = 0\n", "format = 2\n", "format = 9\n", "[library]\nwatch = true\n", "format = 1\n", "= ="]
    {
        std::fs::write(&path, other).unwrap();
        assert_eq!(upgrade(&path).unwrap(), None, "{other}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), other);
    }
    assert_eq!(upgrade(&dir.path().join("none.toml")).unwrap(), None);
    assert_eq!(
        upgraded("format = 1\n[library]\npicture_cache_mb = 300\n").unwrap().matches("picture").count(),
        1
    );
}
