mod common;

use common::{Server, Who, package_in_two, start, upload};
use reqwest::{Method, StatusCode};

async fn fetch(server: &Server, path: &str, who: &Who, language: &str) -> (StatusCode, String) {
    let reply = server.call(Method::GET, path, who).header("accept-language", language).send().await;
    let reply = reply.unwrap();
    (reply.status(), reply.text().await.unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_notice_after_a_decision_names_the_wallpaper_in_the_reader_language() {
    let server = start(&[("REIWAND_AUTO_PUBLISH", "never")]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "user").await;
    let file = package_in_two(server.dir.path(), "org.example.orbits", "Orbits", "Órbitas lentas");
    upload(&server, &ana, &file).await;
    let (_, queue) = server.json(Method::GET, "/api/v1/mod/queue", &admin, None).await;
    let case = queue["items"][0]["id"].as_i64().unwrap();
    let call =
        server.call(Method::POST, &format!("/mod/cases/{case}"), &admin).header("accept-language", "es");
    assert_eq!(call.form(&[("decision", "approve")]).send().await.unwrap().status(), StatusCode::SEE_OTHER);
    let (_, spanish) = fetch(&server, &format!("/mod?decided={case}"), &admin, "es").await;
    assert!(spanish.contains("Publicaste «Órbitas lentas»"), "{spanish}");
    let (_, english) = fetch(&server, &format!("/mod?decided={case}"), &admin, "en").await;
    assert!(english.contains("You published “Orbits”"), "{english}");
    let file = package_in_two(server.dir.path(), "org.example.snow", "Snowfall", "Nevada");
    upload(&server, &ana, &file).await;
    let (_, queue) = server.json(Method::GET, "/api/v1/mod/queue", &admin, None).await;
    let case = queue["items"][0]["id"].as_i64().unwrap();
    let reason = [("decision", "reject"), ("statement", "The preview shows another work.")];
    let call =
        server.call(Method::POST, &format!("/mod/cases/{case}"), &admin).header("accept-language", "es");
    assert_eq!(call.form(&reason).send().await.unwrap().status(), StatusCode::SEE_OTHER);
    let (_, spanish) = fetch(&server, &format!("/mod?decided={case}"), &admin, "es").await;
    assert!(spanish.contains("Rechazaste «Nevada»"), "{spanish}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_page_shows_the_menu_of_whoever_reads_it() {
    let server = start(&[]).await;
    reiwand_server::init(&server.cfg, "Example wallpapers", false, false).unwrap();
    let admin = server.admin().await;
    let (status, visitor) = fetch(&server, "/nowhere", &Who::Nobody, "es").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(visitor.contains("Esta página no existe"));
    assert!(visitor.contains("href=\"/login\"") && visitor.contains(">Explorar repositorios<"));
    let (status, signed) = fetch(&server, "/nowhere", &admin, "es").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(signed.contains("href=\"/account\"") && !signed.contains("href=\"/login\""), "{signed}");
}
