//! Forward WDA over the Mac's system usbmuxd. Starting QuickTime capture or
//! replugging can change DeviceID, so resolve the UDID for every connection.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{ensure, Context, Result};
use futures_util::stream::{FuturesUnordered, StreamExt};
use roxmltree::{Document, Node, ParsingOptions};
use tokio::io::{copy_bidirectional, AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UnixStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;

const SOCKET: &str = "/var/run/usbmuxd";
const HANDSHAKE: Duration = Duration::from_secs(2);
const WDA_PORT: u16 = 8100;

pub(super) struct UsbForward {
    url: String,
    worker: JoinHandle<()>,
}

impl UsbForward {
    pub(super) async fn start(udid: &str) -> Result<Self> {
        Self::start_at(udid, SOCKET.into()).await
    }

    async fn start_at(udid: &str, socket: PathBuf) -> Result<Self> {
        // Verify the cable before starting Xcode. WDA itself may not yet be running.
        resolve(&socket, udid).await?;
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).await?;
        let url = format!("http://{}", listener.local_addr()?);
        let udid = udid.to_owned();
        let worker = tokio::spawn(async move {
            // Keep all tunnels in this task so cancellation closes both ends of
            // every active connection, including HTTP keep-alive sockets.
            let mut tunnels = FuturesUnordered::new();
            loop {
                tokio::select! {
                    accepted = listener.accept(), if tunnels.len() < 16 => {
                        match accepted {
                            Ok((client, _)) => tunnels.push(forward(client, &socket, &udid)),
                            Err(error) => {
                                tracing::warn!(%error, "WDA USB listener stopped");
                                break;
                            }
                        }
                    }
                    Some(result) = tunnels.next(), if !tunnels.is_empty() => {
                        if let Err(error) = result {
                            tracing::debug!(%error, "WDA USB connection closed");
                        }
                    }
                }
            }
        });
        Ok(Self { url, worker })
    }

    pub(super) fn url(&self) -> &str {
        &self.url
    }
}

impl Drop for UsbForward {
    fn drop(&mut self) {
        self.worker.abort();
    }
}

async fn forward(mut client: TcpStream, socket: &Path, udid: &str) -> Result<()> {
    client.set_nodelay(true)?;
    let mut mux = connect_at(socket, udid, None, WDA_PORT)
        .await?
        .context("WDA is not listening")?;
    copy_bidirectional(&mut client, &mut mux).await?;
    Ok(())
}

// Private input never opens a Mac TCP listener or follows a replug.
pub(super) async fn direct(udid: &str, usb_id: u32, port: u16) -> Result<Option<UnixStream>> {
    connect_at(Path::new(SOCKET), udid, Some(usb_id), port).await
}

async fn connect_at(
    socket: &Path,
    udid: &str,
    expected: Option<u32>,
    port: u16,
) -> Result<Option<UnixStream>> {
    let (mut mux, id) = resolve(socket, udid).await?;
    ensure!(
        expected.is_none_or(|old| old == id),
        "USB attachment changed"
    );
    // usbmuxd uses network byte order for the port even in an XML integer.
    let params = format!(
        "<key>DeviceID</key><integer>{id}</integer>\
         <key>PortNumber</key><integer>{}</integer>",
        port.to_be()
    );
    let reply = timeout(HANDSHAKE, exchange(&mut mux, 2, "Connect", &params))
        .await
        .context("usbmuxd Connect timed out")??;
    match result_code(&reply)? {
        0 => Ok(Some(mux)),
        3 => Ok(None), // CONNECTION_REFUSED, e.g. XCTest not listening yet
        code => anyhow::bail!("usbmuxd Connect failed (code {code})"),
    }
}

/// Physical devices attached by cable, excluding paired network devices.
pub async fn usb_devices() -> Result<Vec<UsbDevice>> {
    let (_, devices) = list_devices(Path::new(SOCKET)).await?;
    Ok(devices)
}

/// Apple tools can omit the UDID separator or change hex letter case.
pub fn same_udid(a: &str, b: &str) -> bool {
    fn valid(id: &str) -> bool {
        id.split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_hexdigit()))
    }
    fn normalized(id: &str) -> impl Iterator<Item = u8> + '_ {
        id.bytes()
            .filter(|&b| b != b'-')
            .map(|b| b.to_ascii_uppercase())
    }
    valid(a) && valid(b) && normalized(a).eq(normalized(b))
}

pub struct UsbDevice {
    pub udid: String,
    /// The connection number changes when the same phone is plugged in again.
    pub id: u32,
}

async fn resolve(socket: &Path, udid: &str) -> Result<(UnixStream, u32)> {
    let (mux, devices) = list_devices(socket).await?;
    let selected = devices
        .into_iter()
        .find(|d| same_udid(&d.udid, udid))
        .context("selected iPhone is not connected over USB")?;
    Ok((mux, selected.id))
}

