use super::tables::{issues, table, tabled};
use super::*;

#[test]
fn a_system_with_a_table_turns_its_sprites_in_depth() {
    let init = json!({ "life": [10, 10], "speed": [0, 0], "size": [2, 2],
        "tilt": { "angle": [[0, 0], [10, 10]], "angle_exponent": 2.5, "spin": [[0, 0], [0, 0]] } });
    assert!(issues(json!({ "a": tabled(table(2), json!({ "init": init })) })).is_empty());
}

#[test]
fn the_lean_of_the_turns_stays_within_its_range() {
    let init = json!({ "life": [10, 10], "speed": [0, 0], "size": [2, 2],
        "tilt": { "angle": [[0, 0], [10, 10]], "angle_exponent": 0.0, "spin": [[0, 0], [0, 0]] } });
    let wrong = issues(json!({ "a": tabled(table(2), json!({ "init": init })) }));
    assert!(
        wrong
            .iter()
            .any(|i| matches!(i, Issue::Range { path, .. } if path.ends_with("/tilt/angle_exponent")))
    );
}
