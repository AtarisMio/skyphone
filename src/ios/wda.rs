use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use base64::Engine;
use serde_json::{json, Value};
use tokio::sync::{Mutex, OnceCell};

use super::discovery::{default_wda_mjpeg_url, default_wda_url};
use super::geometry::{IosOrientation, IosScreenGeometry};
use crate::skydive::PreviewKey;

#[derive(Debug, thiserror::Error)]
#[error("WDA error (invalid session id): {0}")]
struct InvalidSession(String);

/// Live HTTP client for a running WebDriverAgent (`WebDriverAgentRunner`) instance.
#[derive(Debug, Clone)]
pub struct WdaClient {
    pub base_url: String,
    pub mjpeg_url: String,
    http: Arc<OnceCell<reqwest::Client>>,
    session_id: Arc<Mutex<Option<String>>>,
    fps: u32,
    scaling_percent: u32,
}

impl WdaClient {
    pub fn new(base_url: impl Into<String>, mjpeg_url: Option<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_owned();
        let mjpeg_url = mjpeg_url
            .map(|s| s.trim_end_matches('/').to_owned())
            .unwrap_or_else(|| default_wda_mjpeg_url(&base_url));
        Self {
            base_url,
            mjpeg_url,
            http: Arc::new(OnceCell::new()),
            session_id: Arc::new(Mutex::new(None)),
            fps: 15,
            scaling_percent: 40,
        }
    }

    pub fn from_env() -> Self {
        Self::new(default_wda_url(), None)
    }

    async fn http(&self) -> Result<&reqwest::Client> {
        self.http
            .get_or_try_init(|| async {
                // Never proxy device traffic or replay a touch on a redirect or transport error.
                reqwest::Client::builder()
                    .no_proxy()
                    .redirect(reqwest::redirect::Policy::none())
                    .retry(reqwest::retry::never())
                    .connect_timeout(Duration::from_secs(10))
                    .timeout(Duration::from_secs(60))
                    .user_agent(concat!("skyphone/", env!("CARGO_PKG_VERSION")))
                    .build()
                    .context("failed to build WDA HTTP client")
            })
            .await
    }

    pub fn with_session_id(self, id: impl Into<String>) -> Self {
        let id = id.into();
        if !id.is_empty() {
            if let Ok(mut guard) = self.session_id.try_lock() {
                *guard = Some(id);
            }
        }
        self
    }

    pub fn with_video_tuning(mut self, fps: u32, scaling_percent: u32) -> Self {
        self.fps = fps.clamp(1, 30);
        self.scaling_percent = scaling_percent.clamp(10, 100);
        self
    }

    pub async fn status(&self) -> Result<Value> {
        let client = self.http().await?;
        let resp = client
            .get(format!("{}/status", self.base_url))
            .timeout(Duration::from_secs(3))
            .send()
            .await
            .with_context(|| {
                format!(
                    "WebDriverAgent unreachable at {} (start WebDriverAgentRunner or set SKYPHONE_WDA_URL)",
                    self.base_url
                )
            })?;
        let v: Value = resp.json().await?;
        Ok(v.get("value").cloned().unwrap_or(v))
    }

    pub async fn is_ready(&self) -> bool {
        self.status()
            .await
            .ok()
            .and_then(|v| v.get("ready").and_then(|r| r.as_bool()))
            .unwrap_or(false)
    }

    /// Reuse the session until WDA explicitly rejects its ID.
    pub async fn ensure_session(&self) -> Result<String> {
        let mut guard = self.session_id.lock().await;
        if let Some(existing) = &*guard {
            return Ok(existing.clone());
        }
        let client = self.http().await?;
        let resp = client
            .post(format!("{}/session", self.base_url))
            .timeout(Duration::from_secs(20))
            .json(&json!({"capabilities": {"alwaysMatch": {}}}))
            .send()
            .await
            .context("failed to create WebDriverAgent session")?;
        let v = Self::decode_wda_response(resp).await?;
        let sid = v
            .pointer("/value/sessionId")
            .or_else(|| v.get("sessionId"))
            .and_then(|s| s.as_str())
            .filter(|id| !id.is_empty())
            .ok_or_else(|| anyhow::anyhow!("WDA /session response missing sessionId: {v}"))?
            .to_owned();
        let settings = client
            .post(format!("{}/session/{sid}/appium/settings", self.base_url))
            .timeout(Duration::from_secs(5))
            .json(&json!({
                "settings": {
                    "waitForIdleTimeout": 0,
                    "animationCoolOffTimeout": 0,
                    "mjpegServerFramerate": self.fps,
                    "mjpegScalingFactor": self.scaling_percent as f64,
                    "mjpegServerScreenshotQuality": 60,
                    "maxTypingFrequency": 60
                }
            }))
            .send()
            .await
            .context("failed to configure WebDriverAgent session")?;
        Self::decode_wda_response(settings).await?;
        *guard = Some(sid.clone());
        Ok(sid)
    }

