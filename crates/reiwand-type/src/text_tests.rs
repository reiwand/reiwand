use super::plan;
use ab_glyph::{Font, FontArc};
use reiwand_scene::Layout;

const FONT: &[u8] = include_bytes!("../../../apps/reiwand-app/look/fonts/RedHatDisplay.ttf");

fn pens(text: &str, size: f32, k: f32, whole: bool) -> Vec<f32> {
    let fonts = [FontArc::try_from_slice(FONT).unwrap()];
    let px = (size * k * 2.0).round() / 2.0;
    let layout = Layout { whole, ..Layout::default() };
    let plan = plan(&fonts, text, px, px / size, &layout).unwrap();
    plan.lines[0].glyphs.iter().map(|g| g.x / (px / size)).collect()
}

fn expected(text: &str, size: f32, cut: fn(f32) -> f32, kern_cut: fn(f32) -> f32) -> Vec<f32> {
    let font = FontArc::try_from_slice(FONT).unwrap();
    let unit = size / (font.ascent_unscaled() - font.descent_unscaled());
    let (mut pen, mut last, mut out) = (0.0, None, Vec::new());
    for c in text.chars() {
        let id = font.glyph_id(c);
        pen += last.map_or(0.0, |l| kern_cut(font.kern_unscaled(l, id) * unit));
        out.push(pen);
        pen += cut(font.h_advance_unscaled(id) * unit);
        last = Some(id);
    }
    out
}

#[test]
fn whole_advances_place_each_glyph_at_the_sum_of_the_advances_cut_to_whole_layer_pixels() {
    let text = "12:34:56 Today, AVA";
    for (size, k) in [(60.0, 2.452), (35.0, 1.0), (146.0, 0.5)] {
        let got = pens(text, size, k, true);
        let want = expected(text, size, f32::floor, f32::trunc);
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            assert!((g - w).abs() < 2e-3, "glyph {i} at size {size}, scale {k}: {g} not {w}");
            assert!((g - g.round()).abs() < 2e-3, "glyph {i} off whole pixels: {g}");
        }
    }
}

#[test]
fn hinted_advances_are_the_exact_advance_cut_to_whole_pixels() {
    let fonts = [FontArc::try_from_slice(FONT).unwrap()];
    let (font, layout) = (&fonts[0], Layout { hinted: true, ..Layout::default() });
    let upem = font.units_per_em().unwrap() as i64;
    let mut whole = 0;
    for px in [132.3, 66.15, 33.075, 99.225, 133.6, 48.0] {
        let per_em = (super::ppem(font, ab_glyph::PxScale::from(px)).unwrap() * 64.0) as i64;
        for c in "HhnoO0158.-".chars() {
            let id = font.glyph_id(c);
            if font.kern_unscaled(id, id) != 0.0 {
                continue;
            }
            let units = font.h_advance_unscaled(id) as i64;
            let plan = plan(&fonts, &format!("{c}{c}"), px, 1.0, &layout).unwrap();
            let step = plan.lines[0].glyphs[1].x - plan.lines[0].glyphs[0].x;
            assert_eq!(step, (units * per_em).div_euclid(upem * 64) as f32, "{c} at {px}");
            whole += usize::from((units * per_em) % (upem * 64) == 0);
        }
    }
    assert!(whole > 8, "only {whole} advances were whole pixels");
}

#[test]
fn without_whole_advances_the_pen_follows_the_font_as_before() {
    let text = "12:34:56 Today, AVA";
    let (got, want) = (pens(text, 60.0, 2.452, false), expected(text, 60.0, |v| v, |v| v));
    assert!(got.iter().zip(&want).all(|(g, w)| (g - w).abs() < 1e-2), "{got:?} {want:?}");
    assert!(got.iter().any(|g| (g - g.round()).abs() > 0.01), "exact advances came out whole: {got:?}");
}

fn unhinted() -> Vec<u8> {
    let mut font = FONT.to_vec();
    let at = font.windows(4).position(|w| w == b"prep").unwrap();
    font[at..at + 4].copy_from_slice(b"prex");
    font
}

fn blurred_rows(text: &str, px: f32, hinted: bool) -> usize {
    let fonts = [FontArc::try_from_vec(unhinted()).unwrap()];
    let layout = Layout { hinted, ..Layout::default() };
    let image = crate::raster(&fonts, text, px, reiwand_scene::Align::Left, 1.0, &layout).unwrap();
    let ink = |y| (0..image.width()).map(|x| u32::from(image.get_pixel(x, y).0[3])).sum::<u32>();
    let rows: Vec<u32> = (0..image.height()).map(ink).collect();
    let top = rows.iter().copied().max().unwrap_or(0);
    rows.iter().filter(|r| **r * 100 > top * 15 && **r * 100 < top * 85).count()
}

#[test]
fn a_font_without_instructions_of_its_own_is_hinted_so_its_small_bars_sit_on_whole_rows() {
    let mut blurred = 0;
    for px in 8..=21 {
        assert_eq!(blurred_rows("= = =", px as f32, true), 0, "{px} px: hinted bars spread over rows");
        blurred += blurred_rows("= = =", px as f32, false);
    }
    assert!(blurred >= 8, "plain bars were already on whole rows: {blurred}");
}
