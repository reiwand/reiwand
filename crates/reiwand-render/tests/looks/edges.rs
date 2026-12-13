use super::*;

fn ends(wrap: &str, more: Value) -> Vec<u8> {
    let r = renderer().unwrap();
    let ends = picture(2, 1, |x, _| if x == 0 { [0, 0, 0, 255] } else { [255; 4] });
    let mut asset = json!({ "path": "rb.png", "wrap": wrap });
    asset.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let layer = json!({ "size": [2, 1], "transform": { "position": [50, 25], "scale": [50.0, 50.0] } });
    Shot::with(r, sheet(asset, layer), &[("rb", ends)]).pixels(r)
}

#[test]
fn a_repeating_picture_mixes_with_its_other_side_at_the_edge_and_a_clamped_one_does_not() {
    if renderer().is_none() {
        return;
    }
    let edges = |pixels: &[u8]| (at(pixels, 0, 25)[0], at(pixels, 99, 25)[0]);
    let (left, right) = edges(&ends("clamp", json!({})));
    assert!(left < 10 && right > 245, "clamp {left} {right}");
    let (left, right) = edges(&ends("repeat", json!({})));
    assert!(left > 100 && right < 220, "repeat {left} {right}");
    assert_eq!(edges(&ends("mirror", json!({}))), edges(&ends("clamp", json!({}))));
    let cell = edges(&ends("repeat", json!({ "atlas": [1, 2], "fps": 1 })));
    assert!(cell.0 < 10 && cell.1 < 10, "a cell of a sheet keeps clamping: {cell:?}");
}
