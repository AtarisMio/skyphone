use std::collections::HashMap;
use std::time::Duration;

use skyphone::adb::Adb;
use skyphone::reconnect::ConnectionKind;

use crate::state::{short_device_name, DeviceSummary};

pub const POLL_INTERVAL: Duration = Duration::from_secs(2);

#[cfg(target_os = "macos")]
fn parse_lock_state(output: &[u8]) -> serde_json::Result<bool> {
    #[derive(serde::Deserialize)]
    struct Response {
        result: LockState,
    }
    #[derive(serde::Deserialize)]
    struct LockState {
        #[serde(rename = "passcodeRequired")]
        passcode_required: bool,
    }
    Ok(serde_json::from_slice::<Response>(output)?
        .result
        .passcode_required)
}

#[cfg(target_os = "macos")]
pub async fn iphone_locked(udid: &str) -> anyhow::Result<bool> {
    let output = tokio::time::timeout(
        Duration::from_secs(4),
        tokio::process::Command::new("/usr/bin/xcrun")
            .args([
                "devicectl",
                "device",
                "info",
                "lockState",
                "--device",
                udid,
                "--json-output",
                "-",
            ])
            .kill_on_drop(true)
            .stdin(std::process::Stdio::null())
            .output(),
    )
    .await??;
    anyhow::ensure!(
        output.status.success(),
        "devicectl lockState exited with {}",
        output.status
    );
    Ok(parse_lock_state(&output.stdout)?)
}

/// Polls online ADB devices (Android phones & emulators) and, on macOS, iOS simulators/iPhones.
/// Per-device Android properties are cached so steady-state polling only runs `adb devices -l`.
#[derive(Default)]
pub struct DevicePoller {
    android_cache: HashMap<String, DeviceSummary>,
    #[cfg(target_os = "macos")]
    ios_cache: Vec<DeviceSummary>,
    #[cfg(target_os = "macos")]
    known_phones: HashMap<String, DeviceSummary>,
}

impl DevicePoller {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn poll(&mut self) -> Vec<DeviceSummary> {
        let android = self.poll_android().await;
        #[cfg(target_os = "macos")]
        {
            let mut devices = android;
            self.ios_cache = poll_ios(&self.ios_cache, &mut self.known_phones).await;
            devices.extend(self.ios_cache.iter().cloned());
            devices
        }
        #[cfg(not(target_os = "macos"))]
        android
    }

    async fn poll_android(&mut self) -> Vec<DeviceSummary> {
        let Ok(adb) = Adb::discover(None) else {
            self.android_cache.clear();
            return Vec::new();
        };
        let Ok(raw_list) = adb.output(&["devices", "-l"]).await else {
            // A failed query is not evidence of an unplug/replug.
            return self.android_cache.values().cloned().collect();
        };
        let rows = parse_adb_rows(&raw_list);
        let serials: Vec<String> = rows
            .iter()
            .filter(|(_, state)| state == "device")
            .map(|(serial, _)| serial.clone())
            .collect();
        self.android_cache.retain(|k, _| serials.contains(k));
        let mut out = Vec::with_capacity(rows.len());
        for serial in &serials {
            if let Some(cached) = self.android_cache.get(serial) {
                out.push(cached.clone());
                continue;
            }
            if let Ok(info) = adb.device_info(serial, 1056).await {
                let name = if info.model.trim().is_empty() || info.model == "unknown" {
                    serial.clone()
                } else {
                    info.model.clone()
                };
                let conn = android_connection(serial);
                let summary = DeviceSummary {
                    id: serial.clone(),
                    usb_id: None,
                    platform: "android".to_owned(),
                    name: short_device_name(&name),
                    detail: String::new(),
                    os_version: Some(info.android_version),
                    is_simulator: conn != "usb",
                    width: info.stream_width,
                    height: info.stream_height,
                    status: "online".to_owned(),
                    connection: conn.to_owned(),
                };
                self.android_cache.insert(serial.clone(), summary.clone());
                out.push(summary);
            }
        }
        for (serial, state) in rows {
            if state == "device" {
                continue;
            }
            let conn = android_connection(&serial);
            out.push(DeviceSummary {
                id: serial,
                usb_id: None,
                platform: "android".to_owned(),
                name: String::new(),
                detail: String::new(),
                os_version: None,
                is_simulator: conn != "usb",
                width: 0,
                height: 0,
                status: state,
                connection: conn.to_owned(),
            });
        }
        out
    }
}

