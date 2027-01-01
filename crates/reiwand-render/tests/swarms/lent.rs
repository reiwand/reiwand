use super::fields::system;
use super::*;

const TO_P1: [&str; 2] =
    [r#"{ "keep_between": { "from": "p1", "to": "p1", "strength": 30 } }"#, r#"{ "drag": 8 }"#];

fn of(color: &str, shape: Value, count: u32, points: Value, children: Value) -> Value {
    let init = json!({ "life": [30, 30], "size": [2, 2], "color": [color, color] });
    let mut s = system(shape.clone(), init, json!({ "points": points, "children": children }));
    s["emitters"] = json!([{ "shape": shape, "rate": 0, "bursts": [{ "count": count }] }]);
    s
}

fn line() -> Value {
    json!({ "between": { "from": "p0", "to": "p1", "count": 3, "span": 1, "mode": "repeat" } })
}

fn spots(at: [[i32; 2]; 2]) -> Value {
    json!([{ "at": at[0] }, { "at": at[1] }])
}

fn linked(system: &str, on: &str, more: Value) -> Value {
    let mut c = json!({ "system": system, "on": on, "points_from": true });
    more.as_object().into_iter().flatten().for_each(|(k, v)| c[k] = v.clone());
    json!([c])
}

fn aimed(mut s: Value) -> Value {
    s["forces"] = TO_P1.iter().map(|f| serde_json::from_str::<Value>(f).unwrap()).collect();
    s
}

fn ends(r: &Renderer, systems: Value, more: Value, color: usize, gpu: bool) -> Option<Vec<[i32; 2]>> {
    let mut layer = json!({ "id": "p", "type": "particles", "system": "a" });
    more.as_object().into_iter().flatten().for_each(|(k, v)| layer[k] = v.clone());
    let mut run = Run::new(r, systems, json!([layer]), gpu)?;
    (0..90).for_each(|_| drop(run.frame(r, 1.0 / 30.0)));
    let all = r.particles(&run.view).unwrap().into_iter().flat_map(|(_, p)| p).flatten();
    let mut out: Vec<_> = all
        .filter(|p| p.age < p.life && (0..3).all(|c| (p.color[c] > 0.5) == (c == color)))
        .map(|p| p.pos.map(|v| v.round() as i32))
        .collect();
    out.sort();
    Some(out)
}

const PARENT: [[i32; 2]; 2] = [[20, 10], [80, 10]];
const OWN: [[i32; 2]; 2] = [[10, 60], [50, 60]];

fn pair(child: Value, on: &str, more: Value) -> Value {
    json!({ "a": of("#ff0000", line(), 3, spots(PARENT), linked("b", on, more)), "b": child })
}

fn green(shape: Value, count: u32) -> Value {
    of("#00ff00", shape, count, spots(OWN), json!([]))
}

#[test]
fn a_static_child_finds_the_points_of_its_parent_where_the_parent_has_them() {
    let Some(r) = renderer() else { return };
    let dot = json!({ "point": [0, 0] });
    let turned = json!({ "offset": [7, 9], "angle": 30, "scale": 0.5 });
    for gpu in [false, true] {
        for link in [json!({}), turned.clone()] {
            let shaped = pair(green(line(), 3), "static", link.clone());
            let Some(found) = ends(r, shaped, json!({}), 1, gpu) else { return };
            assert_eq!(found, [[20, 10], [50, 10], [80, 10]], "shape {link} gpu {gpu}");
            let pulled = pair(aimed(green(dot.clone(), 1)), "static", link.clone());
            assert_eq!(ends(r, pulled, json!({}), 1, gpu).unwrap(), [[80, 10]], "force {link} gpu {gpu}");
        }
        let still = pair(green(dot.clone(), 1), "static", json!({ "offset": [7, 9] }));
        assert_eq!(ends(r, still, json!({}), 1, gpu).unwrap(), [[27, 19]], "no point gpu {gpu}");
        let own = pair(green(line(), 3), "static", json!({ "points_from": false }));
        assert_eq!(ends(r, own, json!({}), 1, gpu).unwrap(), [[30, 70], [50, 70], [70, 70]], "own gpu {gpu}");
    }
}

#[test]
fn children_take_the_points_that_their_layer_moves() {
    let Some(r) = renderer() else { return };
    let dot = json!({ "point": [0, 0] });
    let moved = |p0: Value, p1: Value| json!({ "instance": { "points": [p0, p1] } });
    let far = moved(Value::Null, json!([80, 50]));
    for gpu in [false, true] {
        let shaped = pair(green(line(), 3), "static", json!({}));
        let Some(found) = ends(r, shaped, far.clone(), 1, gpu) else { return };
        assert_eq!(found, [[20, 10], [50, 30], [80, 50]], "static shape gpu {gpu}");
        for on in ["static", "spawn", "follow"] {
            let mut child = aimed(green(dot.clone(), 1));
            child["emitters"][0]["rate"] = json!(if on == "follow" { 1 } else { 0 });
            let found = ends(r, pair(child.clone(), on, json!({})), far.clone(), 1, gpu).unwrap();
            assert!(found.iter().filter(|p| **p == [80, 50]).count() > 0, "{on} gpu {gpu}: {found:?}");
            let own = pair(child, on, json!({ "points_from": false }));
            let found = ends(r, own, far.clone(), 1, gpu).unwrap();
            let kept = if on == "static" { [70, 70] } else { [50, 60] };
            assert!(found.contains(&kept) && !found.contains(&[80, 50]), "own {on} gpu {gpu}: {found:?}");
        }
        let stands = pair(green(dot.clone(), 1), "static", json!({ "points_from": false }));
        let found = ends(r, stands, moved(json!([40, 30]), Value::Null), 1, gpu).unwrap();
        assert_eq!(found, [[40, 30]], "place gpu {gpu}");
    }
}

fn family(space: &str, on: &str, middle: Value, last: Value) -> Value {
    let dot = json!({ "point": [0, 0] });
    let mut all = json!({
        "a": of("#ff0000", json!({ "point": [90, 50] }), 1, spots(PARENT), linked("b", "spawn", middle)),
        "b": of("#00ff00", dot.clone(), 1, spots([[30, 20], [120, 60]]), linked("c", on, last)),
        "c": aimed(of("#0000ff", dot, 1, spots(OWN), json!([])))
    });
    ["a", "b", "c"].iter().for_each(|s| all[*s]["space"] = json!(space));
    all
}

#[test]
fn what_a_child_of_a_child_aims_at_moves_with_the_layer_in_both_spaces() {
    let Some(r) = renderer() else { return };
    let shifted = json!({ "transform": { "position": [90, 35] } });
    for gpu in [false, true] {
        for on in ["spawn", "static"] {
            for (link, x, y) in [(json!({}), 120, 60), (json!({ "points_from": false }), 50, 60)] {
                let own = link["points_from"] == false && on == "static";
                let (x, y) = if own { (x + 30, y + 20) } else { (x, y) };
                let local = family("local", on, json!({}), link.clone());
                let Some(found) = ends(r, local, shifted.clone(), 2, gpu) else { return };
                assert_eq!(found, [[x, y]], "local {on} {link} gpu {gpu}");
                let world = family("world", on, json!({}), link.clone());
                let found = ends(r, world, shifted.clone(), 2, gpu).unwrap();
                assert_eq!(found, [[x + 10, y - 5]], "world {on} {link} gpu {gpu}");
            }
        }
        let middle = json!({ "offset": [9, 4], "scale": 0.5 });
        let found = ends(r, family("local", "spawn", middle, json!({})), json!({}), 2, gpu).unwrap();
        assert_eq!(found, [[120, 60]], "the points of a parent that is a child, gpu {gpu}");
    }
}
