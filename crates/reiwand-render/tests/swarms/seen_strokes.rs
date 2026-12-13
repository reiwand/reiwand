use super::*;

pub(super) struct Stroke {
    pub(super) count: usize,
    pub(super) wide: u32,
    pub(super) high: u32,
    pub(super) angle: f64,
}

pub(super) fn measure(pixels: &[u8]) -> Stroke {
    let lit: Vec<(f64, f64)> = (0..SIZE.1)
        .flat_map(|y| (0..SIZE.0).map(move |x| (x, y)))
        .filter(|(x, y)| at(pixels, *x, *y)[0] > 100)
        .map(|(x, y)| (f64::from(x), f64::from(y)))
        .collect();
    let n = lit.len().max(1) as f64;
    let (mx, my) = (lit.iter().map(|p| p.0).sum::<f64>() / n, lit.iter().map(|p| p.1).sum::<f64>() / n);
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for (x, y) in &lit {
        (sxx, syy, sxy) = (sxx + (x - mx).powi(2), syy + (y - my).powi(2), sxy + (x - mx) * (y - my));
    }
    let span = |f: fn(&(f64, f64)) -> f64| {
        let v: Vec<f64> = lit.iter().map(f).collect();
        v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min) + 1.0
    };
    let wide = if lit.is_empty() { 0 } else { span(|p| p.0) as u32 };
    let high = if lit.is_empty() { 0 } else { span(|p| p.1) as u32 };
    Stroke { count: lit.len(), wide, high, angle: 0.5 * (2.0 * sxy).atan2(sxx - syy).to_degrees() }
}
