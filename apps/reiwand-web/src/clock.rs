const SOURCE: &str = include_str!("clock.js");

pub fn script(post: &str, key: &str, wall: f64) -> String {
    format!(
        "{}({}, {}, {}, {});",
        SOURCE.trim_end(),
        "globalThis",
        post,
        serde_json::json!(key),
        serde_json::json!(wall)
    )
}

pub fn step(key: &str, at: f64) -> String {
    let at = if at.is_finite() { at.max(0.0) * 1000.0 } else { 0.0 };
    format!(
        "window.__reiwandStep && window.__reiwandStep({}, {})",
        serde_json::json!(key),
        serde_json::json!(at)
    )
}
