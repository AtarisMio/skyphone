//! The managed bridge belongs to one USB control session. Local preview,
//! explicit WDA endpoints and simulators never enter this module.
use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{ensure, Context, Result};
use futures_util::{stream, StreamExt};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::time::{sleep, timeout};

use super::session::{ControlChange, ControlUpdates, ReadyControl};
use super::usbmux::UsbForward;
use super::wda_xcode::{self, Runner};
use super::WdaClient;
use crate::geometry::GeometryTracker;
use crate::skydive::SessionObserver;

const SOURCE: &[u8] = include_bytes!("vendor/WebDriverAgent-9.15.3.tar.gz");

#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("Check USB pairing, Developer Mode and Xcode with iOS support")]
    Setup,
    #[error("Configure Apple Development signing for this iPhone in Xcode")]
    Signing,
    #[error("Set SKYPHONE_WDA_TEAM to one of the available Xcode teams ({0})")]
    Team(String),
    #[error(
        "WebDriverAgent could not start. Unlock the iPhone and check Developer Mode and trust"
    )]
    Launch,
    #[error("Another Skyphone session is controlling this iPhone")]
    Busy,
}

fn choose_team(teams: &[String], preferred: Option<&str>) -> Result<String> {
    match teams {
        [] => Err(SetupError::Signing.into()),
        [only] if preferred.is_none() => Ok(only.clone()),
        _ => teams
            .iter()
            .find(|t| Some(t.as_str()) == preferred)
            .cloned()
            .ok_or_else(|| SetupError::Team(teams.join(", ")).into()),
    }
}

fn claim(dir: &Path) -> Result<File> {
    std::fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(dir)?;
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(dir.join("control.lock"))?;
    // SAFETY: the descriptor belongs to this File. Closing it releases the
    // kernel lock even if the process is interrupted during an Xcode build.
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        let error = std::io::Error::last_os_error();
        if error.kind() == std::io::ErrorKind::WouldBlock {
            return Err(SetupError::Busy.into());
        }
        return Err(error.into());
    }
    Ok(lock)
}

