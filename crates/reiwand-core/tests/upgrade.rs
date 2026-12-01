use reiwand_core::upgrade::{self, Upgraded};
use reiwand_core::{Config, QualityChoice};

const FORMAT_3: &str = include_str!("format3.toml");

#[test]
fn a_format_3_file_of_the_last_major_loads_after_the_upgrade_with_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, FORMAT_3).unwrap();
    assert!(Config::load(&path).is_err(), "the reader still reads only its own format");
    let backup = upgrade::backup_of(&path);
    assert_eq!(upgrade::config(&path).unwrap(), Upgraded::Done { backup: backup.clone() });
    let config = Config::load(&path).unwrap();
    assert_eq!(config.playback.quality, QualityChoice::Auto, "min-q2 became auto");
    assert_eq!(config.outputs["DP-1"].quality, Some(QualityChoice::Auto), "min-q1 of a screen became auto");
    assert!((config.playback.volume - 0.3).abs() < 1e-6, "other values stay");
    assert!(config.playback.muted);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("format = 4\n") && text.contains("# the left screen"), "{text}");
    assert!(!text.contains("auto_pace") && !text.contains("min-q"), "{text}");
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), FORMAT_3, "the old file is kept beside it");
    assert_eq!(upgrade::config(&path).unwrap(), Upgraded::Nothing, "a second run changes nothing");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), FORMAT_3);
}

#[test]
fn only_the_previous_major_is_upgraded_and_a_failure_leaves_the_file_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    assert_eq!(upgrade::config(&path).unwrap(), Upgraded::Nothing, "no file, nothing to do");
    for other in ["format = 2\n", "format = 4\n", "profile = \"\"\n"] {
        std::fs::write(&path, other).unwrap();
        assert_eq!(upgrade::config(&path).unwrap(), Upgraded::Nothing, "{other}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), other);
    }
    let broken = FORMAT_3.replace("volume = 0.3", "volume = \"loud\"");
    std::fs::write(&path, &broken).unwrap();
    let error = upgrade::config(&path).unwrap_err().to_string();
    assert!(error.contains("could not be upgraded from format 3 to format 4"), "{error}");
    assert!(error.contains("it was left as it was"), "{error}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
    assert!(!upgrade::backup_of(&path).exists());
}
