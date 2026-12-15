mod common;

use common::{Who, start};
use reqwest::{Method, StatusCode};
use serde_json::json;

async fn page(server: &common::Server, path: &str, who: &Who) -> (StatusCode, String) {
    let call = server.call(Method::GET, path, who).header("accept-language", "es");
    let response = call.send().await.unwrap();
    (response.status(), response.text().await.unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_signed_in_account_without_the_role_is_told_and_stays_signed_in() {
    let server = start(&[]).await;
    let admin = server.admin().await;
    let ana = server.user(&admin, "ana", "user").await;
    let (status, html) = page(&server, "/login?next=/admin/people", &ana).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(html.contains("Esta parte es de administración") && html.contains("Entraste como ana"), "{html}");
    assert!(!html.contains("name=\"password\""), "no sign-in form: {html}");
    let (_, html) = page(&server, "/login?next=/mod", &ana).await;
    assert!(html.contains("Esta parte es de moderación"), "{html}");
    let (status, html) = page(&server, "/login?next=/admin", &Who::Nobody).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("name=\"password\""), "{html}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_up_link_says_at_once_when_its_invitation_no_longer_works() {
    let server = start(&[]).await;
    let admin = server.admin().await;
    let invite = || async {
        let (_, made) =
            server.json(Method::POST, "/api/v1/admin/invites", &admin, Some(json!({"role": "user"}))).await;
        made["code"].as_str().unwrap().to_string()
    };
    let (good, used, old) = (invite().await, invite().await, invite().await);
    let body = json!({"handle": "bea", "password": "a long enough password", "invite": used});
    assert_eq!(
        server.json(Method::POST, "/api/v1/auth/register", &Who::Nobody, Some(body)).await.0,
        StatusCode::CREATED
    );
    let db = rusqlite::Connection::open(server.dir.path().join("data/db/reiwand.sqlite")).unwrap();
    db.execute(
        "UPDATE invites SET expires_at = 86400000 WHERE uses_left = 1 AND id = (SELECT MAX(id) FROM invites)",
        [],
    )
    .unwrap();
    let (_, html) = page(&server, &format!("/register?invite={good}"), &Who::Nobody).await;
    assert!(html.contains("name=\"password\"") && !html.contains("ya no sirve"), "{html}");
    let (_, html) = page(&server, &format!("/register?invite={used}"), &Who::Nobody).await;
    assert!(html.contains("Esta invitación ya se usó") && !html.contains("name=\"password\""), "{html}");
    let (_, html) = page(&server, &format!("/register?invite={old}"), &Who::Nobody).await;
    assert!(html.contains("Esta invitación venció el 2 de enero"), "{html}");
    let (_, html) = page(&server, "/register?invite=nothing-like-this", &Who::Nobody).await;
    assert!(html.contains("Esta invitación venció o el enlace no está completo"), "{html}");
}
