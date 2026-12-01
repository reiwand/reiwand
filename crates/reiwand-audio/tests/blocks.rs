use reiwand_audio::{Blocks, band_of_bins};

const RATE: u32 = 48_000;

fn sine(at: usize, hz: f64, peak: f64) -> f32 {
    (peak * (std::f64::consts::TAU * hz * at as f64 / f64::from(RATE)).sin()) as f32
}

fn played(seconds: f64, wave: impl Fn(usize) -> f32) -> Vec<(f64, [[f32; 64]; 2])> {
    let mut blocks = Blocks::new(RATE, 0);
    let mut seen = vec![(0.0, [[0.0; 64]; 2])];
    for at in 0..(seconds * f64::from(RATE)) as usize {
        blocks.push([wave(at), wave(at)]);
        let shown = blocks.shown();
        if seen.last().is_none_or(|(_, last)| *last != shown) {
            seen.push(((at + 1) as f64 / f64::from(RATE), shown));
        }
    }
    seen.split_off(1)
}

#[test]
fn the_first_29_bands_hold_one_bin_each_and_the_last_bin_is_band_63() {
    let band = band_of_bins();
    assert!((0..29).all(|j| band[j] == j), "{:?}", &band[..30]);
    assert_eq!((band[29], band[30], band[31]), (29, 29, 30));
    assert_eq!(band[638], 63);
}

#[test]
fn a_tone_on_a_bin_reads_its_peak_times_the_tilt_of_that_bin() {
    let bin = 33.0 * f64::from(RATE) / 2089.0;
    let tilt = 0.501 - (std::f64::consts::PI * 32.0 / 639.0).cos() * (1.0 - 0.501);
    let want = 54.16 * 0.5 * tilt.sqrt();
    let seen = played(0.2, |at| sine(at, bin, 0.5));
    let got = f64::from(seen.last().unwrap().1[0][band_of_bins()[32]]);
    assert!((got - want).abs() < 0.01 * want, "{got} against {want}");
}

#[test]
fn a_table_shows_on_the_first_tick_of_8_ms_after_its_block_is_taken() {
    let seen = played(0.2, |at| sine(at, 1001.0, 0.5));
    let times: Vec<f64> = seen.iter().map(|(t, _)| (t * 1000.0).round()).collect();
    assert_eq!(times, [24.0, 56.0, 80.0, 112.0, 144.0, 176.0, 200.0]);
}

#[test]
fn a_sample_of_minus_one_leaves_its_block_empty() {
    let seen = played(0.03, |at| if at == 100 { -1.0 } else { sine(at, 1000.0, 0.5) });
    assert!(seen.iter().all(|(_, t)| t[0].iter().all(|&v| v == 0.0)), "{seen:?}");
}
