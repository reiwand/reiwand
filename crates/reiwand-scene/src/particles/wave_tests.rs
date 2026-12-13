use super::draws;
use crate::particles::motion::rand;

const F: [f32; 4] = [0.5, 4.0, 2.0, 30.0];
const G: [f32; 4] = [0.1, 0.9, 0.0, 0.0];

fn correlation(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len() as f32;
    let (ma, mb) = (a.iter().sum::<f32>() / n, b.iter().sum::<f32>() / n);
    let cov: f32 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let var = |v: &[f32], m: f32| v.iter().map(|x| (x - m).powi(2)).sum::<f32>();
    cov / (var(a, ma) * var(b, mb)).sqrt()
}

fn particles() -> [Vec<f32>; 4] {
    let mut out: [Vec<f32>; 4] = Default::default();
    for id in 0..4000u32 {
        let d = draws(F, G, |j| rand(7, id, 1000 + j));
        out.iter_mut().zip(d).for_each(|(v, x)| v.push(x));
    }
    out
}

#[test]
fn the_draws_of_a_sway_are_independent() {
    let [freq, scale, phase, peak] = particles();
    for (a, b) in [(&freq, &scale), (&freq, &phase), (&scale, &phase), (&scale, &peak)] {
        assert!(correlation(a, b).abs() < 0.05, "{}", correlation(a, b));
    }
}
