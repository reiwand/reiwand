mod common;

use common::{Server, Who, package, start, upload};
use reqwest::{Method, StatusCode};
use serde_json::json;

async fn call(
    server: &Server,
    method: Method,
    path: &str,
    who: &Who,
    fields: &[(&str, &str)],
) -> (StatusCode, String, String) {
    let mut call = server.call(method.clone(), path, who).header("accept-language", "en");
    if method == Method::POST {
        call = call.form(fields);
    }
    let reply = call.send().await.unwrap();
    let place = reply.headers().get("location").map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
    let cookie =
        reply.headers().get_all("set-cookie").iter().any(|c| c.to_str().unwrap().starts_with("said="));
    (reply.status(), place, if cookie { "said".into() } else { reply.text().await.unwrap() })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_private_repository_asks_for_access_or_for_signing_in() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "First", false, false).unwrap();
    let admin = server.admin().await;
    let bob = server.user(&admin, "bob", "user").await;
    let make = json!({"name": "vault", "title": "Family vault"});
    assert_eq!(
        server.json(Method::POST, "/api/v1/admin/repos", &admin, Some(make)).await.0,
        StatusCode::CREATED
    );
    let set = json!({"private": true});
    server.json(Method::PATCH, "/api/v1/admin/repos/vault", &admin, Some(set)).await;
    for path in ["/r/vault/", "/r/vault/packages/org.example.dawn"] {
        let (status, place, _) = call(&server, Method::GET, path, &Who::Nobody, &[]).await;
        assert_eq!((status, place), (StatusCode::SEE_OTHER, format!("/login?next={path}")));
        let (status, _, page) = call(&server, Method::GET, path, &bob, &[]).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(page.contains("This repository is private") && page.contains("Family vault"), "{page}");
        assert!(page.contains("Sign out") && !page.contains("Sign in first"));
    }
    assert_eq!(call(&server, Method::GET, "/r/vault/", &admin, &[]).await.0, StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn taking_away_an_unknown_id_names_it_and_blocking_says_done() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "First", false, false).unwrap();
    let admin = server.admin().await;
    let (status, _, page) =
        call(&server, Method::POST, "/mod/hide", &admin, &[("id", "org.example.none"), ("reason", "Short")])
            .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(page.contains("No wallpaper has the identifier “org.example.none” in main"));
    assert!(page.contains("Write at least 10 characters") && page.contains("value=\"org.example.none\""));
    upload(&server, &admin, &package(server.dir.path(), "org.example.dawn", "1.0.0")).await;
    let why = [("id", "org.example.dawn"), ("reason", "The author asked to redo it.")];
    let done = call(&server, Method::POST, "/mod/hide", &admin, &why).await;
    assert_eq!((done.0, done.1.as_str(), done.2.as_str()), (StatusCode::SEE_OTHER, "/mod#withdrawn", "said"));
    let again = call(&server, Method::POST, "/mod/hide", &admin, &why).await;
    assert!(again.2.contains("is already withdrawn"));
    let sha = "4".repeat(64);
    let block =
        call(&server, Method::POST, "/mod/blocked", &admin, &[("sha256", &sha), ("reason", "Copied")]).await;
    assert_eq!((block.0, block.2.as_str()), (StatusCode::SEE_OTHER, "said"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_report_names_who_uploaded_the_wallpaper() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "First", false, false).unwrap();
    let admin = server.admin().await;
    upload(&server, &admin, &package(server.dir.path(), "org.example.dawn", "1.0.0")).await;
    let said = json!({"category": "spam", "details": "Same as another one."});
    let path = "/api/v1/r/main/packages/org.example.dawn/reports";
    server.json(Method::POST, path, &Who::Nobody, Some(said)).await;
    let (_, _, page) = call(&server, Method::GET, "/mod", &admin, &[]).await;
    assert!(page.contains("uploaded by admin"), "{page}");
}