    async fn decode_wda_response(resp: reqwest::Response) -> Result<Value> {
        let status = resp.status();
        let v: Value = resp
            .json()
            .await
            .with_context(|| format!("WDA returned non-JSON HTTP {status}"))?;
        if v.pointer("/value/error").and_then(Value::as_str) == Some("invalid session id") {
            let message = v
                .pointer("/value/message")
                .and_then(Value::as_str)
                .unwrap_or_default();
            return Err(InvalidSession(message.to_owned()).into());
        }
        if !status.is_success() {
            let msg = v
                .pointer("/value/message")
                .or_else(|| v.pointer("/value/error"))
                .and_then(|s| s.as_str())
                .unwrap_or("unknown WDA error");
            anyhow::bail!("WDA HTTP {status}: {msg}");
        }
        if let Some(err) = v.pointer("/value/error").and_then(|e| e.as_str()) {
            let msg = v
                .pointer("/value/message")
                .and_then(|s| s.as_str())
                .unwrap_or(err);
            anyhow::bail!("WDA error ({err}): {msg}");
        }
        Ok(v)
    }

    async fn session_get(&self, path: &str) -> Result<Value> {
        self.session_request(path, None, true).await
    }

    async fn session_post(&self, path: &str, body: &Value) -> Result<Value> {
        self.session_request(path, Some(body), true).await
    }

    /// Never replay the user's gesture or device button in a replacement XCTest session.
    pub(super) async fn preview_actions(&self, actions: Value) -> Result<()> {
        self.session_request("/actions", Some(&actions), false)
            .await?;
        Ok(())
    }

    pub(super) async fn preview_key(&self, key: PreviewKey, is_simulator: bool) -> Result<()> {
        let (path, body) = match key {
            PreviewKey::Home => ("/wda/pressButton", json!({"name":"home"})),
            PreviewKey::VolumeUp if !is_simulator => {
                ("/wda/pressButton", json!({"name":"volumeUp"}))
            }
            PreviewKey::VolumeDown if !is_simulator => {
                ("/wda/pressButton", json!({"name":"volumeDown"}))
            }
            // WDA's lock endpoint is idempotent. Never toggle or unlock the screen.
            PreviewKey::Lock => ("/wda/lock", json!({})),
            _ => anyhow::bail!("Unsupported iOS preview key"),
        };
        self.session_request(path, Some(&body), false).await?;
        Ok(())
    }

    async fn session_request(
        &self,
        path: &str,
        body: Option<&Value>,
        mut retry_invalid: bool,
    ) -> Result<Value> {
        let client = self.http().await?;
        loop {
            let sid = self.ensure_session().await?;
            let url = format!("{}/session/{sid}{path}", self.base_url);
            let request = match body {
                Some(body) => client.post(url).timeout(Duration::from_secs(30)).json(body),
                None => client.get(url).timeout(Duration::from_secs(15)),
            };
            let response = request.send().await?;
            match Self::decode_wda_response(response).await {
                Err(err) if err.is::<InvalidSession>() => {
                    // Another request may have replaced this session while ours was in flight.
                    let mut cached = self.session_id.lock().await;
                    if cached.as_deref() == Some(sid.as_str()) {
                        *cached = None;
                    }
                    if !retry_invalid {
                        return Err(err);
                    }
                    retry_invalid = false;
                }
                result => return result,
            }
        }
    }

