use std::collections::HashMap;
use std::time::Duration;

use skyphone::adb::Adb;

use crate::state::{short_device_name, DeviceSummary};

pub const POLL_INTERVAL: Duration = Duration::from_secs(2);

/// Polls online ADB devices (Android phones & emulators) and, on macOS, iOS simulators/iPhones.
/// Per-device Android properties are cached so steady-state polling only runs `adb devices -l`.
#[derive(Default)]
pub struct DevicePoller {
    android_cache: HashMap<String, DeviceSummary>,
}

impl DevicePoller {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn poll(&mut self) -> Vec<DeviceSummary> {
        let mut out = self.poll_android().await;
        #[cfg(target_os = "macos")]
        {
            out.extend(poll_ios().await);
        }
        out
    }

    async fn poll_android(&mut self) -> Vec<DeviceSummary> {
        let Ok(adb) = Adb::discover(None) else {
            self.android_cache.clear();
            return Vec::new();
        };
        let Ok(serials) = adb.online_serials().await else {
            return Vec::new();
        };
        self.android_cache.retain(|k, _| serials.contains(k));
        let mut out = Vec::with_capacity(serials.len());
        for serial in serials {
            if let Some(cached) = self.android_cache.get(&serial) {
                out.push(cached.clone());
                continue;
            }
            if let Ok(info) = adb.device_info(&serial, 1056).await {
                let name = if info.model.trim().is_empty() || info.model == "unknown" {
                    serial.clone()
                } else {
                    info.model.clone()
                };
                let conn = if serial.contains(':') {
                    "Wireless"
                } else if serial.starts_with("emulator-") {
                    "Emulator"
                } else {
                    "USB"
                };
                let summary = DeviceSummary {
                    id: serial.clone(),
                    platform: "android".to_owned(),
                    name: short_device_name(&name),
                    detail: format!("Android {} · {conn}", info.android_version),
                    is_simulator: serial.starts_with("emulator-") || serial.contains(':'),
                    width: info.stream_width,
                    height: info.stream_height,
                };
                self.android_cache.insert(serial, summary.clone());
                out.push(summary);
            }
        }
        out
    }
}

#[cfg(target_os = "macos")]
async fn poll_ios() -> Vec<DeviceSummary> {
    let devices = tokio::time::timeout(
        Duration::from_secs(6),
        skyphone::ios::discover_all_devices(),
    )
    .await
    .unwrap_or_default();
    devices
        .into_iter()
        .map(|d| {
            let (w, h) = d.stream_size(1056);
            let name = if d.is_simulator || d.name.trim().is_empty() {
                d.model.clone()
            } else {
                d.name.clone()
            };
            DeviceSummary {
                id: d.udid,
                platform: "ios".to_owned(),
                name: short_device_name(&name),
                detail: format!("iOS {} · {}", d.ios_version, d.connection),
                is_simulator: d.is_simulator,
                width: w,
                height: h,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poller_starts_empty() {
        let poller = DevicePoller::new();
        assert!(poller.android_cache.is_empty());
    }
}
