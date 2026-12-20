use serde::Deserialize;
use serde_json::{json, Value};
use thiserror::Error;

use crate::auth::AuthCredentials;

pub const DEFAULT_SD_URL: &str = "https://chatgpt.com/realtime/sd";
pub const SKYDIVE_USER_AGENT: &str = "Skydive/1.0 (macOS) SkydiveEvents/1";
pub const OAI_CLIENT_VERSION: &str = "26.1212.21740";

#[derive(Debug, Clone, Deserialize)]
pub struct HandshakeResponse {
    pub session: HandshakeSession,
    pub transport: HandshakeTransport,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HandshakeSession {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HandshakeTransport {
    pub sdp: String,
}

#[derive(Debug, Error)]
pub enum SkydiveError {
    #[error(
        "Skydive access denied (HTTP 403 forbidden). ChatGPT Plus plans currently return 403; \
         a plan with Skydive computer-use access (e.g. Pro / ProMax) is required. Server said: {0}"
    )]
    Forbidden(String),
    #[error(
        "Skydive authentication failed (HTTP 401). Run `skyphone login` to refresh your session."
    )]
    Unauthorized,
    #[error("Skydive handshake failed with HTTP {status}: {body}")]
    Http { status: u16, body: String },
    #[error("Skydive handshake transport error: {0}")]
    Transport(#[from] anyhow::Error),
}

pub fn build_handshake_body(offer_sdp: &str, platform: &str, reasoning_effort: &str) -> Value {
    build_handshake_body_with_model(offer_sdp, platform, reasoning_effort, None)
}

pub fn build_handshake_body_with_model(
    offer_sdp: &str,
    platform: &str,
    reasoning_effort: &str,
    model: Option<&str>,
) -> Value {
    let platform = if platform == "windows" {
        "windows"
    } else {
        "macos"
    };
    let mut session = json!({
        "type": "skydive",
        "computer": {
            "platform": platform,
            "reasoning_effort": reasoning_effort,
            "drawing": {"supported": []},
            "previews": [],
            "timing": {"client_action_freshness": 1}
        }
    });
    if let Some(slug) = model.map(str::trim).filter(|s| !s.is_empty()) {
        session["model"] = Value::String(slug.to_owned());
    }
    json!({
        "session": session,
        "transport": {
            "type": "webrtc",
            "sdp": offer_sdp
        }
    })
}

pub async fn create_session(
    client: &reqwest::Client,
    sd_url: &str,
    creds: &AuthCredentials,
    offer_sdp: &str,
    platform: &str,
    reasoning_effort: &str,
) -> Result<HandshakeResponse, SkydiveError> {
    create_session_with_model(
        client,
        sd_url,
        creds,
        offer_sdp,
        platform,
        reasoning_effort,
        None,
    )
    .await
}

pub async fn create_session_with_model(
    client: &reqwest::Client,
    sd_url: &str,
    creds: &AuthCredentials,
    offer_sdp: &str,
    platform: &str,
    reasoning_effort: &str,
    model: Option<&str>,
) -> Result<HandshakeResponse, SkydiveError> {
    let body = build_handshake_body_with_model(offer_sdp, platform, reasoning_effort, model);
    let resp = client
        .post(sd_url)
        .header("Authorization", format!("Bearer {}", creds.access_token))
        .header("ChatGPT-Account-ID", &creds.account_id)
        .header("User-Agent", SKYDIVE_USER_AGENT)
        .header("OAI-Client-Version", OAI_CLIENT_VERSION)
        .header("X-Skydive-Preview", "1")
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| SkydiveError::Transport(anyhow::anyhow!(e)))?;

    let status = resp.status();
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| SkydiveError::Transport(anyhow::anyhow!(e)))?;
    if status.as_u16() == 403 {
        let text = String::from_utf8_lossy(&bytes);
        let brief = if text.trim().is_empty() {
            "forbidden".to_owned()
        } else {
            text.chars().take(300).collect()
        };
        return Err(SkydiveError::Forbidden(brief));
    }
    if status.as_u16() == 401 {
        return Err(SkydiveError::Unauthorized);
    }
    if status.as_u16() != 201 {
        return Err(SkydiveError::Http {
            status: status.as_u16(),
            body: String::from_utf8_lossy(&bytes).chars().take(500).collect(),
        });
    }
    serde_json::from_slice::<HandshakeResponse>(&bytes)
        .map_err(|e| SkydiveError::Transport(anyhow::anyhow!("invalid 201 handshake JSON: {e}")))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn handshake_body_matches_verified_protocol() {
        let body = build_handshake_body("v=0\r\n", "macos", "low");
        assert_eq!(
            body,
            json!({
                "session": {
                    "type": "skydive",
                    "computer": {
                        "platform": "macos",
                        "reasoning_effort": "low",
                        "drawing": {"supported": []},
                        "previews": [],
                        "timing": {"client_action_freshness": 1}
                    }
                },
                "transport": {"type": "webrtc", "sdp": "v=0\r\n"}
            })
        );
        let win = build_handshake_body("v=0\r\n", "windows", "medium");
        assert_eq!(win["session"]["computer"]["platform"], "windows");
        let android_coerced = build_handshake_body("v=0\r\n", "android", "low");
        assert_eq!(android_coerced["session"]["computer"]["platform"], "macos");
    }

    #[test]
    fn handshake_body_includes_speed_or_explicit_model_slug() {
        let fast = build_handshake_body_with_model("v=0\r\n", "macos", "low", Some("sd-fast"));
        assert_eq!(fast["session"]["model"], "sd-fast");
        let ultra =
            build_handshake_body_with_model("v=0\r\n", "macos", "low", Some("sd-ultrafast"));
        assert_eq!(ultra["session"]["model"], "sd-ultrafast");
        let custom =
            build_handshake_body_with_model("v=0\r\n", "macos", "low", Some("custom-model-v1"));
        assert_eq!(custom["session"]["model"], "custom-model-v1");
        let blank = build_handshake_body_with_model("v=0\r\n", "macos", "low", Some("  "));
        assert!(blank["session"].get("model").is_none());
    }

    #[test]
    fn forbidden_error_explains_plan_requirement() {
        let err = SkydiveError::Forbidden("forbidden".to_owned()).to_string();
        assert!(err.contains("403"));
        assert!(err.contains("Plus"));
        assert!(err.contains("Pro"));
    }
}
