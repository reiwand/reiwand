use crate::lang::t;
use crate::ui::{Tone, notice};
use axum::extract::Request;
use axum::http::HeaderValue;
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use maud::{Markup, html};

const NAME: &str = "said";

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub good: bool,
    pub field: String,
    pub text: String,
}

tokio::task_local! {
    static SAID: Option<Said>;
}

impl Said {
    pub fn cookie(&self) -> HeaderValue {
        let packed = serde_json::json!([self.good, self.field, self.text]).to_string();
        let value = URL_SAFE_NO_PAD.encode(packed);
        HeaderValue::from_str(&format!("{NAME}={value}; Path=/; Max-Age=120; HttpOnly; SameSite=Lax"))
            .unwrap_or(HeaderValue::from_static("said=; Path=/; Max-Age=0"))
    }

    fn read(header: &str) -> Option<Said> {
        let value = header.split(';').map(str::trim).find_map(|c| c.strip_prefix("said="))?;
        let bytes = URL_SAFE_NO_PAD.decode(value).ok()?;
        let (good, field, text): (bool, String, String) = serde_json::from_slice(&bytes).ok()?;
        let field = field.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(40).collect();
        let text = text.chars().take(400).collect();
        Some(Said { good, field, text })
    }
}

pub async fn carry(req: Request, next: Next) -> Response {
    let said =
        req.headers().get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).find_map(Said::read);
    let had = said.is_some();
    let mut response = SAID.scope(said, next.run(req)).await;
    let page =
        response.headers().get(header::CONTENT_TYPE).is_some_and(|v| v.as_bytes().starts_with(b"text/html"));
    if had && page {
        let gone = HeaderValue::from_static("said=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax");
        response.headers_mut().append(header::SET_COOKIE, gone);
    }
    response
}

pub fn shown() -> Markup {
    let Some(said) = SAID.try_with(Clone::clone).ok().flatten() else { return html! {} };
    let (tone, title) = if said.good { (Tone::Good, t("Done")) } else { (Tone::Bad, t("It did not work")) };
    html! {
        div.said data-field=[(!said.field.is_empty()).then_some(said.field.as_str())] role=(if said.good { "status" } else { "alert" }) {
            (notice(tone, title, html! { p { (said.text) } }, None))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Said;

    #[test]
    fn a_notice_survives_its_cookie() {
        let said = Said { good: false, field: "name".into(), text: "Pon un nombre de 1 a 64 letras.".into() };
        let cookie = said.cookie();
        let value = cookie.to_str().unwrap().split(';').next().unwrap();
        assert_eq!(Said::read(&format!("other=1; {value}")), Some(said));
        assert_eq!(Said::read("said=not-base64!"), None);
    }
}