pub fn android_connection(serial: &str) -> &'static str {
    if serial.starts_with("emulator-") {
        "emulator"
    } else if ConnectionKind::from_serial(serial) == ConnectionKind::Wireless {
        "wireless"
    } else {
        "usb"
    }
}

pub fn parse_adb_rows(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("List of devices"))
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let serial = cols.next()?;
            let state = cols.next()?;
            Some((serial.to_owned(), state.to_owned()))
        })
        .collect()
}

#[cfg(target_os = "macos")]
async fn poll_ios(
    previous: &[DeviceSummary],
    known: &mut HashMap<String, DeviceSummary>,
) -> Vec<DeviceSummary> {
    let discovery = tokio::time::timeout(
        Duration::from_secs(6),
        skyphone::ios::discover_all_devices(),
    );
    if std::env::var_os("SKYPHONE_WDA_URL").is_some_and(|url| !url.is_empty()) {
        return match discovery.await {
            Ok(devices) => summarize_ios(devices),
            Err(_) => previous.to_vec(),
        };
    }
    let (devices, usb) = tokio::join!(discovery, skyphone::ios::usb_devices());
    let fresh = devices
        .map(summarize_ios)
        .unwrap_or_else(|_| previous.to_vec());
    if let Err(err) = &usb {
        tracing::warn!("USB device query failed; keeping last iPhone list: {err}");
    }
    match_usb_devices(known, previous, fresh, usb.ok())
}

#[cfg(target_os = "macos")]
fn summarize_ios(devices: Vec<skyphone::ios::IosDevice>) -> Vec<DeviceSummary> {
    devices
        .into_iter()
        .map(|d| {
            let (w, h) = d.stream_size(1056);
            let name = if d.is_simulator || d.name.trim().is_empty() {
                d.model.clone()
            } else {
                d.name.clone()
            };
            let connection = if d.is_simulator {
                "simulator"
            } else if d.connection.eq_ignore_ascii_case("usb")
                || d.connection.eq_ignore_ascii_case("wired")
            {
                "usb"
            } else {
                "wireless"
            };
            DeviceSummary {
                id: d.udid,
                usb_id: None,
                platform: "ios".to_owned(),
                name: short_device_name(&name),
                detail: String::new(),
                os_version: Some(d.ios_version),
                is_simulator: d.is_simulator,
                width: w,
                height: h,
                status: "online".to_owned(),
                connection: connection.to_owned(),
            }
        })
        .collect()
}

