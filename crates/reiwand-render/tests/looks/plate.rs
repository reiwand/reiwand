use super::fonts::boxes;
use super::*;

#[test]
fn a_text_on_its_box_blends_as_one_layer_with_what_is_below() {
    let Some(r) = renderer() else { return };
    let shot = |blend: &str, opacity: f64, cache: bool| {
        let text = json!({ "id": "k", "type": "text", "text": "Ok", "font": "b", "size": 14, "color": "#80e6ff",
            "blend": blend, "opacity": opacity, "cache": cache, "transform": { "position": [50, 25] },
            "background": { "color": "#33e6b3", "padding": [20, 10], "radius": 0 } });
        let scene =
            json!({ "canvas": canvas("#994d26"), "assets": { "b": { "path": "b.ttf" } }, "layers": [text] });
        let mut shot = Shot::with(r, scene, &[]);
        let assets =
            SceneAssets { fonts: [("b".to_string(), Arc::new(boxes()))].into(), ..Default::default() };
        shot.view = r.scene_view(&shot.runtime.scene, &assets, shot.runtime.props()).unwrap();
        shot.pixels(r)
    };
    for (blend, opacity) in [("difference", 1.0), ("overlay", 1.0), ("multiply", 1.0), ("normal", 0.5)] {
        let (direct, apart) = (shot(blend, opacity, false), shot(blend, opacity, true));
        let all = (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y)));
        let far = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > 3);
        let off = all.clone().filter(|&(x, y)| far(at(&direct, x, y), at(&apart, x, y))).count();
        assert_eq!(off, 0, "{blend} at {opacity}: pixels unlike the layer drawn apart");
        let (plate, bare) = (at(&direct, 30, 20), at(&direct, 2, 2));
        assert!(far(plate, bare), "{blend} at {opacity}: the box is lost, {plate:?}");
        let black = all.filter(|&(x, y)| at(&direct, x, y) == [0, 0, 0]).count();
        assert_eq!(black, 0, "{blend} at {opacity}: a black line around the box");
    }
}
