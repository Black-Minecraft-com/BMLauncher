use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use super::{cancel_signal, client_id, form_encode, http, minecraft_session, AccountDto, MsaTokens, Trouble, SCOPE, TOKEN_URL};
use crate::launcher::account_store;

const DEVICE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";
const SWITCHED_OFF: &str = "Вход по коду пока не работает. Войди через браузер.";
const EXPIRED: &str = "Код устарел. Получи новый.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub code: String,
    pub url: String,
    pub expires_in: u64,
}

struct Request {
    ticket: Ticket,
    secret: String,
    pause: Duration,
}

enum Answer {
    Wait,
    Slower,
    In(MsaTokens),
    No(String),
}

fn microsoft_page(url: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(url) else { return false };
    let host = url.host_str().unwrap_or_default();
    url.scheme() == "https" && ["microsoft.com", "microsoftonline.com", "live.com"].iter().any(|s| host == *s || host.ends_with(&format!(".{s}")))
}

fn refusal(body: &Value) -> String {
    match body["error"].as_str().unwrap_or_default() {
        "invalid_client" | "unauthorized_client" => SWITCHED_OFF.into(),
        "authorization_declined" | "access_denied" => "Вход отменён.".into(),
        "expired_token" | "code_expired" | "bad_verification_code" => EXPIRED.into(),
        other => format!("Microsoft: {}", body["error_description"].as_str().unwrap_or(if other.is_empty() { "неизвестная ошибка" } else { other })),
    }
}

fn request_from(body: &Value) -> Result<Request, String> {
    if body["error"].is_string() {
        return Err(refusal(body));
    }
    let text = |key: &str| body[key].as_str().filter(|s| !s.is_empty()).map(str::to_string);
    let url = text("verification_uri").filter(|u| microsoft_page(u)).ok_or("Microsoft не дал страницу для кода")?;
    Ok(Request {
        ticket: Ticket { code: text("user_code").ok_or("Microsoft не выдал код")?, url, expires_in: body["expires_in"].as_u64().unwrap_or(900).min(3600) },
        secret: text("device_code").ok_or("Microsoft не выдал код")?,
        pause: Duration::from_secs(body["interval"].as_u64().unwrap_or(5).clamp(1, 60)),
    })
}

fn answer_from(body: &Value) -> Answer {
    if let Some(access) = body["access_token"].as_str() {
        return Answer::In(MsaTokens { access: access.to_string(), refresh: body["refresh_token"].as_str().unwrap_or_default().to_string() });
    }
    match body["error"].as_str() {
        Some("authorization_pending" | "temporarily_unavailable") => Answer::Wait,
        Some("slow_down") => Answer::Slower,
        _ => Answer::No(refusal(body)),
    }
}

async fn post(client: &reqwest::Client, url: &str, form: String) -> Result<Value, Trouble> {
    let lost = |e: reqwest::Error| Trouble::Lost(format!("Microsoft недоступен: {e}"));
    let resp = client.post(url).header("Content-Type", "application/x-www-form-urlencoded").body(form).send().await.map_err(lost)?;
    if resp.status().is_server_error() {
        return Err(Trouble::Lost(format!("Microsoft недоступен: {}", resp.status())));
    }
    resp.json().await.map_err(lost)
}

async fn wait_for_player(client: &reqwest::Client, client_id: &str, request: &Request) -> Result<MsaTokens, String> {
    let deadline = Instant::now() + Duration::from_secs(request.ticket.expires_in);
    let mut pause = request.pause;
    while Instant::now() < deadline {
        tokio::time::sleep(pause).await;
        let form = form_encode(&[("client_id", client_id), ("grant_type", GRANT), ("device_code", &request.secret)]);
        match post(client, TOKEN_URL, form).await {
            Err(Trouble::Lost(_)) => {}
            Err(refused) => return Err(refused.into()),
            Ok(body) => match answer_from(&body) {
                Answer::Wait => {}
                Answer::Slower => pause += Duration::from_secs(5),
                Answer::In(tokens) => return Ok(tokens),
                Answer::No(text) => return Err(text),
            },
        }
    }
    Err(EXPIRED.into())
}

pub async fn login(show: impl Fn(&Ticket)) -> Result<AccountDto, String> {
    let cancelled = cancel_signal().notified();
    let sign_in = async {
        let client_id = client_id()?;
        let client = http()?;
        let body = post(&client, DEVICE_URL, form_encode(&[("client_id", &client_id), ("scope", SCOPE)])).await?;
        let request = request_from(&body)?;
        show(&request.ticket);
        let tokens = wait_for_player(&client, &client_id, &request).await?;
        Ok::<_, String>(minecraft_session(&client, &tokens, &client_id).await?)
    };
    let account = tokio::select! {
        done = sign_in => done?,
        _ = cancelled => return Err("Вход отменён.".into()),
    };
    let dto = AccountDto::from(&account);
    account_store::upsert(account)?;
    Ok(dto)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_code_comes_with_a_microsoft_page_only() {
        let body = |url: &str| json!({ "user_code": "ABCD1234", "device_code": "secret", "verification_uri": url, "expires_in": 900, "interval": 5 });
        let request = request_from(&body("https://www.microsoft.com/link")).ok().unwrap();
        assert_eq!(request.ticket, Ticket { code: "ABCD1234".into(), url: "https://www.microsoft.com/link".into(), expires_in: 900 });
        assert!(!serde_json::to_string(&request.ticket).unwrap().contains("secret"));
        assert!(request_from(&body("https://login.live.com/oauth20_remoteconnect.srf")).is_ok());
        for bad in ["http://www.microsoft.com/link", "https://microsoft.com.evil.ru/link", "https://notmicrosoft.com/link", ""] {
            assert!(request_from(&body(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_switched_off_app_sends_the_player_to_the_browser() {
        assert_eq!(request_from(&json!({ "error": "invalid_client", "error_description": "AADSTS70002" })).err().unwrap(), SWITCHED_OFF);
    }

    #[test]
    fn every_answer_is_understood() {
        assert!(matches!(answer_from(&json!({ "error": "authorization_pending" })), Answer::Wait));
        assert!(matches!(answer_from(&json!({ "error": "slow_down" })), Answer::Slower));
        assert!(matches!(answer_from(&json!({ "error": "expired_token" })), Answer::No(t) if t == EXPIRED));
        assert!(matches!(answer_from(&json!({ "error": "authorization_declined" })), Answer::No(t) if t == "Вход отменён."));
        assert!(matches!(answer_from(&json!({ "access_token": "a", "refresh_token": "r" })), Answer::In(t) if t.access == "a" && t.refresh == "r"));
        assert!(matches!(answer_from(&json!({})), Answer::No(_)));
    }
}
