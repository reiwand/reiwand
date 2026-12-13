use super::{marks, sizes};
use crate::hint::Hinter;
use crate::text::plan;
use ab_glyph::{Font, FontArc};
use reiwand_scene::{Align, Layout, Valign};

const FONT: &[u8] = include_bytes!("../../../apps/reiwand-app/look/fonts/RedHatDisplay.ttf");
const TEXT: &str = "Minimal 12\nAVA, today";

#[test]
fn hinted_text_is_the_box_of_its_letters_and_lines_with_its_padding_around_and_its_baseline_by_the_centre() {
    let fonts = [FontArc::try_from_slice(FONT).unwrap()];
    for px in [12.0, 17.5, 29.1] {
        let plan = plan(&fonts, TEXT, px, 1.0, &Layout { hinted: true, ..Layout::default() }).unwrap();
        let [step, rise, _] = sizes(&plan, &Layout::default());
        let found = marks(&fonts, &plan, Align::Center, &Hinter::new(&fonts, plan.set.scale), step);
        assert!(found.iter().all(|m| m.shape.is_some()), "{px} px: a letter was not hinted");
        let rows = plan.lines.len() as i32 - 1;
        let (mut low, mut high) = ([0, -rise], [0, step - rise + rows * step]);
        for (p, b) in found.iter().filter_map(|m| m.cbox.map(|b| (m.pen, b))) {
            low = [low[0].min(p[0] + b[0]), low[1].min(p[1] + b[1])];
            high = [high[0].max(p[0] + b[2]), high[1].max(p[1] + b[3])];
        }
        let layout = Layout { hinted: true, padding: 32.0, origin: 0.5, ..Layout::default() };
        let (image, shift) = crate::placed(&fonts, TEXT, px, Align::Center, 1.0, &layout).unwrap();
        assert_eq!(image.width() as i32, 64 + high[0] - low[0], "{px} px: not the box of its letters across");
        assert_eq!(image.height() as i32, 64 + high[1] - low[1], "{px} px: not the box of its lines");
        let middle = (low[1] + high[1]) as f32 / 2.0;
        let centre = (rows * step - rise) as f32 / 2.0;
        assert_eq!(
            shift,
            [0.0, middle - centre],
            "{px} px: the baseline is not half the ascender below the centre"
        );
    }
}

#[test]
fn a_hinted_letter_gives_its_coverage_in_256_levels_rounded_down() {
    assert_eq!(crate::hint::level(164.0 / 256.0 + 1e-4), 164);
    assert_eq!(crate::hint::level(156.5 / 256.0), 156);
    assert_eq!(crate::hint::level(1.0), 255);
    assert_eq!(crate::hint::level(0.0), 0);
    assert_ne!(((164.0 / 256.0 + 1e-4) * 255.0f32).round() as u8, 164);
}

#[test]
fn a_hinted_baseline_sits_by_its_valign_from_the_position_whatever_the_origin() {
    let fonts = [FontArc::try_from_slice(FONT).unwrap()];
    let px = 25.0;
    let plan = plan(&fonts, "Ag", px, 1.0, &Layout { hinted: true, ..Layout::default() }).unwrap();
    let [_, rise, fall] = sizes(&plan, &Layout::default()).map(|v| v as f32);
    for (valign, want) in [(Valign::Top, rise), (Valign::Center, rise / 2.0), (Valign::Bottom, -fall)] {
        for origin in [0.0, 0.3, 0.5, 1.0] {
            let layout = Layout { hinted: true, padding: 32.0, valign, origin, ..Layout::default() };
            let (image, shift) = crate::placed(&fonts, "Ag", px, Align::Center, 1.0, &layout).unwrap();
            let rows: Vec<u32> = (0..image.height())
                .filter(|&y| (0..image.width()).any(|x| image.get_pixel(x, y).0[3] > 0))
                .collect();
            let found = marks(&fonts, &plan, Align::Center, &Hinter::new(&fonts, plan.set.scale), 0);
            let bottom = found.iter().filter_map(|m| m.cbox).map(|b| b[3]).max().unwrap();
            let base = (*rows.last().unwrap() + 1) as f32 - bottom as f32;
            let at = base - origin * image.height() as f32 + shift[1];
            assert_eq!(at, want, "{valign:?} origin {origin}: the baseline is not where the valign puts it");
        }
    }
}

#[test]
fn a_hinted_line_step_ascender_and_descender_are_the_whole_pixels_freetype_gives_at_the_ppem_of_the_size() {
    let fonts = [FontArc::try_from_slice(FONT).unwrap()];
    let font = &fonts[0];
    let height = (font.ascent_unscaled() - font.descent_unscaled()) / font.units_per_em().unwrap();
    for (ppem, freetype) in
        [(25, [33, 26, 8]), (113, [150, 116, 35]), (141, [187, 144, 43]), (167, [221, 170, 51])]
    {
        let px = ppem as f32 * height;
        let plan = plan(&fonts, TEXT, px, 1.0, &Layout { hinted: true, ..Layout::default() }).unwrap();
        assert_eq!(sizes(&plan, &Layout::default()), freetype, "{ppem} ppem: not what FreeType gives");
    }
}