async fn list_devices(socket: &Path) -> Result<(UnixStream, Vec<UsbDevice>)> {
    timeout(HANDSHAKE, async {
        let mut mux = UnixStream::connect(socket)
            .await
            .context("connecting to usbmuxd")?;
        let reply = exchange(&mut mux, 1, "ListDevices", "").await?;
        Ok((mux, parse_devices(&reply)?))
    })
    .await
    .context("usbmuxd ListDevices timed out")?
}

async fn exchange(mux: &mut UnixStream, tag: u32, command: &str, params: &str) -> Result<String> {
    let xml = format!(
        "<plist version=\"1.0\"><dict>\
         <key>MessageType</key><string>{command}</string>\
         <key>ProgName</key><string>skyphone</string>\
         <key>kLibUSBMuxVersion</key><integer>3</integer>{params}</dict></plist>"
    );
    // v1 plist messages have a 16-byte little-endian header. Read exactly
    // one reply so the first tunneled bytes remain on the socket.
    let mut request = Vec::with_capacity(16 + xml.len());
    for word in [(16 + xml.len()) as u32, 1, 8, tag] {
        request.extend_from_slice(&word.to_le_bytes());
    }
    request.extend_from_slice(xml.as_bytes());
    mux.write_all(&request).await?;
    let len = mux.read_u32_le().await? as usize;
    ensure!(
        (17..=1_048_576).contains(&len),
        "invalid usbmuxd reply length"
    );
    for expected in [1, 8, tag] {
        ensure!(
            mux.read_u32_le().await? == expected,
            "invalid usbmuxd reply header"
        );
    }
    let mut reply = vec![0; len - 16];
    mux.read_exact(&mut reply).await?;
    Ok(String::from_utf8(reply)?)
}

fn plist(xml: &str) -> Result<Document<'_>> {
    // Apple's XML declares the standard plist DTD. No external entity resolver.
    let doc = Document::parse_with_options(
        xml,
        ParsingOptions {
            allow_dtd: true,
            nodes_limit: 65_536,
            ..ParsingOptions::default()
        },
    )?;
    ensure!(
        doc.root_element().has_tag_name("plist"),
        "invalid usbmuxd plist"
    );
    Ok(doc)
}

fn field<'a, 'b>(dict: Node<'a, 'b>, key: &str, kind: &str) -> Result<Node<'a, 'b>> {
    ensure!(dict.has_tag_name("dict"), "invalid usbmuxd dictionary");
    dict.children()
        .find(|n| n.has_tag_name("key") && n.text() == Some(key))
        .and_then(|n| n.next_sibling_element())
        .filter(|n| n.has_tag_name(kind))
        .with_context(|| format!("invalid usbmuxd {key}"))
}

fn parse_devices(xml: &str) -> Result<Vec<UsbDevice>> {
    let doc = plist(xml)?;
    let root = doc
        .root_element()
        .first_element_child()
        .context("empty usbmuxd plist")?;
    let list = field(root, "DeviceList", "array")?;
    let mut devices = Vec::new();
    for entry in list.children().filter(Node::is_element) {
        let props = field(entry, "Properties", "dict")?;
        if field(props, "ConnectionType", "string")?.text() != Some("USB") {
            continue;
        }
        let udid = field(props, "SerialNumber", "string")?
            .text()
            .context("missing USB serial")?;
        let id = field(entry, "DeviceID", "integer")?
            .text()
            .context("missing USB DeviceID")?
            .parse()?;
        devices.push(UsbDevice {
            udid: udid.to_owned(),
            id,
        });
    }
    Ok(devices)
}