// Only build the sources embedded in the signed desktop/CLI executable.
// Always replace the project under the device lock, keeping a stable source
// path and mtimes for incremental builds. Never run an npm install script.
pub(super) async fn extract_project(cache: &Path) -> Result<PathBuf> {
    tokio::fs::create_dir_all(cache).await?;
    let staging = tempfile::tempdir_in(cache)?;
    let mut tar = Command::new("/usr/bin/tar")
        .args(["-xzf", "-", "-C"])
        .arg(staging.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    tar.stdin.take().unwrap().write_all(SOURCE).await?;
    ensure!(
        tar.wait().await?.success(),
        "Could not unpack WebDriverAgent"
    );
    let project = cache.join("source");
    if project.try_exists()? {
        tokio::fs::remove_dir_all(&project).await?;
    }
    tokio::fs::rename(staging.path(), &project).await?;
    Ok(project)
}

pub(super) fn claim_device(udid: &str) -> Result<(PathBuf, File)> {
    let key = udid.replace('-', "").to_ascii_uppercase();
    ensure!(
        matches!(key.len(), 24 | 40) && key.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid physical iPhone UDID"
    );
    let home = std::env::var_os("HOME").context("Missing macOS home folder")?;
    let cache = PathBuf::from(home)
        .join("Library/Caches/dev.skyphone/wda")
        .join(key);
    let lock = claim(&cache)?;
    Ok((cache, lock))
}

pub(super) async fn signing_team(udid: &str) -> Result<String> {
    let preferred = std::env::var_os("SKYPHONE_WDA_TEAM");
    let teams = wda_xcode::teams(udid, preferred.is_none())
        .await
        .context(SetupError::Signing)?;
    choose_team(&teams, preferred.as_ref().map(|v| v.to_str().unwrap_or("")))
}

pub(super) struct ManagedWda {
    runner: Option<Runner>,
    forward: UsbForward,
    udid: String,
    cache: PathBuf,
    _claim: File,
}

impl ManagedWda {
    pub(super) async fn start(
        udid: &str,
        observer: Option<&dyn SessionObserver>,
    ) -> Result<(Self, WdaClient)> {
        let (cache, lock) = claim_device(udid)?;
        let forward = UsbForward::start(udid).await.context(SetupError::Setup)?;
        let mut manager = Self {
            runner: None,
            forward,
            udid: udid.to_owned(),
            cache,
            _claim: lock,
        };
        let client = manager.connect(observer).await?;
        Ok((manager, client))
    }

    async fn connect(&mut self, observer: Option<&dyn SessionObserver>) -> Result<WdaClient> {
        let client = WdaClient::new(self.forward.url(), None);
        // A separately started XCTest on the selected phone needs no rebuild.
        // It is never stopped by dropping our session.
        if client.is_ready().await {
            return Ok(client);
        }
        if let Some(obs) = observer {
            obs.on_ios_control_progress("status.log.wdaSigning");
        }
        let team = signing_team(&self.udid).await?;
        let cache = self.cache.join(&team).join("9.15.3");
        let project = extract_project(&cache).await.context(SetupError::Setup)?;
        let mut runner =
            wda_xcode::start(&self.udid, &team, &project, &cache, wda_xcode::Mode::Normal)
                .await
                .context(SetupError::Setup)?;
        if let Some(obs) = observer {
            obs.on_ios_control_progress("status.log.wdaStarting");
        }
        timeout(Duration::from_secs(65), async {
            loop {
                runner.try_wait()?;
                if client.is_ready().await {
                    return Ok::<(), anyhow::Error>(());
                }
                sleep(Duration::from_millis(400)).await;
            }
        })
        .await
        .context(SetupError::Launch)?
        .context(SetupError::Launch)?;
        self.runner = Some(runner);
        Ok(client)
    }

    async fn wait_for_loss(&mut self, wda: &WdaClient) {
        let mut missed = false;
        loop {
            sleep(Duration::from_secs(3)).await;
            if self.runner.as_mut().is_some_and(|r| r.try_wait().is_err()) {
                return;
            }
            // One slow XCTest command can delay a health probe on the main thread.
            if wda.is_ready().await {
                missed = false;
            } else if missed {
                return;
            } else {
                missed = true;
            }
        }
    }

    // Poll this stream inside the existing WebRTC loop. Dropping it cancels
    // every pending build/probe and releases the tunnel and device claim.
    fn changes(self, client: WdaClient, geometry: Arc<GeometryTracker>) -> ControlUpdates {
        stream::try_unfold(
            (self, Some(client), geometry),
            |(mut link, current, geometry)| async move {
                if let Some(client) = current {
                    link.wait_for_loss(&client).await;
                    return Ok(Some((ControlChange::Interrupted, (link, None, geometry))));
                }
                // Do not transfer the old XCTest session ID, drag state, or coordinates.
                let owned = link.runner.take().is_some();
                sleep(Duration::from_secs(1)).await;
                link.forward = UsbForward::start(&link.udid)
                    .await
                    .context(SetupError::Setup)?;
                let client = if owned {
                    link.connect(None).await?
                } else {
                    // Never replace a user-owned runner or start signing on its behalf.
                    let wda = WdaClient::new(link.forward.url(), None);
                    timeout(Duration::from_secs(15), async {
                        while !wda.is_ready().await {
                            sleep(Duration::from_secs(1)).await;
                        }
                    })
                    .await
                    .context(SetupError::Launch)?;
                    wda
                };
                let restored = measure(&client, &geometry).await?;
                Ok(Some((
                    ControlChange::Restored(restored),
                    (link, Some(client), geometry),
                )))
            },
        )
        .boxed()
    }
}

async fn measure(wda: &WdaClient, geometry: &GeometryTracker) -> Result<ReadyControl> {
    let epoch = geometry.load().rotation_epoch;
    let screen = wda.screen_metrics().await.context(SetupError::Launch)?;
    Ok(ReadyControl {
        wda: wda.clone(),
        screen,
        epoch,
    })
}

pub(super) async fn prepare(
    udid: &str,
    observer: Option<&dyn SessionObserver>,
    geometry: Arc<GeometryTracker>,
) -> Result<(ReadyControl, ControlUpdates)> {
    let (link, client) = ManagedWda::start(udid, observer).await?;
    let ready = measure(&client, &geometry).await?;
    Ok((ready, link.changes(client, geometry)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_does_not_guess_between_teams() {
        let teams = ["A123456789".to_owned(), "B123456789".to_owned()];
        assert!(choose_team(&[], None).is_err());
        assert_eq!(choose_team(&teams[..1], None).unwrap(), teams[0]);
        assert_eq!(choose_team(&teams, Some(&teams[1])).unwrap(), teams[1]);
        assert!(choose_team(&teams, None).is_err());
        assert!(choose_team(&teams, Some("../other")).is_err());
    }

    #[tokio::test]
    async fn single_owner_and_pristine_embedded_sources() {
        let dir = tempfile::tempdir().unwrap();
        let owner = claim(dir.path()).unwrap();
        assert!(matches!(
            claim(dir.path()).unwrap_err().downcast_ref::<SetupError>(),
            Some(SetupError::Busy)
        ));
        let project = extract_project(dir.path()).await.unwrap();
        let server = project.join("WebDriverAgentLib/Routing/FBWebServer.m");
        std::fs::write(&server, "stale").unwrap();
        extract_project(dir.path()).await.unwrap();
        let server = std::fs::read_to_string(server).unwrap();
        assert!(server.contains(r#"setInterface:@"127.0.0.1""#));
        assert!(!server.contains("[self initScreenshotsBroadcaster]"));
        assert!(!server.contains("Access-Control-Allow-Origin"));
        assert!(
            std::fs::read_to_string(project.join("WebDriverAgent.xcodeproj/project.pbxproj"))
                .unwrap()
                .contains("dev.skyphone.$(DEVELOPMENT_TEAM).WebDriverAgentRunner")
        );
        drop(owner);
        assert!(claim(dir.path()).is_ok());
    }

    #[tokio::test]
    #[ignore = "signs and runs XCTest on the selected, trusted USB iPhone"]
    async fn physical_wda_smoke() -> Result<()> {
        let udid = std::env::var("SKYPHONE_TEST_UDID")?;
        let now = std::time::Instant::now();
        let geometry =
            GeometryTracker::new(crate::geometry::GeometrySnapshot::passthrough(480, 1056));
        let (managed, wda) = ManagedWda::start(&udid, None).await?;
        let initial = measure(&wda, &geometry).await?;
        eprintln!(
            "USB XCTest ready in {:?}, managed={}, points={:?}",
            now.elapsed(),
            managed.runner.is_some(),
            initial.screen.oriented_points()
        );
        ensure!(
            managed.runner.is_some(),
            "Refusing to interrupt an external WDA"
        );
        let mut changes = managed.changes(wda.clone(), geometry);
        let restart = std::time::Instant::now();
        // Shut down only the XCTest test we just launched, without sending a tap.
        let shutdown = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .build()?
            .get(format!("{}/wda/shutdown", wda.base_url))
            .send()
            .await;
        // The HTTP listener may close before the response reaches usbmuxd.
        if let Ok(response) = shutdown {
            response.error_for_status()?;
        }
        let lost = timeout(Duration::from_secs(15), changes.next())
            .await?
            .unwrap()?;
        assert!(matches!(lost, ControlChange::Interrupted));
        let restored = timeout(Duration::from_secs(120), changes.next())
            .await?
            .unwrap()?;
        let ControlChange::Restored(ready) = restored else {
            panic!("missing new XCTest session")
        };
        assert_eq!(
            ready.screen.oriented_points(),
            initial.screen.oriented_points()
        );
        assert!(ready.wda.is_ready().await);
        eprintln!("Recovered from WDA shutdown in {:?}", restart.elapsed());
        drop(changes);
        sleep(Duration::from_millis(150)).await;
        assert!(!ready.wda.is_ready().await);
        Ok(())
    }
}
