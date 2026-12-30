//! Native password helper only. No video, clipboard, key logging, or TCP forward.
//! The only password-bearing write is to the pinned USB transport's control socket.

use std::net::Ipv4Addr;
use std::time::Duration;

use anyhow::{bail, ensure, Context, Result};
use rand::Rng;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio::time::{sleep, timeout};

use super::{
    control, scid_arg, socket_name, DEVICE_SERVER_PATH, SCRCPY_SERVER_SHA256, SCRCPY_VERSION,
};

// Filter on the phone: never ask for the view hierarchy or return text, hints,
// suggestions, or IME history. Only accept the live EditorInfo section.
const FOCUS: &str = r#"dumpsys input_method | sed -nE '
  s/^ *(mInteractive|mInputShown|mCurSeq|mCurrentImeUserId)=([^ ]+).*/\1=\2/p
  /^ *(mCurAttribute|mCurEditorInfo|curEditorInfo)[:=] *$/,+8 {
    s/^ *inputType=(0x[0-9a-fA-F]+) .*/type=\1/p
    s/^ *packageName=([a-zA-Z0-9_.]+) (autofillId=[^ ]+ )?fieldId=([^ ]+).*/package=\1\nfield=\3/p
  }'
dumpsys window | sed -nE '
  s/^ *mTopFocusedDisplayId=([0-9]+).*/display=\1/p
  s/^ *mCurrentFocus=Window\{([0-9a-f]+) u([0-9]+) ([a-zA-Z0-9_.]+)\/.*/window=\1\nuser=\2\napp=\3/p'
dumpsys window policy | sed -nE '/^ *KeyguardServiceDelegate/,+4 s/^ *(showing|inputRestricted)=([a-z]+).*/\1=\2/p'"#;

/// The field, user, window, editor sequence and USB transport must all survive
/// the native authorization prompt. A disconnect cannot select another device.
#[derive(PartialEq, Eq)]
pub struct Target {
    transport: u64,
    app: String,
    user: u32,
    window: u64,
    sequence: u32,
    field: i32,
    kind: u32,
}

impl Target {
    pub fn app(&self) -> &str {
        &self.app
    }

    fn parse(transport: u64, metadata: &str) -> Result<Self> {
        let (target, shown) = Self::editor(transport, metadata)?;
        ensure!(shown, "Focus a password field and show the keyboard");
        Ok(target)
    }

    fn editor(transport: u64, metadata: &str) -> Result<(Self, bool)> {
        let one = |key: &str| -> Result<&str> {
            let mut values = metadata.lines().filter_map(|line| line.strip_prefix(key));
            let v = values.next().context("Missing Android editor metadata")?;
            ensure!(values.next().is_none(), "Ambiguous Android focus");
            Ok(v)
        };
        ensure!(
            one("mInteractive=")? == "true"
                && one("showing=")? == "false"
                && one("inputRestricted=")? == "false"
                && one("display=")? == "0",
            "Unlock the device and focus a password field"
        );
        let app = one("app=")?;
        ensure!(
            app == one("package=")?
                && one("user=")? == one("mCurrentImeUserId=")?
                && app.contains('.')
                && !matches!(app, "com.android.systemui" | "com.android.settings")
                && app
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_'),
            "Android editor does not match the foreground app"
        );
        // android.text.InputType class + variation bits. Exclude visible passwords.
        let kind = u32::from_str_radix(
            one("type=")?
                .strip_prefix("0x")
                .context("Invalid input type")?,
            16,
        )? & 0xfff;
        ensure!(
            matches!(kind, 0x81 | 0xe1 | 0x12),
            "Expected a masked password field"
        );
        let shown = one("mInputShown=")?.parse()?;
        Ok((
            Self {
                transport,
                app: app.to_owned(),
                user: one("user=")?.parse()?,
                window: u64::from_str_radix(one("window=")?, 16)?,
                sequence: one("mCurSeq=")?.parse()?,
                field: one("field=")?.parse()?,
                kind,
            },
            shown,
        ))
    }
}

fn usb_transport(devices: &str, serial: &str) -> Result<u64> {
    let mut matches = devices.lines().filter_map(|line| {
        let mut words = line.split_ascii_whitespace();
        if words.next()? != serial
            || words.next()? != "device"
            || !words.clone().any(|w| w.starts_with("usb:"))
        {
            return None;
        }
        words.find_map(|w| w.strip_prefix("transport_id:"))
    });
    let id = matches
        .next()
        .context("Trusted USB device required")?
        .parse()?;
    ensure!(matches.next().is_none(), "Ambiguous USB device");
    Ok(id)
}

// Authenticate the daemon actually holding this established socket. A custom
// adb binary, a port forward, or a process listening on another port cannot
// supply the password endpoint. No PATH lookup or ADB environment overrides.
async fn adb_socket() -> Result<TcpStream> {
    const GOOGLE_ADB: &str = r#"=anchor apple generic and identifier "adb" and certificate leaf[subject.OU] = "EQHXZ8M8AV""#;
    let socket = TcpStream::connect((Ipv4Addr::LOCALHOST, 5037)).await?;
    let peer = format!("n127.0.0.1:5037->{}", socket.local_addr()?);
    let list = Command::new("/usr/sbin/lsof")
        .env_clear()
        .args(["-nP", "-a", "-iTCP:5037", "-sTCP:ESTABLISHED", "-Fpn"])
        .kill_on_drop(true)
        .output()
        .await?;
    ensure!(list.status.success(), "Cannot identify ADB server");
    let mut pid = None;
    for line in std::str::from_utf8(&list.stdout)?.lines() {
        if let Some(value) = line.strip_prefix('p') {
            pid = Some(value.parse::<u32>()?);
        } else if line == peer {
            let signed = Command::new("/usr/bin/codesign")
                .env_clear()
                .args(["--verify", "--strict", "-R", GOOGLE_ADB])
                .arg(pid.context("Missing ADB server PID")?.to_string())
                .kill_on_drop(true)
                .output()
                .await?;
            ensure!(
                signed.status.success(),
                "Google-signed Android platform-tools required"
            );
            return Ok(socket);
        }
    }
    bail!("Cannot verify the connected ADB server")
}

async fn request(s: &mut TcpStream, service: &str) -> Result<bool> {
    s.write_all(format!("{:04x}{service}", service.len()).as_bytes())
        .await?;
    let mut status = [0; 4];
    s.read_exact(&mut status).await?;
    match &status {
        b"OKAY" => Ok(true),
        b"FAIL" => Ok(false),
        _ => bail!("Unexpected ADB response"),
    }
}

async fn device_socket(id: u64) -> Result<TcpStream> {
    let mut s = adb_socket().await?;
    ensure!(
        request(&mut s, &format!("host:transport-id:{id}")).await?,
        "USB disconnected"
    );
    Ok(s)
}

// Require the preview's pinned server before asking for the password, then
// verify it again in the same shell that starts the short-lived controller.
fn verified_shell(command: &str) -> String {
    format!(
        "shell:test \"$(sha256sum {DEVICE_SERVER_PATH} 2>/dev/null | cut -d' ' -f1)\" = {SCRCPY_SERVER_SHA256} || exit 1; {command}"
    )
}

pub async fn focused_app(serial: &str) -> Result<Target> {
    let (id, metadata) = editor_metadata(serial).await?;
    Target::parse(id, &metadata)
}

async fn editor_metadata(serial: &str) -> Result<(u64, String)> {
    timeout(Duration::from_secs(5), async {
        let mut host = adb_socket().await?;
        ensure!(
            request(&mut host, "host:devices-l").await?,
            "No ADB devices"
        );
        let mut len = [0; 4];
        host.read_exact(&mut len).await?;
        let mut list = vec![0; usize::from_str_radix(std::str::from_utf8(&len)?, 16)?];
        host.read_exact(&mut list).await?;
        let id = usb_transport(std::str::from_utf8(&list)?, serial)?;
        let mut device = device_socket(id).await?;
        ensure!(
            request(&mut device, &verified_shell(FOCUS)).await?,
            "No focus metadata"
        );
        let mut metadata = String::new();
        device.take(4096).read_to_string(&mut metadata).await?;
        ensure!(metadata.len() < 4096, "Ambiguous Android focus");
        Ok((id, metadata))
    })
    .await?
}

fn launch(scid: u32) -> String {
    // The on-device deadline also covers helper cancellation.
    verified_shell(&format!(
        "printf R && CLASSPATH={DEVICE_SERVER_PATH} timeout 12 app_process / com.genymobile.scrcpy.Server {SCRCPY_VERSION} \
         tunnel_forward=true video=false audio=false control=true power_on=false \
         clipboard_autosync=false send_device_meta=false send_dummy_byte=true \
         cleanup=false log_level=error {} >/dev/null 2>&1 && printf F", scid_arg(scid)
    ))
}

async fn inject(
    stream: &mut (impl AsyncWrite + Unpin),
    expected: &Target,
    actual: &Target,
    secret: &str,
) -> Result<()> {
    ensure!(expected == actual, "Password field changed");
    ensure!(
        (1..=control::INJECT_TEXT_MAX_BYTES).contains(&secret.len())
            && secret.bytes().all(|b| (0x20..=0x7e).contains(&b))
            && (actual.kind != 0x12 || secret.bytes().all(|b| b.is_ascii_digit())),
        "Unsupported password format"
    );
    // Borrow the native helper's zeroizing allocation. No queued text, shell
    // command, clipboard fallback, Enter key or replay after an ambiguous write.
    stream.write_u8(control::TYPE_INJECT_TEXT).await?;
    stream.write_u32(secret.len() as u32).await?;
    stream.write_all(secret.as_bytes()).await?;
    stream.shutdown().await?;
    Ok(())
}

/// Success means the control connection was sent one packet and the server
/// exited cleanly. scrcpy does not acknowledge individual key events.
pub async fn send(serial: &str, target: &Target, secret: &str) -> Result<()> {
    timeout(Duration::from_secs(10), async {
        let id = target.transport;
        let scid = rand::thread_rng().gen_range(1..=0x7fff_ffff);
        let mut server = device_socket(id).await?;
        ensure!(
            request(&mut server, &launch(scid)).await? && server.read_u8().await? == b'R',
            "Verified scrcpy server unavailable"
        );
        let service = format!("localabstract:{}", socket_name(scid));
        let mut stream = loop {
            let mut s = device_socket(id).await?;
            if request(&mut s, &service).await? {
                ensure!(s.read_u8().await? == 0, "Missing control handshake");
                break s;
            }
            sleep(Duration::from_millis(75)).await;
        };
        let actual = focused_app(serial).await?;
        inject(&mut stream, target, &actual, secret).await?;
        ensure!(server.read_u8().await? == b'F', "Unconfirmed Android input");
        Ok(())
    })
    .await?
}

const RELEASE_FOCUS: &[u8] = include_bytes!("focus/ReleaseFocus.dex");

fn focus_command(app: &str) -> String {
    // The package is restricted to ASCII letters, digits, '_' and '.' in Target::parse.
    // No APK, permanent service or password on this connection. Read the exact
    // DEX length so that the remaining stdin byte can authorize the action.
    format!(
        r#"exec:set -e; umask 077
(
d=$(mktemp -d /data/local/tmp/skyphone-focus.XXXXXXXX)
trap 'rm -f "$d/f.dex"; rmdir "$d"' EXIT
head -c {} > "$d/f.dex"
chmod 400 "$d/f.dex"
test "$(sha256sum "$d/f.dex" | cut -d' ' -f1)" = {:x}
CLASSPATH="$d/f.dex" timeout --foreground -k 1 7 app_process / skyphone.ReleaseFocus {app} 2>/dev/null
)
printf D"#,
        RELEASE_FOCUS.len(),
        Sha256::digest(RELEASE_FOCUS)
    )
}

/// Post-delivery only. An app may already have navigated or moved focus.
/// Never simulate Back, Tab, Enter or a tap to blur an unknown target.
pub async fn clear_focus(serial: &str, target: &Target) -> Result<()> {
    timeout(Duration::from_secs(9), async {
        let mut link = device_socket(target.transport).await?;
        ensure!(
            request(&mut link, &focus_command(target.app())).await?,
            "Focus helper unavailable"
        );
        link.write_all(RELEASE_FOCUS).await?;
        ensure!(link.read_u8().await? == b'R', "No active password field");
        // Some keyboards hide after typing while the original field stays focused.
        let (transport, metadata) = editor_metadata(serial).await?;
        let (current, _) = Target::editor(transport, &metadata)?;
        authorize_blur(&mut link, target, &current).await
    })
    .await?
}

async fn authorize_blur(
    link: &mut (impl tokio::io::AsyncRead + AsyncWrite + Unpin),
    expected: &Target,
    current: &Target,
) -> Result<()> {
    ensure!(expected == current, "Password field changed");
    link.write_u8(b'Y').await?;
    ensure!(
        link.read_u8().await? == b'C',
        "Password field still focused"
    );
    ensure!(link.read_u8().await? == b'D', "Focus helper did not exit");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOCUSED: &str = "mInteractive=true\nmCurrentImeUserId=0\ntype=0x80081\npackage=com.example.login\nfield=42\nmCurSeq=191\nmInputShown=true\nwindow=abc123\nuser=0\napp=com.example.login\ndisplay=0\nshowing=false\ninputRestricted=false\n";

    #[test]
    fn accepts_only_selected_online_usb_transport() {
        let devices = "first device usb:1-1 transport_id:4\nsecond device usb:1-3 transport_id:11\nwireless device transport_id:19\nthird offline usb:1-4 transport_id:20\n";
        assert_eq!(usb_transport(devices, "second").unwrap(), 11);
        for serial in ["wireless", "third", "unknown"] {
            assert!(usb_transport(devices, serial).is_err());
        }
        assert!(usb_transport(&devices.repeat(2), "second").is_err());
    }

    #[test]
    fn refuses_locked_ambiguous_and_non_password_targets() {
        let web = FOCUSED.replace("0x80081", "0xe1");
        assert_eq!(Target::parse(1, &web).unwrap().app(), "com.example.login");
        for (from, to) in [
            ("showing=false", "showing=true"),
            ("inputRestricted=false", "inputRestricted=true"),
            ("mInteractive=true", "mInteractive=false"),
            ("mInputShown=true", "mInputShown=false"),
            ("com.example.login", "com.android.systemui"),
            ("0x80081", "0x91"),
            ("0x80081", "0x1"),
            ("app=com.example.login", "app=com.example.overlay"),
            ("user=0", "user=10"),
            ("mCurSeq=191", ""),
            ("type=0x80081", "type=0x80081\ntype=0x1"),
        ] {
            assert!(
                Target::parse(1, &FOCUSED.replace(from, to)).is_err(),
                "{from}"
            );
        }
    }

    #[tokio::test]
    async fn no_packet_on_focus_change_disconnect_or_unsupported_input() {
        let original = Target::parse(2, FOCUSED).unwrap();
        let mut wire = vec![];
        for actual in [
            Target::parse(3, FOCUSED).unwrap(),
            Target::parse(2, &FOCUSED.replace("191", "192")).unwrap(),
            Target::parse(2, &FOCUSED.replace("42", "43")).unwrap(),
            Target::parse(2, &FOCUSED.replace("abc123", "abc124")).unwrap(),
        ] {
            assert!(inject(&mut wire, &original, &actual, "fixture")
                .await
                .is_err());
        }
        for text in ["", "line\nbreak", "非ASCII", &"a".repeat(301)] {
            assert!(inject(&mut wire, &original, &original, text).await.is_err());
        }
        let digits = Target::parse(2, &FOCUSED.replace("0x80081", "0x12")).unwrap();
        assert!(inject(&mut wire, &digits, &digits, "1x").await.is_err());
        assert!(wire.is_empty());
    }

    #[tokio::test]
    async fn blur_only_confirms_the_original_field_and_waits_for_cleanup() {
        let target = Target::parse(2, FOCUSED).unwrap();
        let (mut client, mut device) = tokio::io::duplex(8);
        for changed in [
            Target::parse(3, FOCUSED).unwrap(),
            Target::parse(2, &FOCUSED.replace("191", "192")).unwrap(),
            Target::parse(2, &FOCUSED.replace("42", "43")).unwrap(),
            Target::parse(2, &FOCUSED.replace("abc123", "abc124")).unwrap(),
        ] {
            assert!(authorize_blur(&mut client, &target, &changed)
                .await
                .is_err());
        }
        let hidden = FOCUSED.replace("mInputShown=true", "mInputShown=false");
        assert!(Target::parse(2, &hidden).is_err());
        let (original, shown) = Target::editor(2, &hidden).unwrap();
        assert!(!shown);
        device.write_all(b"CD").await.unwrap();
        authorize_blur(&mut client, &target, &original)
            .await
            .unwrap();
        drop(client);
        let mut sent = vec![];
        device.read_to_end(&mut sent).await.unwrap();
        assert_eq!(sent, b"Y");

        let (mut client, mut device) = tokio::io::duplex(8);
        device.write_u8(b'C').await.unwrap();
        device.shutdown().await.unwrap();
        assert!(authorize_blur(&mut client, &target, &target).await.is_err());
    }

    #[tokio::test]
    async fn sends_only_one_inject_text_packet_over_the_control_connection() {
        let target = Target::parse(2, FOCUSED).unwrap();
        let args = launch(0x11);
        for flag in [
            "video=false",
            "audio=false",
            "power_on=false",
            "clipboard_autosync=false",
            "send_device_meta=false",
            "log_level=error",
            SCRCPY_SERVER_SHA256,
        ] {
            assert!(args.contains(flag));
        }
        let mut wire = vec![];
        inject(&mut wire, &target, &target, "fixture;$(&!*")
            .await
            .unwrap();
        assert_eq!(wire, control::encode_text("fixture;$(&!*"));
        assert!(!args.contains("fixture"));
    }
}