fn result_code(xml: &str) -> Result<u32> {
    let doc = plist(xml)?;
    let root = doc
        .root_element()
        .first_element_child()
        .context("empty usbmuxd plist")?;
    ensure!(
        field(root, "MessageType", "string")?.text() == Some("Result"),
        "invalid usbmuxd Connect reply"
    );
    let code: u32 = field(root, "Number", "integer")?
        .text()
        .context("missing usbmuxd result")?
        .parse()?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::UnixListener;

    const OK: &str =
        "<key>MessageType</key><string>Result</string><key>Number</key><integer>0</integer>";

    async fn request(mux: &mut UnixStream, tag: u32) -> String {
        let len = mux.read_u32_le().await.unwrap();
        for expected in [1, 8, tag] {
            assert_eq!(mux.read_u32_le().await.unwrap(), expected);
        }
        let mut body = vec![0; (len - 16) as usize];
        mux.read_exact(&mut body).await.unwrap();
        String::from_utf8(body).unwrap()
    }

    async fn reply(mux: &mut UnixStream, tag: u32, fields: &str) {
        let xml = format!("<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
            <plist version=\"1.0\"><dict>{fields}</dict></plist>");
        for word in [xml.len() as u32 + 16, 1, 8, tag] {
            mux.write_u32_le(word).await.unwrap();
        }
        mux.write_all(xml.as_bytes()).await.unwrap();
    }

    async fn discovery(listener: &UnixListener, id: u32) -> UnixStream {
        let (mut mux, _) = listener.accept().await.unwrap();
        assert!(request(&mut mux, 1)
            .await
            .contains("<string>ListDevices</string>"));
        reply(
            &mut mux,
            1,
            &format!(
                "<key>DeviceList</key><array>
              <dict><key>DeviceID</key><integer>1</integer><key>Properties</key><dict>
                <key>ConnectionType</key><string>Network</string>
                <key>SerialNumber</key><string>aa-bb</string></dict></dict>
              <dict><key>DeviceID</key><integer>2</integer><key>Properties</key><dict>
                <key>ConnectionType</key><string>USB</string>
                <key>SerialNumber</key><string>cc-dde</string></dict></dict>
              <dict><key>DeviceID</key><integer>{id}</integer><key>Properties</key><dict>
                <key>ConnectionType</key><string>USB</string>
                <key>SerialNumber</key><string>cc-dd</string></dict></dict>
            </array>"
            ),
        )
        .await;
        mux
    }

    #[tokio::test]
    async fn never_falls_back_to_wifi_or_another_phone() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("mux");
        let listener = UnixListener::bind(&socket).unwrap();
        let (result, _) = tokio::join!(
            UsbForward::start_at("aa-bb", socket),
            discovery(&listener, 4)
        );
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn private_link_rejects_replug_before_connecting() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("mux");
        let listener = UnixListener::bind(&socket).unwrap();
        let (result, mut peer) = tokio::join!(
            connect_at(&socket, "cc-dd", Some(4), 51234),
            discovery(&listener, 5)
        );
        assert!(result.is_err());
        assert_eq!(peer.read(&mut [0]).await.unwrap(), 0);
    }

    #[test]
    fn matches_only_complete_nonempty_hex_udids() {
        assert!(same_udid(
            "12345678-11223344556677af",
            "1234567811223344556677AF"
        ));
        assert!(!same_udid("AABB", "aabb1"));
        for bad in ["", "-", "a--b", "no phone", "1:2"] {
            assert!(!same_udid(bad, bad));
        }
    }

    #[tokio::test]
    async fn reselects_usb_id_after_replug_and_drops_all_active_tunnels() {
        timeout(Duration::from_secs(5), async {
            let dir = tempfile::tempdir().unwrap();
            let socket = dir.path().join("mux");
            let listener = UnixListener::bind(&socket).unwrap();
            let (result, _) = tokio::join!(
                UsbForward::start_at("CC-DD", socket),
                discovery(&listener, 4)
            );
            let handle = result.unwrap();
            let addr = handle.url().strip_prefix("http://").unwrap().to_owned();
            assert!(addr.starts_with("127.0.0.1:"));
            let mut clients = Vec::new();
            for id in [4, 9] {
                let mut client = TcpStream::connect(&addr).await.unwrap();
                let mut mux = discovery(&listener, id).await;
                let connect = request(&mut mux, 2).await;
                assert!(connect.contains("<string>Connect</string>"));
                assert!(connect.contains(&format!("<key>DeviceID</key><integer>{id}</integer>")));
                assert!(connect.contains("<key>PortNumber</key><integer>42015</integer>"));
                reply(&mut mux, 2, OK).await;
                mux.write_all(b"wda").await.unwrap();
                let mut buf = [0; 3];
                client.read_exact(&mut buf).await.unwrap();
                assert_eq!(&buf, b"wda");
                client.write_all(b"mac").await.unwrap();
                mux.read_exact(&mut buf).await.unwrap();
                assert_eq!(&buf, b"mac");
                clients.push((client, mux));
            }
            drop(handle);
            for (mut client, mut mux) in clients {
                assert_eq!(client.read(&mut [0]).await.unwrap(), 0);
                assert_eq!(mux.read(&mut [0]).await.unwrap(), 0);
            }
            assert!(TcpStream::connect(&addr).await.is_err());
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn rejects_bad_reply_lengths_and_failed_connect() {
        for len in [0, 16, u32::MAX] {
            let (mut client, mut mux) = UnixStream::pair().unwrap();
            mux.write_u32_le(len).await.unwrap();
            assert!(exchange(&mut client, 1, "ListDevices", "").await.is_err());
        }
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("mux");
        let listener = UnixListener::bind(&socket).unwrap();
        for code in ["2", "3"] {
            let (result, _) = tokio::join!(connect_at(&socket, "cc-dd", Some(4), 51234), async {
                let mut mux = discovery(&listener, 4).await;
                let params = request(&mut mux, 2).await;
                assert!(params.contains(&format!("<integer>{}</integer>", 51234u16.to_be())));
                reply(&mut mux, 2, &OK.replace('0', code)).await;
            });
            if code == "3" {
                assert!(result.unwrap().is_none());
            } else {
                assert!(result.is_err());
            }
        }
    }
}
