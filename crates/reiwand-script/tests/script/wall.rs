use super::*;

const GIVEN: f64 = 20_454.0 * 86_400.0 + 13.0 * 3600.0 + 30.0 * 60.0 + 15.25;
const SOURCE: &str = r#"import { scene } from "reiwand";
    const loaded = new Date();
    class Mine extends Date {}
    export function update() {
        const d = new Date();
        const day = [d.getFullYear(), d.getMonth(), d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds()];
        const same = [Date.now() - d.getTime(), new Mine().getTime() - d.getTime(), Date() === d.toString()];
        const kind = [d instanceof Date, d.constructor === Date, new Mine() instanceof Date, Date.name];
        const rest = [performance.now(), new Date(2020, 0, 2, 3).getHours(), Date.UTC(2020, 0, 1), loaded.getHours()];
        scene.layer("a").text = [...day, d.getMilliseconds(), ...same, ...kind, ...rest].join(" ");
    }"#;

fn told(script: &mut Script, time: f64, wall: f64) -> String {
    let out = script.update(&Frame { wall, ..Frame::at(time) }).unwrap();
    layer(&out, "a").text.unwrap()
}

#[test]
fn a_given_wall_clock_is_the_only_time_a_script_reads() {
    let wall = Some((GIVEN, "UTC0".to_string()));
    let setup = Setup { wall, ..Setup::plain(&sources(&[("main.js", SOURCE)])) };
    let mut script = Script::load(&setup, Limits::default()).unwrap();
    let rest = "0 0 true true true true Date";
    assert_eq!(told(&mut script, 0.0, GIVEN), format!("2026 0 1 13 30 15 250 {rest} 0 3 1577836800000 13"));
    let later = told(&mut script, 2.5, GIVEN + 3600.0);
    assert_eq!(later, format!("2026 0 1 14 30 15 250 {rest} 2500 3 1577836800000 13"));
}

#[test]
fn without_a_given_wall_clock_a_script_reads_the_clock_of_the_computer() {
    let source = r#"import { scene } from "reiwand";
        export function update() { scene.layer("a").text = String(Date.now()); }"#;
    let mut script = load(source);
    let read: f64 = told(&mut script, 0.0, GIVEN).parse().unwrap();
    let real = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
    assert!((read / 1000.0 - real).abs() < 60.0, "{read} {real}");
}
