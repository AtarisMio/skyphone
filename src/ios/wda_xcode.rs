//! Local signing and supervision for the physical iPhone XCTest runner.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{bail, ensure, Context, Result};
use roxmltree::{Document, Node};
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};
use tokio::time::timeout;

// Metadata stays in memory. Do not include certificate subjects or device
// identifiers in diagnostics, even when a system tool fails.
async fn metadata(cmd: &mut Command, input: &str) -> Result<String> {
    let mut child = cmd
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let output = timeout(Duration::from_secs(10), async {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .await?;
        child.wait_with_output().await
    })
    .await
    .context("Timed out reading local Xcode signing information")??;
    ensure!(
        output.status.success(),
        "{} could not read local signing information ({})",
        cmd.as_std().get_program().to_string_lossy(),
        output.status
    );
    Ok(String::from_utf8(output.stdout)?)
}

fn development_team(subject: &str, valid: &BTreeSet<&str>) -> Option<String> {
    // The suffix in the identity's common name is a person ID. The Team ID
    // is the certificate subject's organizational unit (OU).
    let fingerprint = subject
        .lines()
        .find_map(|s| s.strip_prefix("SHA1 Fingerprint="))?;
    if !valid.contains(fingerprint.replace(':', "").as_str()) {
        return None;
    }
    subject
        .lines()
        .find_map(|s| s.trim().strip_prefix("OU="))
        .filter(|s| {
            s.len() == 10
                && s.bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
        .map(str::to_owned)
}

fn field<'a>(dict: Node<'a, 'a>, key: &str) -> Option<Node<'a, 'a>> {
    dict.children()
        .find(|k| k.has_tag_name("key") && k.text() == Some(key))?
        .next_sibling_element()
}

// A stale profile, or one containing only a colleague's signing certificate,
// must not silently choose a team on a Mac with multiple developer accounts.
fn matching_profile(
    xml: &str,
    udid: &str,
    now: &str,
    identities: &BTreeMap<String, Vec<String>>,
) -> Option<String> {
    // The CMS payload is an XML plist. Skip Apple's DOCTYPE (no DTD handling).
    let doc = Document::parse(&xml[xml.find("<plist")?..]).ok()?;
    let dict = doc.root_element().first_element_child()?;
    let expiration = field(dict, "ExpirationDate")?.text()?;
    let devices = field(dict, "ProvisionedDevices")?;
    let entitlements = field(dict, "Entitlements")?;
    if expiration.len() != now.len()
        || expiration <= now
        || !devices
            .children()
            .any(|d| d.text().is_some_and(|v| v.eq_ignore_ascii_case(udid)))
        || !field(entitlements, "get-task-allow")?.has_tag_name("true")
    {
        return None;
    }
    let team = field(dict, "TeamIdentifier")?
        .first_element_child()?
        .text()?;
    let certs = identities.get(team)?;
    let pattern = field(entitlements, "application-identifier")?
        .text()?
        .split_once('.')?
        .1;
    let runner = format!("dev.skyphone.{team}.WebDriverAgentRunner.xctrunner");
    if pattern != runner
        && !pattern
            .strip_suffix('*')
            .is_some_and(|prefix| runner.starts_with(prefix))
    {
        return None;
    }
    field(dict, "DeveloperCertificates")?
        .children()
        .filter(|n| n.has_tag_name("data"))
        .filter_map(|n| n.text())
        .any(|s| certs.contains(&s.split_whitespace().collect::<String>()))
        .then(|| team.to_owned())
}

pub(super) async fn teams(udid: &str, automatic: bool) -> Result<Vec<String>> {
    let list = metadata(
        Command::new("/usr/bin/security").args(["find-identity", "-v", "-p", "codesigning"]),
        "",
    )
    .await?;
    let valid: BTreeSet<_> = list
        .lines()
        .filter_map(|s| {
            s.split_once(" \"Apple Development:")?
                .0
                .split_whitespace()
                .last()
        })
        .collect();
    if valid.is_empty() {
        return Ok(Vec::new());
    }
    let pems = metadata(
        Command::new("/usr/bin/security").args([
            "find-certificate",
            "-a",
            "-c",
            "Apple Development:",
            "-p",
        ]),
        "",
    )
    .await?;
    let mut identities: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for pem in pems.split_inclusive("-----END CERTIFICATE-----") {
        let Some((_, encoded)) = pem.split_once("-----BEGIN CERTIFICATE-----") else {
            continue;
        };
        let subject = metadata(
            Command::new("/usr/bin/openssl").args([
                "x509",
                "-noout",
                "-subject",
                "-nameopt",
                "sep_multiline",
                "-sha1",
                "-fingerprint",
            ]),
            pem,
        )
        .await?;
        if let Some(team) = development_team(&subject, &valid) {
            let body = encoded.trim_end_matches("-----END CERTIFICATE-----");
            identities
                .entry(team)
                .or_default()
                .push(body.split_whitespace().collect());
        }
    }
    let mut matches = BTreeSet::new();
    if automatic && identities.len() > 1 {
        let home = std::env::var_os("HOME").context("Cannot locate Xcode provisioning profiles")?;
        let now = metadata(
            Command::new("/bin/date").args(["-u", "+%Y-%m-%dT%H:%M:%SZ"]),
            "",
        )
        .await?;
        for folder in [
            "Library/Developer/Xcode/UserData/Provisioning Profiles",
            "Library/MobileDevice/Provisioning Profiles",
        ] {
            let entries = match fs::read_dir(Path::new(&home).join(folder)) {
                Ok(entries) => entries,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            };
            for entry in entries {
                let path = entry?.path();
                if path.extension().is_some_and(|ext| ext == "mobileprovision") {
                    let xml = metadata(
                        Command::new("/usr/bin/security")
                            .args(["cms", "-D", "-i"])
                            .arg(path),
                        "",
                    )
                    .await?;
                    matches.extend(matching_profile(&xml, udid, now.trim(), &identities));
                }
            }
        }
    }
    Ok(if matches.is_empty() {
        identities.into_keys().collect()
    } else {
        matches.into_iter().collect()
    })
}

fn xcodebuild() -> Command {
    let mut command = Command::new("/usr/bin/xcodebuild");
    // The pinned WDA version is built against Xcode 26. Respect the caller's
    // explicit selection and never change the system-wide xcode-select path.
    const XCODE_26: &str = "/Applications/Xcode-26.app/Contents/Developer";
    if std::env::var_os("DEVELOPER_DIR").is_none()
        && Path::new(XCODE_26).join("usr/bin/xcodebuild").is_file()
    {
        command.env("DEVELOPER_DIR", XCODE_26);
    }
    command
        .env_remove("SDKROOT")
        .env_remove("XCODE_XCCONFIG_FILE");
    command
}

fn provisioning_needed(log: &str) -> bool {
    log.contains("no profiles for")
        || log.contains("requires a provisioning profile")
        || (log.contains("provisioning profile")
            && (log.contains("expired") || log.contains("doesn't include")))
}

fn hint(log: &str) -> &'static str {
    if log.contains("developer mode") {
        "Enable Developer Mode under Privacy & Security on the iPhone and restart it."
    } else if log.contains("locked") || log.contains("trust") || log.contains("pairing") {
        "Unlock the iPhone, trust this Mac and check pairing in Xcode."
    } else if log.contains("account")
        || log.contains("profile")
        || log.contains("signing")
        || log.contains("codesign")
        || log.contains("certificate")
    {
        "Check Apple Development signing, account access and device registration for the selected team in Xcode."
    } else if log.contains("destination")
        || log.contains("disk image")
        || log.contains("device support")
    {
        "Open Devices and Simulators in Xcode and wait for iPhone preparation to finish."
    } else {
        "Check the iOS platform in Xcode and select a compatible Xcode with DEVELOPER_DIR."
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Normal,
    PrivateInput,
}

pub(super) struct Runner {
    child: Child,
    diagnostics: File,
    _results: tempfile::TempDir,
}

impl Runner {
    fn spawn(mut command: Command, udid: &str, mode: Mode) -> Result<Self> {
        // The WDA scheme sets systemAttachmentLifetime=keepNever. Keep
        // xcresults private and transient too, including on cancellation.
        let results = tempfile::tempdir()?;
        let diagnostics = tempfile::tempfile()?;
        if mode == Mode::PrivateInput {
            command.stdout(Stdio::null()).stderr(Stdio::null());
        } else {
            command
                .stdout(diagnostics.try_clone()?)
                .stderr(diagnostics.try_clone()?);
        }
        let child = command
            .args(["-quiet", "-destination-timeout", "20", "-destination"])
            .arg(format!("platform=iOS,id={udid}"))
            .arg("-resultBundlePath")
            .arg(results.path().join("wda.xcresult"))
            .stdin(Stdio::null())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .context("Could not launch Xcode for WebDriverAgent")?;
        Ok(Self {
            child,
            diagnostics,
            _results: results,
        })
    }

    fn failure_log(&mut self) -> Result<String> {
        let size = self.diagnostics.metadata()?.len().min(128 * 1024);
        self.diagnostics.seek(SeekFrom::End(-(size as i64)))?;
        let mut tail = Vec::new();
        (&mut self.diagnostics).take(size).read_to_end(&mut tail)?;
        Ok(String::from_utf8_lossy(&tail).to_ascii_lowercase())
    }

    pub(super) fn try_wait(&mut self) -> Result<()> {
        if let Some(status) = self.child.try_wait()? {
            bail!(
                "WebDriverAgent stopped ({status}). {}",
                hint(&self.failure_log()?)
            );
        }
        Ok(())
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        if let Some(pid) = self.child.id() {
            // SAFETY: this unreaped process was spawned in its own process
            // group. Also stop the build tools it started on cancellation.
            unsafe { libc::killpg(pid as libc::pid_t, libc::SIGTERM) };
        }
    }
}

pub(super) async fn start(
    udid: &str,
    team: &str,
    project_dir: &Path,
    cache_dir: &Path,
    mode: Mode,
) -> Result<Runner> {
    let version = metadata(xcodebuild().arg("-version"), "").await.context(
        "Install full Xcode with iOS support and select it in Xcode Settings > Locations.",
    )?;
    let build = version
        .lines()
        .find_map(|line| line.strip_prefix("Build version "))
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        .context("Cannot determine Xcode build version")?;
    let derived = cache_dir.join(format!("DerivedData-{build}"));
    // Incremental builds revalidate expired provisioning profiles. Only ask
    // Xcode to contact Apple if local automatic signing needs an update.
    for update in [false, true] {
        let mut command = xcodebuild();
        command
            .args(["build-for-testing", "-project"])
            .arg(project_dir.join("WebDriverAgent.xcodeproj"))
            .args(["-scheme", "WebDriverAgentRunner", "-derivedDataPath"])
            .arg(&derived)
            .arg("-disableAutomaticPackageResolution")
            .arg(format!("DEVELOPMENT_TEAM={team}"))
            .args([
                "CODE_SIGN_STYLE=Automatic",
                "IPHONEOS_DEPLOYMENT_TARGET=16.0",
                "COMPILER_INDEX_STORE_ENABLE=NO",
                "ONLY_ACTIVE_ARCH=YES",
                "USE_PORT=8100",
            ]);
        if update {
            command.arg("-allowProvisioningUpdates");
        }
        let mut builder = Runner::spawn(command, udid, Mode::Normal)?;
        let status = timeout(Duration::from_secs(180), builder.child.wait())
            .await
            .context(
                "WebDriverAgent build timed out. Check Xcode signing and device preparation.",
            )??;
        if status.success() {
            break;
        }
        let log = builder.failure_log()?;
        if mode == Mode::PrivateInput || update || !provisioning_needed(&log) {
            bail!("WebDriverAgent build failed ({status}). {}", hint(&log));
        }
    }
    let mut specs = Vec::new();
    for entry in fs::read_dir(derived.join("Build/Products"))? {
        let path = entry?.path();
        if path
            .file_name()
            .and_then(|v| v.to_str())
            .is_some_and(|s| s.starts_with("WebDriverAgentRunner_") && s.ends_with(".xctestrun"))
        {
            specs.push(path);
        }
    }
    let [spec] = specs.as_slice() else {
        bail!("Expected one WebDriverAgentRunner test plan from Xcode")
    };
    let mut command = xcodebuild();
    command
        .args(["test-without-building", "-xctestrun"])
        .arg(spec)
        .args([
            "-parallel-testing-enabled",
            "NO",
            "-only-testing:WebDriverAgentRunner",
            "-collect-test-diagnostics",
            "never",
            "-test-timeouts-enabled",
            "NO",
        ]);
    Runner::spawn(command, udid, mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_team_from_valid_identity_subject_not_person_id() {
        let summary = "subject=\n    CN=Apple Development: Name (PERSON0123)\n    OU=MYTEAM0123\nSHA1 Fingerprint=AA:01:BC";
        let valid = BTreeSet::from(["AA01BC"]);
        assert_eq!(
            development_team(summary, &valid).as_deref(),
            Some("MYTEAM0123")
        );
        assert!(development_team(summary, &BTreeSet::new()).is_none());
        assert!(development_team(&summary.replace("MYTEAM0123", "invalid"), &valid).is_none());
    }

    #[test]
    fn only_device_specific_valid_development_profiles_choose_a_team() {
        const XML: &str = r#"<?xml version="1.0"?>
            <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
            <plist version="1.0"><dict>
            <key>TeamIdentifier</key><array><string>MYTEAM0123</string></array>
            <key>ExpirationDate</key><date>2028-06-01T00:00:00Z</date>
            <key>ProvisionedDevices</key><array><string>ABC-123</string></array>
            <key>DeveloperCertificates</key><array><data>OTHER</data><data>ME
              ABC</data></array>
            <key>Entitlements</key><dict>
              <key>get-task-allow</key><true/>
              <key>application-identifier</key><string>PREFIX.*</string>
            </dict></dict></plist>"#;
        let ids = BTreeMap::from([("MYTEAM0123".into(), vec!["MEABC".into()])]);
        let matched = |xml: &str| matching_profile(xml, "abc-123", "2027-06-01T00:00:00Z", &ids);
        assert_eq!(matched(XML).as_deref(), Some("MYTEAM0123"));
        let exact = "PREFIX.dev.skyphone.MYTEAM0123.WebDriverAgentRunner.xctrunner";
        assert!(matched(&XML.replace("PREFIX.*", exact)).is_some());
        for (original, replacement) in [
            ("ABC-123", "OTHER-123"),
            ("ME", "THEM"),
            ("MYTEAM0123", "OTHER12345"),
            ("2028", "2027"),
            ("<true/>", "<false/>"),
            ("PREFIX.*", "PREFIX.com.unrelated.*"),
        ] {
            assert!(matched(&XML.replace(original, replacement)).is_none());
        }
    }

    #[test]
    fn unrelated_errors_do_not_enable_provisioning_updates() {
        assert!(provisioning_needed(
            "no profiles for 'dev.skyphone' were found"
        ));
        assert!(provisioning_needed("provisioning profile has expired"));
        assert!(!provisioning_needed("no signing certificate found"));
        assert!(!provisioning_needed("destination is locked"));
    }

    #[tokio::test]
    async fn reports_runner_exit_without_raw_xcode_logs() {
        let mut fake = Command::new("/bin/sh");
        fake.args([
            "-c",
            "echo 'PRIVATE developer mode disabled' >&2; exit 65",
            "fake",
        ]);
        let mut runner = Runner::spawn(fake, "FAKE", Mode::Normal).unwrap();
        runner.child.wait().await.unwrap();
        let message = runner.try_wait().unwrap_err().to_string();
        assert!(message.contains("Developer Mode"));
        assert!(!message.to_ascii_lowercase().contains("private"));
    }

    #[tokio::test]
    async fn dropping_runner_stops_process_and_removes_results() {
        let mut fake = Command::new("/bin/sh");
        fake.args(["-c", "exec /bin/sleep 60", "fake"]);
        let mut runner = Runner::spawn(fake, "FAKE", Mode::Normal).unwrap();
        runner.try_wait().unwrap();
        let pid = runner.child.id().unwrap();
        let results = runner._results.path().to_owned();
        drop(runner);
        assert!(!results.exists());
        timeout(Duration::from_secs(3), async {
            // SAFETY: signal zero checks existence without sending a signal.
            while unsafe { libc::kill(pid as libc::pid_t, 0) } == 0 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
    }
}
