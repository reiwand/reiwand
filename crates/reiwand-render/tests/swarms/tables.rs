use super::fields::{agree, alive, both};
use super::*;

pub(super) fn table(
    time: Vec<f32>,
    offset: Vec<[f32; 2]>,
    velocity: Vec<[f32; 2]>,
    end: &str,
    period: f32,
) -> Value {
    let n = time.len();
    let random: Vec<f32> = (0..n).map(|k| (k as f32 + 0.5) / n as f32).collect();
    let color: Vec<[f32; 3]> = (0..n).map(|k| [1.0, (k % 7) as f32 / 7.0, 1.0]).collect();
    json!({ "capacity": 4096, "seed": 3,
        "emitters": [{ "shape": { "point": [80, 40] }, "births": { "end": end, "period": period, "time": time,
            "offset": offset, "velocity": velocity, "size": vec![2; n], "life": vec![30; n], "rotation": vec![0; n],
            "spin": vec![0; n], "frame": vec![0; n], "color": color, "alpha": vec![1; n], "random": random,
            "depth": vec![0; n], "depth_speed": vec![0; n] } }],
        "init": { "life": [1, 1], "speed": [0, 0], "size": [1, 1], "color": ["#ffffff", "#ffffff"] } })
}

fn layers() -> Value {
    json!([{ "blend_space": "canvas", "id": "p", "type": "particles", "system": "s" }])
}

#[test]
fn three_rows_are_born_where_and_when_they_say_on_both_paths() {
    let Some(r) = renderer() else { return };
    let three = table(
        vec![0.0, 0.5, 1.0],
        vec![[10.0, 0.0], [-20.0, 5.0], [0.0, -30.0]],
        vec![[0.0, 0.0]; 3],
        "stop",
        0.0,
    );
    let Some(found) = both(r, &json!({ "s": three }), &layers(), 36) else { return };
    agree("three rows", &found, 0.05);
    let at: Vec<[f32; 2]> = found[1].iter().map(|p| p.pos).collect();
    assert_eq!(at, vec![[90.0, 40.0], [60.0, 45.0], [80.0, 10.0]], "{:?}", found[1]);
}

#[test]
fn thousands_of_written_births_give_the_same_pixels_every_time() {
    let Some(r) = renderer() else { return };
    let n = 2000;
    let time: Vec<f32> = (0..n).map(|k| k as f32 / n as f32).collect();
    let offset: Vec<[f32; 2]> =
        (0..n).map(|k| [((k * 37) % 150) as f32 - 75.0, ((k * 53) % 70) as f32 - 35.0]).collect();
    let velocity: Vec<[f32; 2]> =
        (0..n).map(|k| [((k % 11) as f32 - 5.0) * 3.0, ((k % 13) as f32 - 6.0) * 2.0]).collect();
    let systems = json!({ "s": table(time, offset, velocity, "stop", 0.0) });
    let Some(found) = both(r, &systems, &layers(), 45) else { return };
    assert_eq!(found[0].len(), n, "every written birth lives on the processor");
    agree("thousands", &found, 0.05);
    for gpu in [false, true] {
        let shots: Vec<Vec<u8>> = (0..2)
            .filter_map(|_| {
                let mut run = Run::new(r, systems.clone(), layers(), gpu)?;
                (0..44).for_each(|_| drop(run.frame(r, 1.0 / 30.0)));
                let last = run.frame(r, 1.0 / 30.0);
                assert_eq!(alive(r, &run).len(), n);
                Some(last)
            })
            .collect();
        if let [a, b] = &shots[..] {
            assert!(a == b, "gpu {gpu}: the same table gives the same pixels");
            assert!(a.chunks(4).filter(|p| p[0] > 0).count() > 1000, "gpu {gpu}: the births are drawn");
        }
    }
}

#[test]
fn rows_three_steps_apart_are_born_on_their_own_frame_on_both_paths() {
    let Some(r) = renderer() else { return };
    let tick = 1.0 / 60.0;
    let time: Vec<f32> = (0..4).map(|k| (3.0 * k as f32 + 2.5) / 60.0).collect();
    let systems =
        json!({ "s": table(time.clone(), vec![[-70.0, 0.0]; 4], vec![[600.0, 0.0]; 4], "stop", 0.0) });
    for gpu in [false, true] {
        let Some(mut run) = Run::new(r, systems.clone(), layers(), gpu) else { return };
        drop(run.frame(r, 0.0));
        for frame in 1..14usize {
            drop(run.frame(r, tick));
            let born =
                time.iter().filter(|t| (**t as f64 / tick - 1e-6).ceil() as usize <= frame + 1).count();
            let mut xs: Vec<f32> = alive(r, &run).iter().map(|p| p.pos[0] - 10.0).collect();
            xs.sort_by(f32::total_cmp);
            assert_eq!(xs.len(), born, "gpu {gpu}, frame {frame}: {xs:?}");
            let newest = time[born.saturating_sub(1)];
            let want = 600.0 * (((frame + 1) as f32) / 60.0 - newest);
            assert!(born == 0 || (xs[0] - want).abs() < 0.05, "gpu {gpu}, frame {frame}: {xs:?} want {want}");
        }
    }
}

#[test]
fn rows_in_depth_fall_with_the_forces_before_the_perspective_on_both_paths() {
    let Some(r) = renderer() else { return };
    let mut s = table(vec![0.0, 0.0], vec![[0.0, 0.0]; 2], vec![[0.0, 0.0]; 2], "stop", 0.0);
    let births = &mut s["emitters"][0]["births"];
    (births["depth"], births["depth_speed"]) = (json!([-50, 100]), json!([0, 20]));
    (s["perspective"], s["forces"]) = (
        json!({ "focal": 100, "near": 5, "drag": "plane" }),
        json!([{ "gravity": { "plane": [0, 100], "depth": 0 } }]),
    );
    let Some(found) = both(r, &json!({ "s": s }), &layers(), 30) else { return };
    agree("rows in depth", &found, 0.05);
    for all in &found {
        let mut deep: Vec<[f32; 2]> = all.iter().map(|p| p.depth).collect();
        deep.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert!((deep[0][0] + 50.0).abs() < 1e-3 && (deep[1][0] - 120.0).abs() < 0.5, "{deep:?}");
        assert!(all.iter().all(|p| p.pos[1] > 80.0 && p.vel[1] > 90.0), "{all:?}");
    }
}
