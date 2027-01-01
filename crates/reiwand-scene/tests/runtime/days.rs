use super::*;

const DAYS: [f64; 4] = [0.0, 86_400.0, 530_000.0, 1_100_000.0];
const FRAME: f64 = 1.0 / 60.0;

fn watched<T>(scene: serde_json::Value, start: f64, read: impl Fn(&Frame<'_>) -> T) -> Vec<(f64, T)> {
    let mut rt = runtime(&scene.to_string());
    rt.seek(start);
    let mut out = Vec::new();
    for _ in 0..60 {
        out.push((rt.time(), read(&rt.frame(VIEW, Quality::Q3))));
        rt.advance(FRAME);
    }
    out
}

fn solid(extra: serde_json::Value) -> serde_json::Value {
    let mut layer = json!({ "id": "s", "type": "solid", "color": "#ff0000" });
    extra.as_object().unwrap().iter().for_each(|(k, v)| layer[k] = v.clone());
    json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] }, "layers": [layer] })
}

#[test]
fn looping_keys_follow_the_clock_after_days_as_in_the_first_minute() {
    for start in DAYS {
        for (repeat, lap) in [("repeat", 3.0), ("pingpong", 6.0)] {
            let keys = json!({ "opacity": { "keys": [[0, 0.5], [3, 1]], "loop": repeat } });
            for (t, seen) in watched(solid(keys), start, |f| f.draws[0].opacity) {
                let u = t.rem_euclid(lap);
                let wanted = 0.5 + (if u > 3.0 { lap - u } else { u }) / 6.0;
                let off = (f64::from(seen) - wanted).abs();
                assert!(off < 1e-5, "{repeat} at {t}: {seen} and not {wanted}");
            }
        }
    }
}

#[test]
fn a_turn_by_keys_takes_the_same_step_every_frame_after_days() {
    for start in DAYS {
        let keys = json!({ "transform": { "rotation": { "keys": [[0, 0], [24, -360]], "loop": "repeat" } } });
        let angle =
            |f: &Frame<'_>| f64::from(f.draws[0].world.0[1].atan2(f.draws[0].world.0[0]).to_degrees());
        let seen = watched(solid(keys), start, angle);
        for pair in seen.windows(2) {
            let step = (pair[0].1 - pair[1].1 + 180.0).rem_euclid(360.0) - 180.0;
            assert!((step.abs() - 0.25).abs() < 2e-3, "a step of {step} degrees at {}", pair[0].0);
        }
    }
}

#[test]
fn a_sheet_shows_each_picture_in_its_turn_after_days() {
    let sheet = |f: &Frame<'_>| match &f.draws[0].content {
        Content::Image { frame, .. } => *frame,
        _ => None,
    };
    let scene = json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] },
        "assets": { "a": { "path": "a.png", "frames": 30, "atlas": [30, 1], "fps": 30 } },
        "layers": [{ "id": "s", "type": "image", "image": "a" }] });
    for start in DAYS {
        let seen = watched(scene.clone(), start + 0.005, sheet);
        let steps =
            seen.windows(2).map(|p| (p[1].1.unwrap() + 30 - p[0].1.unwrap()) % 30).collect::<Vec<_>>();
        assert!(steps.iter().all(|s| *s < 2), "pictures were skipped at {start}: {steps:?}");
        assert!(
            (29..31).contains(&steps.iter().sum::<u32>()),
            "a second did not show 30 pictures at {start}"
        );
    }
}

#[test]
fn a_shaken_camera_glides_after_days() {
    let mut scene = solid(json!({}));
    scene["canvas"]["camera"] = json!({ "shake": { "amplitude": 10, "speed": 1, "roughness": 0 } });
    for start in DAYS {
        let seen = watched(scene.clone(), start + 0.3, |f| f.camera.0[4]);
        let still = seen.windows(2).filter(|p| p[0].1 == p[1].1).count();
        let most = seen.windows(2).map(|p| (p[0].1 - p[1].1).abs()).fold(0.0, f32::max);
        assert!(still < 3 && most < 0.6, "{still} frames still and a jump of {most} at {start}");
    }
}
