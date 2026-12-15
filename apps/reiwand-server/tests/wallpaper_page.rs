mod common;

use common::{Who, package_in_two, start, upload};
use reqwest::{Method, StatusCode};
use serde_json::json;

async fn page(server: &common::Server, path: &str) -> (StatusCode, String) {
    let call = server.call(Method::GET, path, &Who::Nobody).header("accept-language", "es");
    let response = call.send().await.unwrap();
    (response.status(), response.text().await.unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wallpaper_reads_in_the_readers_words_and_says_when_it_was_taken_away() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let sent =
        upload(&server, &admin, &package_in_two(server.dir.path(), "org.example.dawn", "Dawn", "Alba")).await;
    assert_eq!(sent["state"], "published");
    let (status, html) = page(&server, "/r/main/packages/org.example.dawn").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<h1>Alba</h1>") && html.contains("Un degradado tranquilo"), "{html}");
    assert!(html.contains("Cielo") && !html.contains(">sky<"), "the tags are words: {html}");
    assert!(html.contains("href=\"reiwand://add?url=") && html.contains("Abrir en Reiwand"), "{html}");
    let (fold, sha) = (html.find("<details").unwrap(), html.find("SHA-256").unwrap());
    assert!(fold < sha && fold < html.find("org.example.dawn</code>").unwrap(), "ids behind Details: {html}");
    let (_, catalog) = page(&server, "/r/main/").await;
    assert!(catalog.contains(">Alba</a>") && catalog.contains("de admin"), "{catalog}");
    assert!(!catalog.contains("▲"), "no votes, no counts: {catalog}");
    let statement = json!({"id": "org.example.dawn", "statement": "The preview shows another work."});
    let (status, _) = server.json(Method::POST, "/api/v1/r/main/mod/removed", &admin, Some(statement)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, gone) = page(&server, "/r/main/packages/org.example.dawn").await;
    assert_eq!(status, StatusCode::OK);
    assert!(gone.contains("Este fondo se retiró del catálogo") && !gone.contains("Alba"), "{gone}");
    let (status, _) = page(&server, "/r/main/packages/org.example.never").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
