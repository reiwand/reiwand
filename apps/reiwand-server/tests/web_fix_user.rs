mod common;

use common::{Who, package_in_two, start, upload};
use reqwest::{Method, StatusCode};
use serde_json::json;

async fn page(server: &common::Server, path: &str, who: &Who) -> (StatusCode, String) {
    let call = server.call(Method::GET, path, who).header("accept-language", "es");
    let response = call.send().await.unwrap();
    (response.status(), response.text().await.unwrap())
}

async fn send(
    server: &common::Server,
    path: &str,
    who: &Who,
    fields: &[(&str, &str)],
) -> (StatusCode, String) {
    let call = server.call(Method::POST, path, who).header("accept-language", "es").form(fields);
    let response = call.send().await.unwrap();
    (response.status(), response.text().await.unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn titles_read_in_the_readers_language_on_every_page_and_repositories_by_their_name() {
    let server = start(&[("REIWAND_AUTO_PUBLISH", "trusted")]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "user").await;
    let dir = server.dir.path();
    upload(&server, &admin, &package_in_two(dir, "org.example.dawn", "Dawn", "Alba")).await;
    upload(&server, &ana, &package_in_two(dir, "org.example.dusk", "Dusk", "Ocaso")).await;
    let feature = json!({"id": "org.example.dawn", "note": "Chosen"});
    let (status, _) = server.json(Method::POST, "/api/v1/r/main/admin/featured", &admin, Some(feature)).await;
    assert_eq!(status, StatusCode::OK);
    let (_, front) = page(&server, "/", &Who::Nobody).await;
    assert!(front.contains("Portada: «Alba»") && front.contains("<h2>Example wallpapers"), "{front}");
    let (_, catalog) = page(&server, "/r/main/", &Who::Nobody).await;
    assert!(catalog.contains("<h1>Example wallpapers</h1>"), "{catalog}");
    let (_, wallpaper) = page(&server, "/r/main/packages/org.example.dawn", &Who::Nobody).await;
    assert!(wallpaper.contains("Añade «Example wallpapers» a Reiwand"), "{wallpaper}");
    let (_, account) = page(&server, "/account", &admin).await;
    assert!(account.contains(">Alba</a>") && !account.contains(">Dawn<"), "{account}");
    let (_, review) = page(&server, "/mod", &admin).await;
    assert!(review.contains("Ocaso") && !review.contains("Dusk"), "{review}");
    let (_, featured) = page(&server, "/admin/featured", &admin).await;
    assert!(featured.contains(">Alba</a>") && !featured.contains("<table"), "rows, not a table: {featured}");
    assert!(featured.contains("<h2>Example wallpapers</h2>"), "{featured}");
}

#[tokio::test(flavor = "multi_thread")]
async fn forms_keep_what_was_typed_after_a_refusal() {
    let server = start(&[]).await;
    let admin = server.admin().await;
    let (_, made) =
        server.json(Method::POST, "/api/v1/admin/invites", &admin, Some(json!({"role": "user"}))).await;
    let code = made["code"].as_str().unwrap();
    let fields = [("handle", "bea"), ("password", "bea is my password"), ("invite", code)];
    let (status, html) = send(&server, "/register", &Who::Nobody, &fields).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{html}");
    assert!(html.contains("value=\"bea\"") && html.contains(&format!("value=\"{code}\"")), "{html}");
    assert!(html.contains("field-error"), "the reason sits under its field: {html}");
    let ana = server.user(&admin, "ana", "user").await;
    drop(ana);
    let db = rusqlite::Connection::open(server.dir.path().join("data/db/reiwand.sqlite")).unwrap();
    let id: i64 = db.query_row("SELECT id FROM users WHERE handle = 'ana'", [], |r| r.get(0)).unwrap();
    let path = format!("/admin/people/accounts/{id}");
    let (status, html) = send(&server, &path, &admin, &[("quota_gb", "lots")]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{html}");
    assert!(html.contains("value=\"lots\"") && html.contains("El espacio es un número de GB"), "{html}");
}