    /// WDA reports UIKit points in the current orientation. We store portrait pixels.
    pub async fn screen_metrics(&self) -> Result<IosScreenGeometry> {
        let screen = self.session_get("/wda/screen").await?;
        let scale = screen
            .pointer("/value/scale")
            .and_then(Value::as_f64)
            .filter(|s| *s >= 1.0)
            .context("WDA /wda/screen missing or invalid scale")?;
        let window;
        let size = match screen.pointer("/value/screenSize") {
            Some(size) => size,
            // WDA versions before appium/WebDriverAgent#881 only return scale and statusBarSize.
            None => {
                window = self.session_get("/window/size").await?;
                &window["value"]
            }
        };
        let pixels = |axis: &str| -> Result<u32> {
            let points = size
                .get(axis)
                .and_then(Value::as_f64)
                .with_context(|| format!("WDA missing screen {axis}"))?;
            let px = (points * scale).round();
            anyhow::ensure!(
                points >= 1.0 && px <= u32::MAX as f64,
                "Invalid WDA screen {axis}: {points} at scale {scale}"
            );
            Ok(px as u32)
        };
        let (w, h) = (pixels("width")?, pixels("height")?);
        let raw = self.session_get("/orientation").await?;
        let orientation = raw["value"]
            .as_str()
            .and_then(IosOrientation::parse_wda)
            .with_context(|| format!("Invalid WDA /orientation response: {raw}"))?;
        Ok(IosScreenGeometry::new(
            w.min(h),
            w.max(h),
            scale,
            orientation,
        ))
    }

    /// Captures a PNG screenshot from WDA `/screenshot`.
    pub async fn screenshot_png(&self) -> Result<Vec<u8>> {
        let v = self.session_get("/screenshot").await?;
        let b64 = v
            .get("value")
            .and_then(|x| x.as_str())
            .ok_or_else(|| anyhow::anyhow!("WDA /screenshot missing base64 value"))?;
        Ok(base64::engine::general_purpose::STANDARD.decode(b64)?)
    }

    /// Submits a WebDriver W3C Actions payload to `/session/:id/actions`.
    pub async fn perform_actions(&self, actions: Value) -> Result<()> {
        self.session_post("/actions", &actions).await?;
        Ok(())
    }

    /// Types UTF-8 text via `/session/:id/wda/keys` (array of single-character strings).
    pub async fn send_keys(&self, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let values: Vec<String> = text.chars().map(|c| c.to_string()).collect();
        self.session_post("/wda/keys", &json!({"value": values}))
            .await?;
        Ok(())
    }

    /// Returns to SpringBoard via sessionless `POST /wda/homescreen`.
    pub async fn homescreen(&self) -> Result<()> {
        let client = self.http().await?;
        let resp = client
            .post(format!("{}/wda/homescreen", self.base_url))
            .timeout(Duration::from_secs(10))
            .json(&json!({}))
            .send()
            .await?;
        Self::decode_wda_response(resp).await?;
        Ok(())
    }

    pub async fn press_button(&self, name: &str) -> Result<()> {
        self.session_post("/wda/pressButton", &json!({"name": name}))
            .await?;
        Ok(())
    }

    pub async fn launch_app(&self, bundle_id: &str) -> Result<()> {
        self.session_post("/wda/apps/activate", &json!({"bundleId": bundle_id}))
            .await?;
        Ok(())
    }

    /// Returns the foreground app's bundle identifier via `/session/:id/wda/activeAppInfo`.
    pub async fn active_bundle_id(&self) -> Result<String> {
        let v = self.session_get("/wda/activeAppInfo").await?;
        v.pointer("/value/bundleId")
            .and_then(|s| s.as_str())
            .map(str::to_owned)
            .ok_or_else(|| anyhow::anyhow!("WDA activeAppInfo missing bundleId: {v}"))
    }

    pub async fn set_clipboard(&self, text: &str) -> Result<()> {
        let content = base64::engine::general_purpose::STANDARD.encode(text);
        self.session_post(
            "/wda/setPasteboard",
            &json!({"content": content, "contentType": "plaintext"}),
        )
        .await?;
        Ok(())
    }

