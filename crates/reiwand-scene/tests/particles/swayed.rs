use super::*;

const OWN: f32 = 0.231_732_37;

fn swaying(wave: Json) -> String {
    let births = json!({ "alpha": [1.0], "color": [[1.0, 1.0, 1.0]], "depth": [0.0], "depth_speed": [0.0],
        "end": "stop", "frame": [0.0], "life": [4.0], "offset": [[0.0, 0.0]], "period": 0.0, "random": [OWN],
        "rotation": [0.0], "size": [16.0], "spin": [0.0], "time": [1.0 / 120.0], "velocity": [[0.0, 0.0]] });
    let mut o = json!({ "what": "position", "from": "top", "freq": [0.1592, 0.4775], "scale": [0, 400],
        "phase": [0, 0], "mask": [1, 0], "random": "shared", "number": "particle", "y": "quarter_turn",
        "counted_from": "one_step_before_birth" });
    wave.as_object().unwrap().iter().for_each(|(k, v)| o[k] = v.clone());
    let system = json!({ "capacity": 2, "seed": 0, "first_step": "one_step_in",
        "emitters": [{ "shape": { "point": [960, 540] }, "rate": 0, "births": births }],
        "init": { "life": [4, 4], "speed": [0, 0], "size": [16, 16] }, "forces": [{ "oscillate": o }], "collide": [] });
    let layer =
        json!({ "blend_space": "canvas", "id": "p", "type": "particles", "system": "dots", "visible": true });
    let doc = json!({ "schema": SCHEMA, "canvas": { "size": [1920, 1080] }, "clock": { "seed": 1_700_000_000 },
        "layers": [layer], "particles": { "dots": prefill::completed(system) } });
    reiwand_fill::whole(&doc.to_string())
}

fn offsets(text: &str, frames: &[usize]) -> Vec<[f32; 2]> {
    let mut rt = runtime(text);
    let bake = Bake::new(&rt.scene, 0, Tier::T3, false, |_| None).unwrap();
    let (mut cloud, mut stamp, mut out) = (Cloud::new(bake.allocs[0]), 0, Vec::new());
    for n in 1..=*frames.last().unwrap() {
        rt.advance(1.0 / 60.0);
        rt.frame([0.0, 0.0, 1920.0, 1080.0], Quality::Q3);
        let swarm = rt.swarm(0).unwrap();
        if std::mem::replace(&mut stamp, swarm.stamp) != swarm.stamp {
            swarm.steps.iter().for_each(|s| cloud.step(&bake.apply(0, s), &bake.points));
        }
        if frames.contains(&n) {
            let p = cloud.particles.iter().find(|p| p.age < p.life).unwrap();
            out.push([p.pos[0] - 960.0, p.pos[1] - 540.0]);
        }
    }
    out
}

fn near(got: &[[f32; 2]], axis: usize, want: &[f32], within: f32) {
    for (g, w) in got.iter().zip(want) {
        assert!((g[axis] - w).abs() < within, "{got:?} against {want:?}");
    }
}

#[test]
fn a_shared_sway_can_take_its_number_from_the_births_table() {
    let got = offsets(&swaying(json!({})), &[25, 49, 73, 96]);
    near(&got, 0, &[51.6, 86.7, 93.8, 71.8], 0.06);
    let drawn = offsets(&swaying(json!({ "number": "force" })), &[25]);
    assert!((drawn[0][0] - 51.6).abs() > 10.0, "{drawn:?}");
    let born = offsets(&swaying(json!({ "counted_from": "birth" })), &[25, 96]);
    let first = 400.0 * OWN * (std::f32::consts::TAU * (0.1592 + (0.4775 - 0.1592) * OWN) / 60.0).sin();
    born.iter()
        .zip([got[0], got[3]].iter())
        .for_each(|(b, g)| assert!((g[0] - b[0] - first).abs() < 1e-2, "{b:?} {g:?}"));
}

#[test]
fn a_y_lead_in_seconds_per_unit_of_the_number_replaces_the_quarter_turn() {
    let lead = json!({ "mask": [0, 1], "y": { "lead": std::f32::consts::TAU } });
    near(&offsets(&swaying(lead), &[25, 96]), 1, &[39.4, 168.6], 0.06);
    let turn = offsets(&swaying(json!({ "mask": [0, 1] })), &[25, 96]);
    assert!((turn[0][1] - 39.4).abs() > 10.0, "{turn:?}");
}

#[test]
fn a_shared_phase_may_reach_two_pi_seconds() {
    let far = json!({ "phase": [0, std::f32::consts::TAU * std::f32::consts::TAU] });
    near(&offsets(&swaying(far), &[25, 49, 73, 96]), 0, &[-39.4, -92.2, -140.9, -168.6], 0.085);
    assert!(
        issues(with(
            sparks(),
            json!({ "forces": [{ "oscillate": { "what": "alpha", "from": "top",
        "freq": [1, 2], "scale": [0, 1], "phase": [0, 39.5], "random": "shared" } }] })
        ))
        .is_empty()
    );
}

#[test]
fn the_own_number_needs_a_shared_draw_and_a_lead_needs_a_moving_sway() {
    let refused = |wave: Json, end: &str| {
        issues(with(sparks(), json!({ "forces": [{ "oscillate": wave }] })))
            .iter()
            .any(|i| matches!(i, Issue::Type(p) if p.ends_with(end)))
    };
    let base =
        json!({ "what": "position", "from": "top", "freq": [1, 2], "scale": [0, 4], "number": "particle" });
    assert!(refused(base.clone(), "oscillate/number"));
    let mut shared = base.clone();
    shared["random"] = json!("shared");
    assert!(!refused(shared.clone(), "oscillate/number"));
    shared["what"] = json!("alpha");
    shared["y"] = json!({ "lead": 1 });
    assert!(refused(shared, "oscillate/y"));
}
