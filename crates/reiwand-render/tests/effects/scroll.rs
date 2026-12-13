use super::*;

#[test]
fn scroll_wraps_around_the_layer() {
    let Some(mut run) = Fx::new("scroll", json!({ "speed": [0.5, 0] })).input(halves(RED, BLUE)).run() else {
        return;
    };
    run.shot().check(&[((10, 16), RED), ((54, 16), BLUE)]);
    run.runtime.advance(1.0);
    run.shot().check(&[((10, 16), BLUE), ((54, 16), RED), ((0, 16), BLUE), ((63, 16), RED)]);
    run.runtime.advance(1.0);
    run.shot().check(&[((10, 16), RED), ((54, 16), BLUE)]);
}

#[test]
fn scroll_reads_the_whole_layer_when_the_layer_is_larger_than_the_canvas() {
    let Some(mut run) =
        Fx::new("scroll", json!({ "speed": [0.5, 0] })).src(json!({ "size": [W * 4, H * 4] })).run()
    else {
        return;
    };
    run.runtime.advance(1.0);
    let shot = run.shot();
    let row: Vec<u8> = (0..4).map(|k| shot.at(k * 8, 16)[0]).collect();
    assert!(row.windows(2).all(|w| w[0] < w[1]), "a gradient, not a flat block: {row:?}");
}
