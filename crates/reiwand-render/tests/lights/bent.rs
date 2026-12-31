use super::SIZE;
use super::swarm::{close, shown_on};
use reiwand_scene::Quality;
use serde_json::{Value, json};

const RIGHT: [u8; 4] = [255, 128, 128, 255];
const UP: [u8; 4] = [128, 255, 128, 255];

#[test]
fn refraction_in_pixels_ignores_the_sprite_size() {
    let back = json!({ "id": "back", "type": "image", "image": "mask", "size": [160, 90],
        "transform": { "position": [80, 45] } });
    let size = json!({ "refract": { "normal": "bump", "units": "size", "amount": 1 } });
    let pixels = |shift: u32| json!({ "refract": { "normal": "bump", "units": "pixels", "shift": shift } });
    for gpu in [false, true] {
        let take = |render: Value, side: u32| {
            shown_on(render, (side, RIGHT), vec![back.clone()], (gpu, false), (Quality::Q3, SIZE))
        };
        let Some(full) = take(size.clone(), 40) else { continue };
        let Some(same) = take(pixels(20), 40) else { continue };
        assert!(close(&full, &same), "gpu {gpu}: a 40 px sprite at amount 1 shifts 20 px");
        let (Some(thin), Some(far)) = (take(size.clone(), 8), take(pixels(20), 8)) else { continue };
        assert!(!close(&thin, &far), "gpu {gpu}: an 8 px sprite shifts 20 px by pixels, 4 px by size");
        let Some(wide) = take(pixels(40), 40) else { continue };
        assert!(!close(&same, &wide), "gpu {gpu}: the shift grows with its value");
    }
}

#[test]
fn refraction_in_pixels_bends_by_canvas_pixels_on_every_screen() {
    let back = json!({ "id": "back", "type": "image", "image": "mask", "size": [160, 90],
        "transform": { "position": [80, 45] } });
    let size = json!({ "refract": { "normal": "bump", "units": "size", "amount": 1 } });
    let pixels = json!({ "refract": { "normal": "bump", "units": "pixels", "shift": 20 } });
    for (quality, screen) in [(Quality::Q3, (320, 180)), (Quality::Q3, (80, 45)), (Quality::Q2, (320, 180))] {
        let take = |render: &Value| {
            shown_on(render.clone(), (40, RIGHT), vec![back.clone()], (true, false), (quality, screen))
        };
        let (Some(by_size), Some(by_pixels)) = (take(&size), take(&pixels)) else { continue };
        assert!(close(&by_size, &by_pixels), "{screen:?} {quality:?}: 20 canvas px is half a 40 px sprite");
    }
}

#[test]
fn a_mirrored_particles_layer_mirrors_its_bend() {
    let back = |turn: u32| {
        json!({ "id": "back", "type": "image", "image": "mask", "size": [160, 160],
            "transform": { "position": [80, 45], "rotation": turn } })
    };
    let bend = json!({ "refract": { "normal": "bump", "units": "pixels", "shift": 20 } });
    let take = |scale: [i32; 2], bump: [u8; 4], turn: u32| {
        let layer = json!({ "id": "p", "type": "particles", "system": "s",
            "transform": { "position": [80, 45], "origin": [0.5, 0.5], "scale": scale } });
        shown_on(bend.clone(), (40, bump), vec![back(turn), layer], (true, false), (Quality::Q3, SIZE))
    };
    let (Some(plain), Some(across), Some(down)) =
        (take([1, 1], UP, 90), take([-1, 1], UP, 90), take([1, -1], UP, 90))
    else {
        return;
    };
    assert!(close(&plain, &across), "a left-right mirror keeps a bend that points up");
    assert!(!close(&plain, &down), "an up-down mirror turns a bend that points up");
    let (Some(plain), Some(across), Some(down)) =
        (take([1, 1], RIGHT, 0), take([-1, 1], RIGHT, 0), take([1, -1], RIGHT, 0))
    else {
        return;
    };
    assert!(close(&plain, &down), "an up-down mirror keeps a bend that points right");
    assert!(!close(&plain, &across), "a left-right mirror turns a bend that points right");
}
