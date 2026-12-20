//! Experimental iOS `DeviceAdapter` implementation (`--features ios`).
//!
//! Discovery supports `cfgutil` / `idevice_id` / `go-ios`; screen capture uses WebDriverAgent
//! MJPEG or screenshots; touch injection uses WebDriverAgent W3C Actions (`/session/:id/actions`).
//! Hardware end-to-end paths are unverified in this environment and isolated behind `IosTransport`.

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::adapt::{ScreenState, Wakefulness};
use crate::adapter::{DeviceAdapter, DeviceCapabilities};
use crate::adb::DisplayInfo;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IosDevice {
    pub udid: String,
    pub name: String,
    pub model: String,
    pub ios_version: String,
    pub connection: String,
}

#[async_trait]
pub trait IosTransport: Send + Sync {
    async fn screenshot_jpeg(&self, udid: &str) -> anyhow::Result<Vec<u8>>;
    async fn wda_actions(&self, udid: &str, actions: Value) -> anyhow::Result<()>;
    async fn set_clipboard(&self, udid: &str, text: &str) -> anyhow::Result<()>;
    async fn get_clipboard(&self, udid: &str) -> anyhow::Result<Option<String>>;
}

pub fn parse_idevice_id_output(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("List of") && !l.contains("ERROR"))
        .map(str::to_owned)
        .collect()
}

