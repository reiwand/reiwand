mod common;

use common::{Server, Who, package, start, upload};
use reqwest::Method;

async fn page(server: &Server, path: &str, who: &Who) -> String {
    let reply = server.call(Method::GET, path, who).header("accept-language", "en").send().await.unwrap();
    reply.text().await.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_administration_names_what_to_check_with_the_count_of_the_review_page() {
    let server = start(&[("REIWAND_AUTO_PUBLISH", "never")]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "user").await;
    for id in ["org.example.dawn", "org.example.dusk"] {
        upload(&server, &ana, &package(server.dir.path(), id, "1.0.0")).await;
    }
    let (health, review) = (page(&server, "/admin", &admin).await, page(&server, "/mod", &admin).await);
    assert!(health.contains("To check: the backup") && health.contains("and 2 cases to review</span>"));
    assert!(health.contains("2 cases to review") && review.contains("2 cases to review"));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_administration_lists_every_address_and_shows_the_logs_without_a_reload() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let one = page(&server, "/admin", &admin).await;
    assert!(one.contains("Repository address") && !one.contains("Manage them in Repositories"));
    assert!(one.contains("Audit log") && one.contains("/api/v1/admin/transparency"));
    server.form("/admin/repos", &admin, &[("name", "Night skies")]).await;
    let two = page(&server, "/admin", &admin).await;
    for word in ["Repository addresses", "/r/main/", "/r/night-skies/", "Manage them in Repositories"] {
        assert!(two.contains(word), "{word}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_audit_log_reads_as_sentences_with_names_and_downloads_as_data() {
    let server = start(&[]).await;
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "user").await;
    let (_, users) = server.json(Method::GET, "/api/v1/admin/users", &admin, None).await;
    let id = users["items"].as_array().unwrap().iter().find(|u| u["handle"] == "ana").unwrap()["id"].clone();
    let fields = [("role", "moderator"), ("status", "suspended"), ("quota_gb", "2")];
    server.form(&format!("/admin/people/accounts/{id}"), &admin, &fields).await;
    let english = page(&server, "/admin/audit", &admin).await;
    assert!(english.contains("changed the role of ana to moderator; suspended ana"), "{english}");
    assert!(english.contains("/api/v1/mod/audit") && !english.contains("Some("));
    let reply = server.call(Method::GET, "/admin/audit", &Who::Nobody).send().await.unwrap();
    assert_eq!(reply.headers()["location"], "/login?next=/admin/audit");
    let spanish =
        server.call(Method::GET, "/admin/audit", &admin).header("accept-language", "es").send().await;
    let spanish = spanish.unwrap().text().await.unwrap();
    assert!(spanish.contains("cambió el rol de ana a moderación; suspendió a ana"));
    drop(ana);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_token_takes_its_permissions_from_boxes_named_in_words() {
    let server = start(&[]).await;
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "user").await;
    let own = page(&server, "/account", &admin).await;
    assert!(own.contains("name=\"scope:admin\"") && own.contains("Administer the server"));
    assert!(!own.contains("name=\"scopes\""));
    let hers = page(&server, "/account", &ana).await;
    assert!(hers.contains("name=\"scope:upload\"") && !hers.contains("scope:mod"));
    let fields =
        [("name", "Backup script"), ("scope:catalog:read", "on"), ("scope:admin", "on"), ("days", "30")];
    let made = server.form("/api/v1/me/tokens", &admin, &fields).await;
    assert!(made.status().is_success());
    let (_, list) = server.json(Method::GET, "/api/v1/me/tokens", &admin, None).await;
    assert_eq!(list["items"][0]["scopes"], "catalog:read admin", "{list}");
    let none = server.form("/api/v1/me/tokens", &ana, &[("name", "Empty")]).await;
    assert_eq!(none.status(), reqwest::StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test(flavor = "multi_thread")]
async fn signing_in_without_a_destination_opens_where_each_role_works() {
    let server = start(&[]).await;
    let admin = server.admin().await;
    for (handle, role, place) in
        [("mia", "admin", "/admin"), ("leo", "moderator", "/mod"), ("ana", "user", "/account")]
    {
        server.user(&admin, handle, role).await;
        let fields = [("handle", handle), ("password", "a long enough password")];
        assert_eq!(server.form("/login", &Who::Nobody, &fields).await.headers()["location"], place);
    }
    let fields = [("handle", "mia"), ("password", "a long enough password"), ("next", "/admin/repos")];
    assert_eq!(server.form("/login", &Who::Nobody, &fields).await.headers()["location"], "/admin/repos");
}
