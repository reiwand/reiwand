use super::SIZE;
use super::swarm::{close, shown_on};
use reiwand_scene::Quality;
use serde_json::{Value, json};

#[test]
fn refraction_in_pixels_ignores_the_sprite_size() {
    let back = json!({ "id": "back", "type": "image", "image": "mask", "size": [160, 90],
        "transform": { "position": [80, 45] } });
    let size = json!({ "refract": { "normal": "bump", "units": "size", "amount": 1 } });
    let pixels = |shift: u32| json!({ "refract": { "normal": "bump", "units": "pixels", "shift": shift } });
    for gpu in [false, true] {
        let take = |render: Value, side: u32| {
            shown_on(render, side, vec![back.clone()], (gpu, false), (Quality::Q3, SIZE))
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
            shown_on(render.clone(), 40, vec![back.clone()], (true, false), (quality, screen))
        };
        let (Some(by_size), Some(by_pixels)) = (take(&size), take(&pixels)) else { continue };
        assert!(close(&by_size, &by_pixels), "{screen:?} {quality:?}: 20 canvas px is half a 40 px sprite");
    }
}
