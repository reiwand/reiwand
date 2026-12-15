mod common;

use common::{Server, Who, package, start, upload};
use reqwest::{Method, StatusCode};
use serde_json::json;

async fn fetch(server: &Server, path: &str, who: &Who) -> String {
    let reply = server.call(Method::GET, path, who).header("accept-language", "en").send().await.unwrap();
    reply.text().await.unwrap()
}

async fn post(
    server: &Server,
    path: &str,
    who: &Who,
    fields: &[(&str, &str)],
) -> (StatusCode, String, String) {
    let call = server.call(Method::POST, path, who).header("accept-language", "en");
    let reply = call.form(fields).send().await.unwrap();
    let place = reply.headers().get("location").map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
    (reply.status(), place, reply.text().await.unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wallpaper_withdrawn_from_its_case_is_listed_and_returns_after_a_question() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "trusted").await;
    upload(&server, &ana, &package(server.dir.path(), "org.example.dawn", "1.0.0")).await;
    let path = "/api/v1/r/main/packages/org.example.dawn/reports";
    let said = json!({"category": "spam", "details": "Same picture as another one."});
    assert_eq!(server.json(Method::POST, path, &Who::Nobody, Some(said)).await.0, StatusCode::CREATED);
    let (_, queue) = server.json(Method::GET, "/api/v1/mod/queue", &admin, None).await;
    let case = queue["items"][0]["id"].as_i64().unwrap();
    let remove = [("decision", "remove"), ("statement", "It copies another wallpaper of this server.")];
    assert_eq!(post(&server, &format!("/mod/cases/{case}"), &admin, &remove).await.0, StatusCode::SEE_OTHER);
    let ask = format!("/mod?restore=case-{case}#withdrawn");
    let page = fetch(&server, "/mod", &admin).await;
    assert!(page.contains(&ask.replace('&', "&amp;")) && page.contains("It copies another wallpaper"));
    assert!(!page.contains(&format!("value=\"case-{case}\"")));
    let asking = fetch(&server, &format!("/mod?restore=case-{case}"), &admin).await;
    assert!(asking.contains(&format!("value=\"case-{case}\"")) && asking.contains("to the catalog?"));
    let key = format!("case-{case}");
    let back = post(&server, "/mod/withdrawn", &admin, &[("key", key.as_str())]).await;
    assert_eq!((back.0, back.1.as_str()), (StatusCode::SEE_OTHER, format!("/mod?decided={case}").as_str()));
    let page = fetch(&server, &back.1, &admin).await;
    assert!(page.contains("You restored") && !page.contains("restore=case-"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_blocked_file_shows_at_the_top_of_its_list_and_a_short_hash_is_explained() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let wrong = post(&server, "/mod/blocked", &admin, &[("sha256", "abc"), ("reason", "Copied work")]).await;
    assert_eq!(wrong.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(wrong.2.contains("Paste the 64 letters") && wrong.2.contains("value=\"Copied work\""));
    let (old, new) = ("1".repeat(64), "2".repeat(64));
    for sha in [&old, &new] {
        let done = post(&server, "/mod/blocked", &admin, &[("sha256", sha), ("reason", "Copied work")]).await;
        assert_eq!((done.0, done.1), (StatusCode::SEE_OTHER, format!("/mod?blocked={sha}#blocked")));
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let page = fetch(&server, &format!("/mod?blocked={new}"), &admin).await;
    let (top, below) = (page.find(&new).unwrap(), page.find(&old).unwrap());
    assert!(page.contains("Blocked files") && top < below);
}
