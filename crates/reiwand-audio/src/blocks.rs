use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};
use reiwand_scene::BANDS;
use std::sync::Arc;

const BINS: usize = 639;
const HOP: f64 = 0.03;
const LEAD: f64 = 0.01;
const TICK: f64 = 0.008;
const TILT: f64 = 0.501;

pub struct Blocks {
    fft: Arc<dyn RealToComplex<f64>>,
    rate: f64,
    length: usize,
    take: usize,
    hop: usize,
    lead: usize,
    next: i64,
    taken_now: i64,
    held: [Vec<f64>; 2],
    band: [usize; BINS],
    tilt: [f64; BINS],
    due: Vec<(f64, [[f32; BANDS]; 2])>,
    shown: [[f32; BANDS]; 2],
}

pub fn band_of_bins() -> [usize; BINS] {
    let mut out = [0; BINS];
    for i in 0..BINS {
        let by = ((i as f64 / BINS as f64).powf(0.25) * BANDS as f64) as usize % BANDS;
        out[i] = if i == 0 { by.min(1) } else { by.min(out[i - 1] + 1) };
    }
    out
}

impl Blocks {
    pub fn new(rate: u32, from: usize) -> Blocks {
        let rate = f64::from(rate.max(1));
        let length = ((rate / 44_100.0).max(1.0) * 1920.0) as usize;
        let take = length * 2 / 3;
        let (hop, lead) = ((HOP * rate).round() as usize, (LEAD * rate).round() as usize);
        let fft = RealFftPlanner::new().plan_fft_forward(length);
        let tilt = std::array::from_fn(|i| {
            TILT - (std::f64::consts::PI * i as f64 / BINS as f64).cos() * (1.0 - TILT)
        });
        let first = (from + lead) as i64 / hop as i64;
        Blocks {
            fft,
            rate,
            length,
            take,
            hop,
            lead,
            next: first,
            taken_now: from as i64,
            held: [vec![0.0; take], vec![0.0; take]],
            band: band_of_bins(),
            tilt,
            due: Vec::new(),
            shown: [[0.0; BANDS]; 2],
        }
    }

    pub fn push(&mut self, pair: [f32; 2]) {
        let start = self.next * self.hop as i64 - self.lead as i64;
        let at = self.taken_now - start;
        if (0..self.take as i64).contains(&at) {
            for (c, s) in pair.into_iter().enumerate() {
                self.held[c][at as usize] = f64::from(s);
            }
        }
        self.taken_now += 1;
        if self.taken_now == start + self.hop as i64 {
            let tables = [0, 1].map(|c| self.table(c));
            let due = (self.taken_now as f64 / self.rate / TICK - 1e-9).ceil() * TICK;
            self.due.push((due, tables));
            self.held.iter_mut().for_each(|h| h.fill(0.0));
            self.next += 1;
        }
    }

    pub fn shown(&mut self) -> [[f32; BANDS]; 2] {
        let now = self.taken_now as f64 / self.rate + 1e-9;
        let ready = self.due.iter().rposition(|(due, _)| *due <= now);
        if let Some(i) = ready {
            self.shown = self.due[i].1;
            self.due.drain(..=i);
        }
        self.shown
    }

    fn table(&self, channel: usize) -> [f32; BANDS] {
        let held = &self.held[channel];
        let part = |f: &dyn Fn(f64) -> f64| -> Vec<Complex<f64>> {
            let mut input: Vec<f64> =
                (0..self.length).map(|n| f(held.get(n).copied().unwrap_or(0.0))).collect();
            let mut out = self.fft.make_output_vec();
            let _ = self.fft.process(&mut input, &mut out);
            out
        };
        let (re, im) = (part(&|s| 127.0 * s + 127.0), part(&|s| 1.0 / (127.0 * s + 127.0)));
        let scale = 0.001 * 640.0 / (self.length as f64 * 0.5);
        let mut bands = [0.0f64; BANDS];
        for i in 0..BINS {
            let k = i + 1;
            let x = re[k] + Complex::new(0.0, 1.0) * im[k];
            let v = (self.tilt[i] * x.norm_sqr()).sqrt();
            let v = if v.is_finite() { v } else { 0.0 };
            bands[self.band[i]] = bands[self.band[i]].max(v);
        }
        bands.map(|b| (b * scale) as f32)
    }
}
