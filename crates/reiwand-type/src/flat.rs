use ab_glyph_rasterizer::{Point, Rasterizer, point};

pub(crate) fn flat(ras: &mut Rasterizer, p: [Point; 4], quad: bool) {
    if quad {
        let d = [p[0].x + p[3].x - 2.0 * p[1].x, p[0].y + p[3].y - 2.0 * p[1].y];
        let mut d = (d[0].abs().max(d[1].abs()) * 256.0).round() as i64;
        let mut n = 1;
        if d > 64 {
            while d > 64 || n < 2 {
                d >>= 2;
                n *= 2;
            }
        }
        let mut last = p[0];
        for i in 1..=n {
            let (t, u) = (i as f32 / n as f32, 1.0 - i as f32 / n as f32);
            let w = [u * u, 2.0 * u * t, t * t];
            let cut = |v: f32| if i == n { v } else { (v * 256.0).floor() / 256.0 };
            let x = w[0] * p[0].x + w[1] * p[1].x + w[2] * p[3].x;
            let next = point(cut(x), cut(w[0] * p[0].y + w[1] * p[1].y + w[2] * p[3].y));
            ras.draw_line(last, next);
            last = next;
        }
        return;
    }
    let far = |a: f32, b: f32, c: f32| {
        (a * 256.0).abs() > 128.0 || (b * 256.0).abs() > 128.0 || (c * 256.0).abs() > 128.0
    };
    let [a, b, c, e] = p;
    let bent = far(2.0 * e.x - 3.0 * c.x + a.x, 2.0 * e.y - 3.0 * c.y + a.y, 0.0)
        || far(e.x - 3.0 * b.x + 2.0 * a.x, e.y - 3.0 * b.y + 2.0 * a.y, 0.0);
    if !bent {
        ras.draw_line(a, e);
        return;
    }
    let mid = |p: Point, q: Point| point((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
    let (ab, bc, ce) = (mid(a, b), mid(b, c), mid(c, e));
    let (abc, bce) = (mid(ab, bc), mid(bc, ce));
    let m = mid(abc, bce);
    flat(ras, [a, ab, abc, m], false);
    flat(ras, [m, bce, ce, e], false);
}
