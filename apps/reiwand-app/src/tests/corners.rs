use std::path::Path;

fn qml() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    files
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "qml"))
        .map(|p| {
            (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap())
        })
        .collect()
}

fn block(text: &str, start: usize) -> &str {
    let mut depth = 0;
    for (i, c) in text[start..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 1 => return &text[start..start + i],
            '}' => depth -= 1,
            _ => {}
        }
    }
    &text[start..]
}

#[test]
fn every_moving_preview_on_a_card_keeps_the_rounded_corners() {
    for (name, text) in qml() {
        if name != "Moving.qml" && name != "Thumbnail.qml" {
            assert!(
                !text.contains("AnimatedImage {"),
                "{name} plays an animated preview that is not cut to its corners: use Moving"
            );
        }
        for (at, _) in text.match_indices("LiveCover {") {
            let body = block(&text, at);
            assert!(
                body.contains("corner:"),
                "{name} plays a live preview with square corners: give LiveCover its corner"
            );
        }
    }
    let moving = qml().into_iter().find(|(name, _)| name == "Moving.qml").unwrap().1;
    assert!(
        moving.contains("ShadowedTexture") && moving.contains("Look.radius"),
        "Moving no longer rounds its corners"
    );
}