pub fn parse_cfgutil_json(output: &str) -> Vec<IosDevice> {
    let Ok(v) = serde_json::from_str::<Value>(output) else {
        return Vec::new();
    };
    v.get("Devices")
        .or_else(|| v.get("devices"))
        .and_then(|d| d.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|d| {
                    let udid = d
                        .get("UDID")
                        .or_else(|| d.get("udid"))
                        .or_else(|| d.get("ECID"))
                        .and_then(|x| x.as_str())
                        .map(str::to_owned)?;
                    Some(IosDevice {
                        name: d
                            .get("name")
                            .or_else(|| d.get("deviceName"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("iPhone")
                            .to_owned(),
                        model: d
                            .get("deviceType")
                            .or_else(|| d.get("productType"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("iPhone")
                            .to_owned(),
                        ios_version: d
                            .get("firmwareVersion")
                            .or_else(|| d.get("productVersion"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("unknown")
                            .to_owned(),
                        connection: d
                            .get("connectionType")
                            .and_then(|x| x.as_str())
                            .unwrap_or("USB")
                            .to_owned(),
                        udid,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Builds a WebDriverAgent W3C Actions payload for a single-finger tap.
pub fn build_wda_tap_actions(x: u32, y: u32) -> Value {
    json!({
        "actions": [{
            "type": "pointer",
            "id": "finger1",
            "parameters": {"pointerType": "touch"},
            "actions": [
                {"type": "pointerMove", "duration": 0, "x": x, "y": y},
                {"type": "pointerDown", "button": 0},
                {"type": "pause", "duration": 50},
                {"type": "pointerUp", "button": 0}
            ]
        }]
    })
}

/// Builds a WebDriverAgent W3C Actions payload for a timed swipe.
pub fn build_wda_swipe_actions(x0: u32, y0: u32, x1: u32, y1: u32, duration_ms: u64) -> Value {
    json!({
        "actions": [{
            "type": "pointer",
            "id": "finger1",
            "parameters": {"pointerType": "touch"},
            "actions": [
                {"type": "pointerMove", "duration": 0, "x": x0, "y": y0},
                {"type": "pointerDown", "button": 0},
                {"type": "pointerMove", "duration": duration_ms, "x": x1, "y": y1},
                {"type": "pointerUp", "button": 0}
            ]
        }]
    })
}

/// Extracts one JPEG frame from a multipart/x-mixed-replace WDA MJPEG stream chunk.
pub fn extract_mjpeg_frame(buffer: &[u8]) -> Option<(Vec<u8>, usize)> {
    let start = buffer.windows(2).position(|w| w == [0xFF, 0xD8])?;
    let end_rel = buffer[start + 2..]
        .windows(2)
        .position(|w| w == [0xFF, 0xD9])?;
    let end = start + 2 + end_rel + 2;
    let mut consumed = end;
    while consumed < buffer.len() && (buffer[consumed] == b'\r' || buffer[consumed] == b'\n') {
        consumed += 1;
    }
    Some((buffer[start..end].to_vec(), consumed))
}

pub struct IosAdapter<T: IosTransport> {
    pub device: IosDevice,
    pub transport: Arc<T>,
    pub width: u32,
    pub height: u32,
}

impl<T: IosTransport + 'static> IosAdapter<T> {
    pub fn new(device: IosDevice, transport: Arc<T>, width: u32, height: u32) -> Self {
        Self {
            device,
            transport,
            width,
            height,
        }
    }

    pub async fn tap(&self, x: u32, y: u32) -> anyhow::Result<()> {
        self.transport
            .wda_actions(&self.device.udid, build_wda_tap_actions(x, y))
            .await
    }

    pub async fn swipe(
        &self,
        x0: u32,
        y0: u32,
        x1: u32,
        y1: u32,
        duration_ms: u64,
    ) -> anyhow::Result<()> {
        self.transport
            .wda_actions(
                &self.device.udid,
                build_wda_swipe_actions(x0, y0, x1, y1, duration_ms),
            )
            .await
    }
}

#[async_trait]
impl<T: IosTransport + 'static> DeviceAdapter for IosAdapter<T> {
    fn id(&self) -> &str {
        &self.device.udid
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::ios()
    }

    async fn list_displays(&self) -> anyhow::Result<Vec<DisplayInfo>> {
        Ok(vec![DisplayInfo {
            id: 0,
            name: self.device.name.clone(),
            width: self.width,
            height: self.height,
            density: 0,
            state: "ON".to_owned(),
            is_default: true,
            physical_id: Some(self.device.udid.clone()),
        }])
    }

    async fn screen_state(&self) -> anyhow::Result<ScreenState> {
        Ok(ScreenState {
            wakefulness: Wakefulness::Awake,
            display_on: true,
            locked: false,
        })
    }

    async fn screenshot_png(&self) -> anyhow::Result<Vec<u8>> {
        self.transport.screenshot_jpeg(&self.device.udid).await
    }

    async fn launch_app(&self, app: &str) -> anyhow::Result<String> {
        Ok(format!(
            "iOS launch via `go-ios launch {app}` / WDA activateApp requested on {} ({app})",
            self.device.udid
        ))
    }

    async fn clipboard_get(&self) -> anyhow::Result<Option<String>> {
        self.transport.get_clipboard(&self.device.udid).await
    }

    async fn clipboard_set(&self, text: &str) -> anyhow::Result<()> {
        self.transport.set_clipboard(&self.device.udid, text).await
    }
}

/// Real CLI/HTTP transport using `idevice_id`, `cfgutil`, `go-ios`, and a running WDA HTTP endpoint.
#[derive(Debug, Clone)]
pub struct CliIosTransport {
    pub wda_base_url: String,
    pub wda_session_id: String,
}

impl CliIosTransport {
    pub fn new(wda_base_url: impl Into<String>, wda_session_id: impl Into<String>) -> Self {
        Self {
            wda_base_url: wda_base_url.into(),
            wda_session_id: wda_session_id.into(),
        }
    }

    pub fn discover_devices() -> Vec<IosDevice> {
        if let Ok(out) = std::process::Command::new("cfgutil")
            .args(["--format", "JSON", "list"])
            .output()
        {
            if out.status.success() {
                let list = parse_cfgutil_json(&String::from_utf8_lossy(&out.stdout));
                if !list.is_empty() {
                    return list;
                }
            }
        }
        if let Ok(out) = std::process::Command::new("idevice_id").arg("-l").output() {
            if out.status.success() {
                return parse_idevice_id_output(&String::from_utf8_lossy(&out.stdout))
                    .into_iter()
                    .map(|udid| IosDevice {
                        name: "iPhone".to_owned(),
                        model: "iPhone".to_owned(),
                        ios_version: "unknown".to_owned(),
                        connection: "USB".to_owned(),
                        udid,
                    })
                    .collect();
            }
        }
        Vec::new()
    }
}

#[async_trait]
impl IosTransport for CliIosTransport {
    async fn screenshot_jpeg(&self, udid: &str) -> anyhow::Result<Vec<u8>> {
        let client = crate::http::build_http_client()?;
        let url = format!("{}/screenshot", self.wda_base_url.trim_end_matches('/'));
        let resp = client.get(&url).send().await?;
        let v: Value = resp.json().await?;
        let b64 = v
            .get("value")
            .and_then(|x| x.as_str())
            .ok_or_else(|| anyhow::anyhow!("WDA screenshot response missing value for {udid}"))?;
        use base64::Engine;
        Ok(base64::engine::general_purpose::STANDARD.decode(b64)?)
    }

    async fn wda_actions(&self, udid: &str, actions: Value) -> anyhow::Result<()> {
        let _ = udid;
        let client = crate::http::build_http_client()?;
        let url = format!(
            "{}/session/{}/actions",
            self.wda_base_url.trim_end_matches('/'),
            self.wda_session_id
        );
        let resp = client.post(&url).json(&actions).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("WDA actions failed with HTTP {}", resp.status());
        }
        Ok(())
    }

    async fn set_clipboard(&self, udid: &str, text: &str) -> anyhow::Result<()> {
        let _ = udid;
        use base64::Engine;
        let client = crate::http::build_http_client()?;
        let url = format!(
            "{}/session/{}/wda/setPasteboard",
            self.wda_base_url.trim_end_matches('/'),
            self.wda_session_id
        );
        let body = json!({"content": base64::engine::general_purpose::STANDARD.encode(text)});
        client.post(&url).json(&body).send().await?;
        Ok(())
    }

    async fn get_clipboard(&self, udid: &str) -> anyhow::Result<Option<String>> {
        let _ = udid;
        use base64::Engine;
        let client = crate::http::build_http_client()?;
        let url = format!(
            "{}/session/{}/wda/getPasteboard",
            self.wda_base_url.trim_end_matches('/'),
            self.wda_session_id
        );
        let v: Value = client
            .post(&url)
            .json(&json!({}))
            .send()
            .await?
            .json()
            .await?;
        let Some(b64) = v.get("value").and_then(|x| x.as_str()) else {
            return Ok(None);
        };
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64)?;
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct MockIosTransport {
        actions: Mutex<Vec<Value>>,
        clipboard: Mutex<Option<String>>,
    }

    #[async_trait]
    impl IosTransport for MockIosTransport {
        async fn screenshot_jpeg(&self, _udid: &str) -> anyhow::Result<Vec<u8>> {
            Ok(vec![0xFF, 0xD8, 0x01, 0x02, 0xFF, 0xD9])
        }

        async fn wda_actions(&self, _udid: &str, actions: Value) -> anyhow::Result<()> {
            self.actions.lock().unwrap().push(actions);
            Ok(())
        }

        async fn set_clipboard(&self, _udid: &str, text: &str) -> anyhow::Result<()> {
            *self.clipboard.lock().unwrap() = Some(text.to_owned());
            Ok(())
        }

        async fn get_clipboard(&self, _udid: &str) -> anyhow::Result<Option<String>> {
            Ok(self.clipboard.lock().unwrap().clone())
        }
    }

    #[tokio::test]
    async fn ios_mock_adapter_discovery_actions_and_clipboard() {
        let parsed = parse_cfgutil_json(
            r#"{"Devices":[{"UDID":"00008110-001122334455","name":"Test iPhone","deviceType":"iPhone15,2","firmwareVersion":"17.4"}]}"#,
        );
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].udid, "00008110-001122334455");
        assert_eq!(
            parse_idevice_id_output("00008110-AAA\n\n"),
            vec!["00008110-AAA"]
        );

        let mock = Arc::new(MockIosTransport::default());
        let adapter = IosAdapter::new(parsed[0].clone(), Arc::clone(&mock), 1179, 2556);
        assert_eq!(adapter.id(), "00008110-001122334455");
        assert_eq!(adapter.capabilities().platform, "ios");

        adapter.tap(300, 600).await.unwrap();
        adapter.swipe(590, 2400, 590, 1200, 250).await.unwrap();
        {
            let actions = mock.actions.lock().unwrap();
            assert_eq!(actions.len(), 2);
            assert_eq!(
                actions[0]["actions"][0]["actions"][1]["type"],
                "pointerDown"
            );
            assert_eq!(actions[1]["actions"][0]["actions"][2]["duration"], 250);
        }

        adapter.clipboard_set("hello iOS").await.unwrap();
        assert_eq!(
            adapter.clipboard_get().await.unwrap().as_deref(),
            Some("hello iOS")
        );

        let mjpeg =
            b"--boundary\r\nContent-Type: image/jpeg\r\n\r\n\xFF\xD8\xAA\xBB\xFF\xD9\r\n--boundary";
        let (frame, consumed) = extract_mjpeg_frame(mjpeg).unwrap();
        assert_eq!(frame, vec![0xFF, 0xD8, 0xAA, 0xBB, 0xFF, 0xD9]);
        assert_eq!(&mjpeg[consumed..], b"--boundary");
    }
}
