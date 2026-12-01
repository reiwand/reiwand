use super::{Fonts, database, holder};
use ab_glyph::Font;

const LATIN: &[u8] = include_bytes!("../../../scenes/cover/assets/Fraunces-SemiBold.ttf");
const TEXT: &str = "日本語のアーティスト";

#[test]
fn a_character_no_listed_font_has_comes_from_a_system_font_that_has_it() {
    if TEXT.chars().any(|c| holder(c).is_none()) {
        eprintln!("no system font draws {TEXT}; {} faces loaded", database().len());
        return;
    }
    let mut fonts = Fonts::from_faces([("cover", 0, LATIN)]);
    let chain = fonts.chain(Some("cover"), &[], TEXT);
    for c in TEXT.chars() {
        assert!(chain.iter().any(|f| f.glyph_id(c).0 != 0), "{c} is drawn as a box");
    }
    assert!(chain.len() <= 4, "one system font per missing character: {}", chain.len());
    let (asked, loaded) = (fonts.holders.len(), fonts.faces.len());
    assert_eq!(fonts.chain(Some("cover"), &[], TEXT).len(), chain.len());
    assert_eq!((fonts.holders.len(), fonts.faces.len()), (asked, loaded), "the choice is searched again");
}

#[test]
fn text_the_listed_fonts_cover_adds_no_system_font() {
    let mut fonts = Fonts::from_faces([("cover", 0, LATIN)]);
    let plain = fonts.chain(Some("cover"), &[], "").len();
    assert_eq!(fonts.chain(Some("cover"), &[], "Cover art").len(), plain);
    assert!(fonts.holders.is_empty());
}

#[test]
fn a_megabyte_of_text_looks_each_character_up_once() {
    let mut fonts = Fonts::from_faces([("cover", 0, LATIN)]);
    let text = "Cover art ".repeat(100_000);
    let started = std::time::Instant::now();
    let chain = fonts.chain(Some("cover"), &[], &text);
    let took = started.elapsed();
    assert_eq!(chain.len(), fonts.chain(Some("cover"), &[], "Cover art").len());
    assert!(took.as_millis() < 300, "choosing the fonts of a megabyte took {took:?}");
}
