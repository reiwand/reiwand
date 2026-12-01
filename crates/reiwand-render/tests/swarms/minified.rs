use super::drawn::dot;
use super::*;
use image::{Rgba, RgbaImage};
use reiwand_ktx2::{Codec, Options, encode};

fn board() -> RgbaImage {
    RgbaImage::from_fn(64, 64, |x, y| if (x + y) % 2 == 0 { Rgba([255; 4]) } else { Rgba([0, 0, 0, 255]) })
}

fn shown(r: &Renderer, picture: Arc<Pixels>, size: u32, gpu: bool) -> Option<u8> {
    let render = json!({ "texture": "p" });
    let system = dot(
        [80.0, 40.0],
        json!({ "render": render, "init": { "life": [100, 100], "speed": [0, 0], "size": [size, size], "color": ["#ffffff", "#ffffff"] } }),
    );
    let layers = json!([{ "blend_space": "srgb", "id": "p", "type": "particles", "system": "s" }]);
    let assets = json!({ "p": { "path": "p.png" } });
    let mut run = Run::with(r, (json!({ "s": system }), layers, assets), vec![("p", picture)], gpu)?;
    run.frame(r, 0.0);
    let pixels = run.frame(r, 1.0 / 30.0);
    let reds: Vec<u8> = (-2..2)
        .flat_map(|y| (-2..2).map(move |x| (x, y)))
        .map(|(x, y)| at(&pixels, (80 + x) as u32, (40 + y) as u32)[0])
        .collect();
    Some(reds.iter().max()? - reds.iter().min()?)
}

fn own_levels() -> Arc<Pixels> {
    let options = Options { codec: Codec::Uastc, quality: 90, srgb: true, mips: true, repeat: false };
    Pixels::ktx2(encode(&board(), &options).unwrap()).unwrap()
}

#[test]
fn a_sprite_drawn_small_reads_the_smaller_copies_of_its_picture() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let Some(range) = shown(r, Pixels::new(board()), 20, gpu) else { continue };
        assert!(
            range <= 12,
            "gpu {gpu}: a sprite of 20 px from a picture of 64 shows its fine detail as noise: {range}"
        );
    }
}

#[test]
fn a_sprite_that_changes_size_does_not_jump_from_one_level_to_the_next() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        for (name, picture) in [("made once", Pixels::new(board())), ("its own levels", own_levels())] {
            let (Some(a), Some(b)) = (shown(r, picture.clone(), 44, gpu), shown(r, picture, 46, gpu)) else {
                continue;
            };
            assert!(
                a.abs_diff(b) <= 40,
                "gpu {gpu}, {name}: 44 px shows {a} and 46 px {b}: the levels are not mixed"
            );
        }
    }
}
