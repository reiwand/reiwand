use super::*;

const TICK: f64 = 1.0 / 60.0;

fn spaced(steps: f64, offset: f64, n: usize, end: Json) -> Json {
    let time: Vec<f64> = (0..n).map(|k| (steps * k as f64 + offset) * TICK).collect();
    json!({ "end": end["end"], "period": end["period"], "time": time,
        "offset": vec![[0, 0]; n], "velocity": vec![[600, 0]; n], "size": (0..n).map(|k| k + 1).collect::<Vec<_>>(),
        "life": vec![30; n], "rotation": vec![0; n], "spin": vec![0; n], "frame": vec![0; n],
        "color": vec![[1, 1, 1]; n], "alpha": vec![1; n], "random": vec![0.5; n],
        "depth": vec![0; n], "depth_speed": vec![0; n] })
}

fn frames(births: Json, prewarm: f64, count: usize) -> Vec<Vec<Particle>> {
    let mut s = still(json!({ "emitters": [{ "shape": { "point": [100, 50] }, "births": births }] }));
    s["prewarm"] = json!(prewarm);
    let mut fly = Fly::of(json!({ "a": s }));
    let mut seen = vec![{
        fly.frame(0.0);
        fly.alive(0)
    }];
    for _ in 1..count {
        fly.frame(TICK);
        seen.push(fly.alive(0));
    }
    seen
}

fn first(seen: &[Vec<Particle>], size: f32) -> Option<(usize, f32)> {
    seen.iter()
        .enumerate()
        .find_map(|(k, all)| all.iter().find(|p| p.size == size).map(|p| (k, p.pos[0] - 100.0)))
}

fn check(births: Json, times: &[f64], count: usize) {
    let seen = frames(births, 0.0, count);
    for (k, t) in times.iter().enumerate() {
        let frame = (t / TICK - 1e-9).ceil() as usize - 1;
        let want = 600.0 * ((frame + 1) as f64 * TICK - t);
        let got = first(&seen, (k + 1) as f32);
        assert!(
            got.is_some_and(|(f, x)| f == frame && (f64::from(x) - want).abs() < 0.05),
            "row {k} at {t}: want frame {frame} and {want} px, got {got:?}"
        );
    }
}

#[test]
fn rows_some_steps_apart_are_born_on_the_frame_of_their_time_with_their_own_advance() {
    for steps in [1.0, 2.0, 3.0] {
        for offset in [0.37, 2.5] {
            let n = 6;
            let times: Vec<f64> = (0..n).map(|k| (steps * k as f64 + offset) * TICK).collect();
            check(spaced(steps, offset, n, json!({ "end": "stop", "period": 0 })), &times, 40);
        }
    }
}

#[test]
fn a_repeated_table_keeps_the_frames_of_its_times_on_every_pass() {
    let period = 20.0 * TICK;
    let births = spaced(3.0, 2.5, 4, json!({ "end": "repeat", "period": period }));
    let times: Vec<f64> =
        (0..3).flat_map(|p| (0..4).map(move |k| (3.0 * k as f64 + 2.5) * TICK + p as f64 * period)).collect();
    let seen = frames(births, 0.0, 70);
    for (j, t) in times.iter().enumerate() {
        let frame = (t / TICK - 1e-9).ceil() as usize - 1;
        let size = (j % 4 + 1) as f32;
        let born = seen[frame].iter().filter(|p| p.size == size).count()
            > seen[frame - 1].iter().filter(|p| p.size == size).count();
        assert!(born, "birth {j} at {t} is not born on frame {frame}");
    }
}

#[test]
fn a_warmed_table_has_its_late_births_where_their_times_put_them() {
    let births = spaced(3.0, 2.5, 6, json!({ "end": "stop", "period": 0 }));
    let seen = frames(births, 0.25, 2);
    let mut xs: Vec<f32> = seen[0].iter().map(|p| p.pos[0] - 100.0).collect();
    xs.sort_by(f32::total_cmp);
    xs.windows(2).for_each(|w| {
        assert!((w[1] - w[0] - 30.0).abs() < 0.05, "rows 3 steps apart are 30 px apart: {xs:?}")
    });
}
