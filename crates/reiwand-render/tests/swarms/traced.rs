use super::fields::{alive, system};
use super::*;
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

struct Shared(Rc<RefCell<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn traced(r: &Renderer, systems: Value, layers: Value, frames: usize) -> Option<(Run, Vec<u8>, Vec<Value>)> {
    let mut run = Run::new(r, systems, layers, false)?;
    let bytes = Rc::new(RefCell::new(Vec::new()));
    reiwand_render::trace_particles(Some(Box::new(Shared(bytes.clone())))).unwrap();
    let mut pixels = Vec::new();
    for _ in 0..frames {
        pixels = run.frame(r, 1.0 / 30.0);
    }
    reiwand_render::trace_particles(None).unwrap();
    let text = String::from_utf8(bytes.borrow().clone()).unwrap();
    Some((run, pixels, text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()))
}

#[test]
fn a_particle_names_its_emitter_and_the_count_of_its_birth() {
    let Some(r) = renderer() else { return };
    let burst = |x: i32, count: u32| json!({ "shape": { "point": [x, 40] }, "bursts": [{ "count": count }] });
    let two = system(json!(null), json!({}), json!({ "emitters": [burst(40, 3), burst(120, 2)] }));
    let layers = json!([{ "id": "p", "type": "particles", "system": "s" }]);
    let Some((_, _, rows)) = traced(r, json!({ "s": two }), layers, 3) else { return };
    let end = rows.iter().filter_map(|r| r["step"].as_u64()).max();
    let mut last: Vec<(u64, u64, bool)> = rows
        .iter()
        .filter(|r| r["step"].as_u64() == end)
        .map(|r| {
            let left = r["position"][0].as_f64().unwrap() < 80.0;
            (r["emitter"].as_u64().unwrap(), r["birth"].as_u64().unwrap(), left)
        })
        .collect();
    last.sort_unstable();
    assert_eq!(last, [(0, 0, true), (0, 1, true), (0, 2, true), (1, 0, false), (1, 1, false)]);
}

#[test]
fn the_trace_holds_every_step_and_the_particle_where_it_is_drawn() {
    let Some(r) = renderer() else { return };
    let shape = json!({ "box": { "from": [82, 42], "to": [83, 43] } });
    let init = json!({ "size": [12, 12], "color": ["#ff8000", "#ff8000"] });
    let one = system(shape, init, json!({ "capacity": 1, "prewarm": 0.5 }));
    let layers = json!([{ "id": "p", "type": "particles", "system": "s",
        "transform": { "position": [100, 40], "scale": [2, 2] } }]);
    let Some((run, pixels, rows)) = traced(r, json!({ "s": one }), layers, 2) else { return };
    let phase = |f: u64, p: &str| rows.iter().any(|r| r["frame"] == f && r["phase"] == p);
    assert!(phase(0, "prewarm") && phase(1, "shown"), "prewarm then shown steps");
    assert!(!phase(1, "prewarm"), "only the first frame warms");
    let steps: Vec<u64> = rows.iter().map(|r| r["step"].as_u64().unwrap()).collect();
    assert!(steps.windows(2).all(|w| w[1] == w[0] + 1), "one live particle per step: {steps:?}");
    let last = rows.last().unwrap();
    let now = alive(r, &run);
    assert_eq!(now.len(), 1);
    let pos = [now[0].pos[0], now[0].pos[1], now[0].depth[0]];
    assert_eq!(last["position"], json!(pos), "the trace holds the state the renderer keeps");
    assert_eq!(last["id"], json!(now[0].id));
    assert_eq!(last["number"], json!(now[0].rand));
    assert_eq!((last["layer"].as_str(), last["system"].as_str()), (Some("p"), Some("s")));
    let drawn = &last["drawn"];
    let canvas = drawn["canvas"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    assert!(
        (drawn["size"].as_f64().unwrap() - 24.0).abs() < 0.5,
        "the layer scale doubles the size: {drawn}"
    );
    let (x, y) = (canvas[0].round() as u32, canvas[1].round() as u32);
    assert!(
        x != pos[0].round() as u32 || y != pos[1].round() as u32,
        "the canvas point is moved by the layer"
    );
    let color = drawn["color"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    assert_eq!(
        at(&pixels, pos[0] as u32, pos[1] as u32),
        [0; 3],
        "nothing is drawn where the system holds it"
    );
    let seen = at(&pixels, x, y);
    for (c, (got, want)) in seen.iter().zip(&color).enumerate() {
        let want = (want * color[3] * 255.0).round();
        assert!((f64::from(*got) - want).abs() <= 3.0, "channel {c} at {x},{y}: {got} drawn, {want} traced");
    }
}