    pub async fn get_clipboard(&self) -> Result<Option<String>> {
        let v = self
            .session_post("/wda/getPasteboard", &json!({"contentType": "plaintext"}))
            .await?;
        let Some(b64) = v.get("value").and_then(|x| x.as_str()) else {
            return Ok(None);
        };
        if b64.is_empty() {
            return Ok(None);
        }
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64)?;
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }

    /// Opens the multipart/x-mixed-replace MJPEG stream (default port 9100).
    pub async fn open_mjpeg_stream(
        &self,
    ) -> Result<impl futures_util::Stream<Item = reqwest::Result<bytes::Bytes>>> {
        use futures_util::StreamExt;
        let _ = self.ensure_session().await?;
        let client = self.http().await?;
        let resp = client
            .get(&self.mjpeg_url)
            .timeout(Duration::from_secs(3600))
            .send()
            .await
            .with_context(|| format!("failed to connect WDA MJPEG stream at {}", self.mjpeg_url))?;
        if !resp.status().is_success() {
            anyhow::bail!("WDA MJPEG stream HTTP {}", resp.status());
        }
        Ok(resp.bytes_stream().boxed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Bytes;
    use axum::http::{Method, StatusCode, Uri};
    use axum::{Json, Router};

    async fn mock_wda(
        respond: fn(&str) -> (StatusCode, Value),
    ) -> (WdaClient, Arc<Mutex<Vec<String>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let log = calls.clone();
        let app = Router::new().fallback(move |method: Method, uri: Uri, _: Bytes| {
            let log = log.clone();
            async move {
                let path = uri.path();
                log.lock().await.push(format!("{method} {path}"));
                let (status, value) = match path {
                    "/session" => (StatusCode::OK, json!({"sessionId": "new"})),
                    "/session/new/appium/settings" => (StatusCode::OK, json!({})),
                    "/session/new/wda/activeAppInfo" => {
                        (StatusCode::OK, json!({"bundleId": "test"}))
                    }
                    _ => respond(path),
                };
                (status, Json(json!({"value": value})))
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (WdaClient::new(url, None).with_session_id("old"), calls)
    }

    #[tokio::test]
    async fn landscape_screen_is_in_points_and_already_oriented() {
        let (wda, calls) = mock_wda(|path| match path {
            "/session/old/wda/screen" => (
                StatusCode::OK,
                json!({
                    "scale": 3, "screenSize": {"width": 852, "height": 393},
                    "statusBarSize": {"width": 0, "height": 0}, "displayId": 1,
                }),
            ),
            "/session/old/orientation" => (StatusCode::OK, json!("LANDSCAPE")),
            _ => (StatusCode::NOT_FOUND, Value::Null),
        })
        .await;
        let screen = wda.screen_metrics().await.unwrap();
        assert!(screen.orientation.is_landscape());
        assert_eq!((screen.physical_w, screen.physical_h), (1179, 2556));
        assert_eq!(screen.oriented_points(), (852.0, 393.0));
        assert_eq!(calls.lock().await.len(), 2);
    }

    #[tokio::test]
    async fn legacy_screen_uses_window_size_in_points() {
        let (wda, calls) = mock_wda(|path| match path {
            "/session/old/wda/screen" => (
                StatusCode::OK,
                json!({
                    "scale": 2, "statusBarSize": {"width": 375, "height": 20},
                }),
            ),
            "/session/old/window/size" => (StatusCode::OK, json!({"width": 375, "height": 667})),
            "/session/old/orientation" => (StatusCode::OK, json!("PORTRAIT")),
            _ => (StatusCode::NOT_FOUND, Value::Null),
        })
        .await;
        assert_eq!(
            wda.screen_metrics().await.unwrap(),
            IosScreenGeometry::portrait(750, 1334, 2.0)
        );
        assert_eq!(
            *calls.lock().await,
            [
                "GET /session/old/wda/screen",
                "GET /session/old/window/size",
                "GET /session/old/orientation",
            ]
        );
    }

    #[tokio::test]
    async fn invalid_screen_data_never_uses_guessed_coordinates() {
        let (wda, _) = mock_wda(|_| {
            (
                StatusCode::OK,
                json!({"screenSize": {"width": 390, "height": 844}}),
            )
        })
        .await;
        assert!(wda
            .screen_metrics()
            .await
            .unwrap_err()
            .to_string()
            .contains("scale"));
        let (wda, _) = mock_wda(|_| {
            (
                StatusCode::OK,
                json!({"scale": 3, "screenSize": {"width": 0, "height": 844}}),
            )
        })
        .await;
        assert!(wda
            .screen_metrics()
            .await
            .unwrap_err()
            .to_string()
            .contains("width"));
        let (wda, _) = mock_wda(|path| match path {
            "/session/old/wda/screen" => (
                StatusCode::OK,
                json!({"scale": 3, "screenSize": {"width": 390, "height": 844}}),
            ),
            _ => (StatusCode::OK, json!("UNKNOWN")),
        })
        .await;
        assert!(wda
            .screen_metrics()
            .await
            .unwrap_err()
            .to_string()
            .contains("orientation"));
    }

    #[tokio::test]
    async fn cached_action_sends_only_one_request() {
        let (wda, calls) = mock_wda(|_| (StatusCode::OK, Value::Null)).await;
        wda.perform_actions(json!({"actions": []})).await.unwrap();
        assert_eq!(*calls.lock().await, ["POST /session/old/actions"]);
    }

    #[tokio::test]
    async fn preview_input_does_not_restart_an_expired_session_or_replay() {
        for (key, path) in [
            (None, "actions"),
            (Some(PreviewKey::Home), "wda/pressButton"),
            (Some(PreviewKey::Lock), "wda/lock"),
        ] {
            let (wda, calls) =
                mock_wda(|_| (StatusCode::NOT_FOUND, json!({"error":"invalid session id"}))).await;
            let result = match key {
                None => {
                    wda.preview_actions(super::super::build_wda_tap_actions(123, 456))
                        .await
                }
                Some(key) => wda.preview_key(key, false).await,
            };
            assert!(result.unwrap_err().is::<InvalidSession>());
            assert_eq!(*calls.lock().await, [format!("POST /session/old/{path}")]);
        }
    }

    #[tokio::test]
    async fn only_exposed_xctest_buttons_reach_wda() {
        let (wda, calls) = mock_wda(|_| (StatusCode::OK, Value::Null)).await;
        for key in [PreviewKey::Back, PreviewKey::Recents, PreviewKey::Power] {
            assert!(wda.preview_key(key, false).await.is_err());
        }
        for key in [PreviewKey::VolumeUp, PreviewKey::VolumeDown] {
            assert!(wda.preview_key(key, true).await.is_err());
        }
        wda.preview_key(PreviewKey::Home, true).await.unwrap();
        wda.preview_key(PreviewKey::Lock, true).await.unwrap();
        assert_eq!(
            *calls.lock().await,
            [
                "POST /session/old/wda/pressButton",
                "POST /session/old/wda/lock"
            ]
        );
    }

    #[tokio::test]
    async fn invalid_session_recreates_once_and_updates_clones() {
        let (wda, calls) = mock_wda(|path| match path {
            "/session/old/actions" => (
                StatusCode::NOT_FOUND,
                json!({"error": "invalid session id"}),
            ),
            _ => (StatusCode::OK, Value::Null),
        })
        .await;
        let observer = wda.clone();
        wda.perform_actions(json!({"actions": []})).await.unwrap();
        assert_eq!(observer.active_bundle_id().await.unwrap(), "test");
        assert_eq!(
            *calls.lock().await,
            [
                "POST /session/old/actions",
                "POST /session",
                "POST /session/new/appium/settings",
                "POST /session/new/actions",
                "GET /session/new/wda/activeAppInfo",
            ]
        );
    }

    #[tokio::test]
    async fn repeated_invalid_session_stops_after_one_retry() {
        let (wda, calls) = mock_wda(|_| {
            (
                StatusCode::NOT_FOUND,
                json!({"error": "invalid session id"}),
            )
        })
        .await;
        let error = wda.send_keys("abc").await.unwrap_err();
        assert!(error.is::<InvalidSession>());
        assert_eq!(
            *calls.lock().await,
            [
                "POST /session/old/wda/keys",
                "POST /session",
                "POST /session/new/appium/settings",
                "POST /session/new/wda/keys",
            ]
        );
    }

    #[tokio::test]
    async fn ambiguous_action_failure_is_never_replayed() {
        let (wda, calls) = mock_wda(|_| {
            (
                StatusCode::GATEWAY_TIMEOUT,
                json!({"error": "timeout", "message": "invalid session id"}),
            )
        })
        .await;
        assert!(wda.perform_actions(json!({"actions": []})).await.is_err());
        assert_eq!(*calls.lock().await, ["POST /session/old/actions"]);
    }
}
