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

#[tokio::test(flavor = "multi_thread")]
async fn the_account_links_each_upload_to_its_page_and_offers_a_new_version_after_a_refusal() {
    let server = start(&[("REIWAND_AUTO_PUBLISH", "trusted")]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "user").await;
    let dir = server.dir.path();
    upload(&server, &admin, &package_in_two(dir, "org.example.dawn", "Dawn", "Alba")).await;
    upload(&server, &ana, &common::package(dir, "org.example.dusk", "1.0.0")).await;
    let (_, queue) = server.json(Method::GET, "/api/v1/mod/queue", &admin, None).await;
    let case = queue["items"][0]["id"].as_i64().unwrap();
    let reject = json!({"decision": "reject", "statement": "The preview shows another work."});
    let path = format!("/api/v1/mod/cases/{case}/decision");
    assert_eq!(server.json(Method::POST, &path, &admin, Some(reject)).await.0, StatusCode::OK);
    let mine = |who: &'static str| {
        let who = if who == "admin" { &admin } else { &ana };
        server.call(Method::GET, "/account", who).header("accept-language", "es").send()
    };
    let html = mine("admin").await.unwrap().text().await.unwrap();
    assert!(html.contains("href=\"/r/main/packages/org.example.dawn\""), "{html}");
    assert!(html.contains("Usas ") && !html.contains("usas "), "{html}");
    let html = mine("ana").await.unwrap().text().await.unwrap();
    assert!(html.contains("href=\"#upload\"") && html.contains("Subir una versión nueva"), "{html}");
    assert!(
        !html.contains("href=\"/r/main/packages/org.example.dusk\""),
        "a refused upload has no page: {html}"
    );
}