/// devicectl retains previously paired phones. Only usbmuxd can confirm that
/// the cable is still attached. A failed query must not count as a detach.
#[cfg(target_os = "macos")]
fn match_usb_devices(
    known: &mut HashMap<String, DeviceSummary>,
    previous: &[DeviceSummary],
    fresh: Vec<DeviceSummary>,
    usb: Option<Vec<skyphone::ios::UsbDevice>>,
) -> Vec<DeviceSummary> {
    let (mut devices, phones): (Vec<_>, Vec<_>) = fresh.into_iter().partition(|d| d.is_simulator);
    if let Some(attached) = usb {
        for cable in attached {
            if let Some(phone) = phones
                .iter()
                .find(|d| skyphone::ios::same_udid(&d.id, &cable.udid))
            {
                // Metadata can take several polls to catch up after a replug.
                // Remember only previously confirmed phones, never availability.
                known.insert(
                    cable.udid.clone(),
                    DeviceSummary {
                        id: cable.udid.clone(),
                        connection: "usb".to_owned(),
                        ..phone.clone()
                    },
                );
            }
            if let Some(phone) = known.get(&cable.udid) {
                devices.push(DeviceSummary {
                    usb_id: Some(cable.id),
                    ..phone.clone()
                });
            }
        }
    } else {
        devices.extend(previous.iter().filter(|d| !d.is_simulator).cloned());
    }
    devices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn a_phone_can_be_locked_after_its_first_unlock() {
        assert!(parse_lock_state(
            br#"{"result":{"passcodeRequired":true,"unlockedSinceBoot":true}}"#
        )
        .unwrap());
        assert!(!parse_lock_state(br#"{"result":{"passcodeRequired":false}}"#).unwrap());
        assert!(parse_lock_state(br#"{"result":{"unlockedSinceBoot":true}}"#).is_err());
        assert!(parse_lock_state(br#"{"result":{"passcodeRequired":"false"}}"#).is_err());
    }

    #[test]
    fn poller_starts_empty() {
        let poller = DevicePoller::new();
        assert!(poller.android_cache.is_empty());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn only_confirmed_usb_ids_count_as_physical_phones() {
        let phone = DeviceSummary {
            id: "00008110-00aabbccddeeff00".into(),
            name: "iPhone".into(),
            ..DeviceSummary::default()
        };
        let simulator = DeviceSummary {
            id: "sim".into(),
            is_simulator: true,
            ..DeviceSummary::default()
        };
        let stale = DeviceSummary {
            id: "paired".into(),
            ..phone.clone()
        };
        let serial = "0000811000AABBCCDDEEFF00";
        let attached = |id| {
            Some(vec![skyphone::ios::UsbDevice {
                udid: serial.into(),
                id,
            }])
        };
        let mut known = HashMap::new();
        let current = match_usb_devices(
            &mut known,
            &[],
            vec![stale, simulator.clone(), phone.clone()],
            attached(3),
        );
        assert_eq!(current.len(), 2);
        assert_eq!(current[0], simulator);
        assert_eq!(&current[1].id, serial);
        assert_eq!(current[1].name, phone.name);
        assert_eq!(current[1].connection, "usb");
        assert_eq!(current[1].usb_id, Some(3));

        // Lost metadata is harmless while the cable exists. A failed USB
        // query also preserves the last known phone, unlike a valid empty list.
        let fresh = vec![simulator.clone()];
        let mut observed = current.clone();
        for observed_cable in [attached(3), None, None] {
            observed = match_usb_devices(&mut known, &observed, fresh.clone(), observed_cable);
            assert_eq!(observed, current);
        }
        let unplugged = match_usb_devices(
            &mut known,
            &current,
            vec![simulator.clone(), phone],
            Some(vec![]),
        );
        assert_eq!(unplugged, vec![simulator]);
        let replugged = match_usb_devices(&mut known, &unplugged, fresh, attached(5));
        assert_eq!(replugged[1].id, serial);
        assert_eq!(replugged[1].usb_id, Some(5));
    }

    #[test]
    fn parses_unauthorized_and_offline_adb_rows() {
        let out = "List of devices attached\nR58M123 device usb:1 product:foo\nR58M124 unauthorized usb:2\nemulator-5554 offline\n\n";
        assert_eq!(
            parse_adb_rows(out),
            vec![
                ("R58M123".to_owned(), "device".to_owned()),
                ("R58M124".to_owned(), "unauthorized".to_owned()),
                ("emulator-5554".to_owned(), "offline".to_owned()),
            ]
        );
        assert_eq!(android_connection("emulator-5554"), "emulator");
        assert_eq!(android_connection("192.168.1.8:5555"), "wireless");
        assert_eq!(
            android_connection("adb-test-xyz._adb-tls-connect._tcp"),
            "wireless"
        );
        assert_eq!(android_connection("R58M123"), "usb");
    }
}
