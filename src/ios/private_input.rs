//! Single-use iPhone input over one USB connection. The normal WDA server
//! accepts unrelated commands and its typing path includes text in the XCTest
//! event name. Never reuse it, even when it is already available.
use std::fs::File;
use std::time::Duration;

use anyhow::{ensure, Context, Result};
use rand::{rngs::OsRng, Rng};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::time::{sleep, timeout};

use super::{managed_wda, usbmux, wda_xcode};

const RUNNER: &str = include_str!("native/private_input.m");

/// Keep the device claim until the dedicated runner and connection have gone.
/// No Clone, Debug or serialization of this capability.
pub struct Target {
    app: String,
    link: UnixStream,
    runner: wda_xcode::Runner,
    _project: tempfile::TempDir,
    _claim: File,
}

impl Target {
    /// Resolve exactly the same USB attachment as the preview. Only the app
    /// identifier, never accessibility values, is returned to the native UI.
    pub async fn prepare(udid: &str, usb_id: u32) -> Result<Self> {
        let (cache, claim) = managed_wda::claim_device(udid)?;
        ensure!(
            usbmux::direct(udid, usb_id, 8100).await?.is_none(),
            "Another WDA session is active"
        );
        let team = managed_wda::signing_team(udid).await?;
        let project = tempfile::Builder::new()
            .suffix(".noindex")
            .tempdir_in(cache)?;
        let source = managed_wda::extract_project(project.path()).await?;
        // Pin this one build in both directions. The two independent, random
        // nonces are created before prompting and never include any user input.
        let port: u16 = OsRng.gen_range(49152..=65535);
        let peer: [u8; 16] = OsRng.gen();
        let host: [u8; 16] = OsRng.gen();
        let program = format!(
            "static const unsigned short privatePort={port};\n\
             static const unsigned char runnerNonce[16]={{{}}}, hostNonce[16]={{{}}};\n{RUNNER}",
            literals(&peer),
            literals(&host)
        );
        tokio::fs::write(
            source.join("WebDriverAgentRunner/UITestingUITests.m"),
            program,
        )
        .await?;
        let mut runner = wda_xcode::start(
            udid,
            &team,
            &source,
            project.path(),
            wda_xcode::Mode::PrivateInput,
        )
        .await?;
        // Only wait for the initial listener. No reconnect, fallback or
        // retransmission is permitted once the socket has been established.
        let mut link = timeout(Duration::from_secs(60), async {
            loop {
                runner.try_wait()?;
                if let Some(link) = usbmux::direct(udid, usb_id, port).await? {
                    return Ok::<_, anyhow::Error>(link);
                }
                sleep(Duration::from_millis(350)).await;
            }
        })
        .await??;
        let app = timeout(Duration::from_secs(10), handshake(&mut link, &peer, &host)).await??;
        Ok(Self {
            app,
            link,
            runner,
            _project: project,
            _claim: claim,
        })
    }

    pub fn app(&self) -> &str {
        &self.app
    }

    /// Consumes the target even on uncertain delivery. Never resend a password.
    pub async fn send(mut self, secret: &str) -> Result<()> {
        self.runner.try_wait()?;
        timeout(Duration::from_secs(12), transmit(&mut self.link, secret))
            .await
            .context("Private input timed out")?
    }
}

fn literals(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

async fn handshake(link: &mut UnixStream, peer: &[u8; 16], host: &[u8; 16]) -> Result<String> {
    let mut nonce = [0; 16];
    link.read_exact(&mut nonce).await?;
    ensure!(nonce == *peer, "Unexpected private input runner");
    link.write_all(host).await?;
    let len = link.read_u8().await?;
    let mut bytes = vec![0; usize::from(len)];
    link.read_exact(&mut bytes).await?;
    ensure!(
        bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.')),
        "Unexpected app identifier"
    );
    let app = String::from_utf8(bytes)?;
    ensure!(
        app.contains('.')
            && !app.split('.').any(str::is_empty)
            && (!app.to_ascii_lowercase().starts_with("com.apple.")
                || app.eq_ignore_ascii_case("com.apple.mobilesafari")),
        "App not eligible for private input"
    );
    Ok(app)
}

async fn transmit(link: &mut UnixStream, secret: &str) -> Result<()> {
    ensure!(
        (1..=256).contains(&secret.len())
            && !secret.chars().any(|c| c.is_control()
                || matches!(c, '\u{2028}' | '\u{2029}' | '\u{e000}'..='\u{f8ff}')),
        "Unsupported private input"
    );
    link.write_u16(secret.len() as u16).await?;
    link.write_all(secret.as_bytes()).await?;
    ensure!(
        link.read_u8().await? == 1,
        "Private input was not confirmed"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn peer_and_application_must_be_trusted_before_prompting() {
        let (mut link, mut fake) = UnixStream::pair().unwrap();
        fake.write_all(&[7; 16]).await.unwrap();
        assert!(handshake(&mut link, &[8; 16], &[9; 16]).await.is_err());
        drop(link);
        assert_eq!(fake.read(&mut [0; 1]).await.unwrap(), 0);

        for name in [
            "com.Apple.springboard",
            "com.apple.MobileSafari",
            "com.apple.MobileSafari.evil",
            "com.fake\napp",
            "",
            "a..b",
            "com.example.app",
        ] {
            let (mut link, mut fake) = UnixStream::pair().unwrap();
            fake.write_all(&[7; 16]).await.unwrap();
            fake.write_u8(name.len() as u8).await.unwrap();
            fake.write_all(name.as_bytes()).await.unwrap();
            let result = handshake(&mut link, &[7; 16], &[8; 16]).await;
            assert_eq!(
                result.ok().as_deref(),
                matches!(name, "com.example.app" | "com.apple.MobileSafari").then_some(name)
            );
            let mut reply = vec![];
            drop(link);
            fake.read_to_end(&mut reply).await.unwrap();
            assert_eq!(reply, [8; 16]);
        }
    }

    #[tokio::test]
    async fn rejects_submission_keys_without_writing_and_never_repeats_on_error() {
        let (mut link, mut fake) = UnixStream::pair().unwrap();
        for invalid in [
            "",
            "a\n",
            "b\r",
            "\u{2028}",
            "\u{e007}",
            "\t",
            &"x".repeat(257),
        ] {
            assert!(transmit(&mut link, invalid).await.is_err());
        }
        let canary = "SYNTHETIC-🔐";
        fake.write_u8(0).await.unwrap();
        let error = transmit(&mut link, canary).await.unwrap_err();
        assert!(!format!("{error:?}").contains(canary));
        drop(link);
        assert_eq!(fake.read_u16().await.unwrap() as usize, canary.len());
        let mut payload = vec![];
        fake.read_to_end(&mut payload).await.unwrap();
        assert_eq!(payload, canary.as_bytes());
    }

    #[test]
    fn dedicated_test_does_not_start_webdriver_or_record_input() {
        for forbidden in [
            "FBWebServer",
            "FBTypeText(",
            "NSLog(",
            "FBLogger",
            "UIPasteboard",
        ] {
            assert!(!RUNNER.contains(forbidden));
        }
        for required in [
            "shouldRedact:YES",
            "disableScreenRecordings",
            "disableScreenshots",
            "XCUIElementTypeSecureTextField",
            "isEqualToArray:focus()",
            "INADDR_LOOPBACK",
        ] {
            assert!(RUNNER.contains(required));
        }
    }
}
