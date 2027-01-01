use super::*;

const SONGS: &str = r#"import { scene, sound } from "reiwand";
const song = sound("bell");
let [calls, frames, idle] = [0, 0, 0];
export function update() {
    frames += 1;
    if (!song.playing) { song.play(); calls += 1; }
    idle += song.playing ? 0 : 1;
    scene.layer("note").text = `${frames} ${calls} ${idle}`;
}
"#;

fn mute(on: bool) {
    settings::update(|config| {
        config.playback.muted = on;
        Ok(())
    })
    .unwrap();
}

pub(super) fn a_muted_phone_tells_scripts_what_would_be_playing() {
    let source = tempfile::tempdir().unwrap();
    fs::write(source.path().join("tone.wav"), super::sounded::wav()).unwrap();
    fs::write(source.path().join("songs.js"), SONGS).unwrap();
    let mut text = json!({ "schema": reiwand_scene::SCHEMA, "canvas": { "size": [64, 32] },
        "assets": { "tone": { "path": "tone.wav" } },
        "timelines": [{ "id": "never", "duration": 1, "autoplay": false, "events": [{ "name": "never", "t": 0.5 }] }],
        "layers": [{ "id": "note", "type": "text", "text": "", "size": 8, "font": "sans-serif" },
            { "id": "bell", "type": "sound", "sound": "tone", "loop": false, "play_on": "event:never" }],
        "scripts": [{ "path": "songs.js", "events": ["update"], "uses": ["sounds", "layers"] }] });
    reiwand_fill::complete(reiwand_fill::Format::Scene, &mut text);
    fs::write(source.path().join("scene.json"), text.to_string()).unwrap();
    let mut manifest = json!({ "schema": reiwand_format::SCHEMA, "id": "org.example.songs", "version": "1.0.0",
        "title": "Songs", "license": "CC0-1.0", "kind": "scene", "entry": "scene.json",
        "content": { "rating": "general" }, "photosensitive": false, "origin": { "kind": "original" } });
    reiwand_fill::manifests::complete(&mut manifest);
    fs::write(source.path().join("manifest.json"), manifest.to_string()).unwrap();
    let wpak = source.path().join("songs.wpak");
    reiwand_format::build(source.path(), &wpak, &reiwand_format::Limits::default()).unwrap();
    let uid = store::store(&mut File::open(&wpak).unwrap(), "songs.wpak").unwrap().0;
    let path = library::with(|lib| Ok(lib.item(&uid)?.path)).unwrap();
    let before = settings::playback().muted;
    mute(true);
    let power = power::Power {
        charging: true,
        saver: false,
        low: false,
        thermal: 0,
        headroom: 0.0,
        still: false,
        percent: -1,
    };
    let Some(r) = renderer() else { return };
    let mut stage = Stage::new(uid.clone(), pack::load(&path).unwrap());
    let told = |stage: &Stage| {
        let note = stage.runtime().read("note").and_then(|n| n.text).unwrap_or_default();
        note.split(' ').filter_map(|n| n.parse().ok()).collect::<Vec<u32>>()
    };
    let (mut clock, mut began) = (0, None);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while began.is_none_or(|at| stage.runtime().time() < at + 1.8) && std::time::Instant::now() < end {
        clock += 50_000_000;
        stage.render(r, ((64, 32), clock, 60), (power, reiwand_scene::Tier::T3), &[], true).unwrap();
        began = began.or_else(|| (!told(&stage).is_empty()).then(|| stage.runtime().time()));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let [frames, calls, idle] = told(&stage)[..] else { panic!("the script did not run") };
    assert!(
        frames > 15 && (3..=5).contains(&calls) && idle == 0,
        "{frames} frames, {calls} calls, {idle} idle"
    );
    assert!(!stage.sounding(), "a muted phone opened its sound");
    mute(before);
    ask(json!({ "op": "remove", "uids": [uid] }));
}
