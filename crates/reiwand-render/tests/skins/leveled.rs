use super::kit::renderer;
use super::sheet::{apart, rendered};
use reiwand_scene::Quality;

#[test]
fn a_sheet_with_the_picture_density_follows_the_quality_level() {
    if renderer().is_none() {
        return;
    }
    let shot = |density, q| rendered(Some("sheet"), (0, false), (density, q));
    let full = apart(&shot("picture", Quality::Q3), &shot("screen", Quality::Q3));
    assert_eq!(full, 0, "at the top level both run over the whole picture");
    let lower = apart(&shot("picture", Quality::Q1), &shot("screen", Quality::Q1));
    assert!(lower > 40, "a lower level runs the sheet of picture on fewer texels: {lower}");
}
