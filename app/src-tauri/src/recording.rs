//! Session-local recording of the frames shown in the preview and the corresponding actions.
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use skyphone::geometry::GeometrySnapshot;
use skyphone::skydive::events::{ComputerCommand, Coord};
use skyphone::skydive::{command_type_name, ActionLogEntry, PreviewAction};
use tokio::sync::{mpsc, OwnedSemaphorePermit, Semaphore};

use crate::movie_writer::MovieWriter;
use crate::state::now_epoch_ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Recording,
    Saving,
    Saved,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    pub phase: Phase,
    pub started_at_ms: u64,
    pub name: String,
}

const REPLAY: &str = include_str!("../native/replay.html");
const QUEUE: usize = 128;
const FRAME_LIMIT: usize = 8;

enum Packet {
    Frame(u64, Arc<[u8]>, OwnedSemaphorePermit),
    Event(Value),
    End(u64, &'static str, u64),
}

/// Corresponding completion events refer only to a recording-local number.
/// An action completing after a stop/restart cannot enter the next recording.
pub struct Operation {
    started: Instant,
    id: u64,
    source: &'static str,
    action: String,
}

pub struct Recorder {
    pub status: Status,
    clock: Instant,
    tx: Option<mpsc::Sender<Packet>>,
    writer: tokio::task::JoinHandle<Result<()>>,
    dimensions: (u32, u32),
    frame_slots: Arc<Semaphore>,
    dropped: u64,
    next_id: u64,
    commands: HashMap<String, Operation>,
}

fn folder(root: &Path) -> Result<tempfile::TempDir> {
    fs::create_dir_all(root)?;
    // SAFETY: localtime_r initializes the output on success and retains no pointers.
    let date = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut date = std::mem::MaybeUninit::uninit();
        ensure!(
            !libc::localtime_r(&now, date.as_mut_ptr()).is_null(),
            "Cannot read local time"
        );
        date.assume_init()
    };
    let prefix = format!(
        "{:04}-{:02}-{:02} {:02}.{:02}.{:02}-",
        date.tm_year + 1900,
        date.tm_mon + 1,
        date.tm_mday,
        date.tm_hour,
        date.tm_min,
        date.tm_sec
    );
    Ok(tempfile::Builder::new()
        .prefix(&prefix)
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in(root)?)
}

impl Recorder {
    pub fn start(
        root: &Path,
        platform: &'static str,
        dimensions: (u32, u32),
        first: Arc<[u8]>,
        on_failure: impl FnOnce(&str) + Send + 'static,
    ) -> Result<Self> {
        let dir = folder(root)?;
        let name = dir.path().file_name().unwrap().to_str().unwrap().to_owned();
        let clock = Instant::now();
        let status = Status {
            phase: Phase::Recording,
            started_at_ms: now_epoch_ms() as u64,
            name: name.clone(),
        };
        let (tx, rx) = mpsc::channel(QUEUE);
        let writer = tokio::task::spawn_blocking(move || {
            let result = write_session(dir, rx, platform, dimensions, first);
            if result.is_err() {
                on_failure(&name);
            }
            result
        });
        Ok(Self {
            status,
            clock,
            tx: Some(tx),
            writer,
            dimensions,
            frame_slots: Arc::new(Semaphore::new(FRAME_LIMIT)),
            dropped: 0,
            next_id: 0,
            commands: HashMap::new(),
        })
    }

    fn now(&self) -> u64 {
        self.clock.elapsed().as_millis() as u64
    }

    // Never stall the stream or a device command on disk I/O. Reserve capacity
    // for the timeline. A saturated event queue makes the recording fail explicitly.
    fn enqueue(&mut self, packet: Packet) {
        if let Some(tx) = &self.tx {
            if tx.try_send(packet).is_err() {
                self.tx = None;
            }
        }
    }

    pub fn frame(&mut self, jpeg: Arc<[u8]>, dimensions: (u32, u32)) {
        // Count only pending video frames. An action burst must not consume
        // the slots reserved for pictures, especially across a rotation.
        let Ok(slot) = self.frame_slots.clone().try_acquire_owned() else {
            self.dropped += 1;
            return;
        };
        let at = self.now();
        if self.dimensions != dimensions {
            self.dimensions = dimensions;
            self.enqueue(Packet::Event(
                json!({"t_ms":at,"source":"session","action":"resize",
                "width":dimensions.0,"height":dimensions.1}),
            ));
        }
        self.enqueue(Packet::Frame(at, jpeg, slot));
    }

    pub fn event(&mut self, source: &'static str, action: &'static str) {
        self.enqueue(Packet::Event(
            json!({"t_ms":self.now(),"source":source,"action":action}),
        ));
    }

    fn begin(&mut self, source: &'static str, action: &str, mut event: Value) -> Operation {
        self.next_id += 1;
        event["t_ms"] = self.now().into();
        event["source"] = source.into();
        event["action"] = action.into();
        event["status"] = "started".into();
        event["id"] = self.next_id.into();
        event["width"] = self.dimensions.0.into();
        event["height"] = self.dimensions.1.into();
        self.enqueue(Packet::Event(event));
        Operation {
            started: self.clock,
            id: self.next_id,
            source,
            action: action.to_owned(),
        }
    }

    pub fn input(&mut self, source: &'static str, action: PreviewAction) -> Operation {
        match action {
            PreviewAction::Tap { x, y } => self.begin(source, "tap", json!({"x":x,"y":y})),
            PreviewAction::Swipe {
                x,
                y,
                to_x,
                to_y,
                duration_ms,
            } => self.begin(
                source,
                "swipe",
                json!({"x":x, "y":y, "to_x":to_x, "to_y":to_y, "duration_ms":duration_ms}),
            ),
            PreviewAction::Key { key } => self.begin(source, "press", json!({"control":key})),
        }
    }

    pub fn install(&mut self) -> Operation {
        self.begin("user", "install_apk", json!({}))
    }

    pub fn complete(&mut self, op: Operation, success: bool) {
        if op.started == self.clock {
            let status = if success { "succeeded" } else { "failed" };
            self.enqueue(Packet::Event(json!({"t_ms":self.now(),"source":op.source,
                "action":op.action,"status":status,"id":op.id})));
        }
    }

    pub fn command(
        &mut self,
        id: &str,
        command: &ComputerCommand,
        geometry: GeometrySnapshot,
        cursor: Option<(u32, u32)>,
    ) {
        // Invalid commands carry a server-provided type. Never persist that string.
        let kind = match command {
            ComputerCommand::Invalid { .. } => "invalid",
            ComputerCommand::Click {
                button: Some(button),
                ..
            } if button.trim().eq_ignore_ascii_case("right") => "long_press",
            _ => command_type_name(command).trim_start_matches("computer."),
        };
        let op = self.begin("agent", kind, command_parameters(command, geometry, cursor));
        self.commands.insert(id.to_owned(), op);
    }

    pub fn result(&mut self, entry: &ActionLogEntry) {
        if let Some(op) = self.commands.remove(&entry.command_id) {
            self.complete(op, entry.status == "succeeded");
        }
    }

    pub async fn finish(mut self, reason: &'static str) -> Result<()> {
        self.enqueue(Packet::End(self.now().max(1), reason, self.dropped));
        drop(self.tx);
        self.writer.await?
    }
}

// Persist only numerical gesture parameters. Do not serialize arbitrary commands,
// key names, typed text, app identifiers, accessibility labels or drawing payloads.
fn command_parameters(
    command: &ComputerCommand,
    geometry: GeometrySnapshot,
    cursor: Option<(u32, u32)>,
) -> Value {
    use ComputerCommand::*;
    let mut data = json!({});
    let point = match command {
        Move { x, y } => Some((x, y)),
        Click { x, y, .. }
        | Drag { x, y }
        | Hold { x, y, .. }
        | Scroll { x, y, .. }
        | Fling { x, y, .. }
        | Pinch { x, y, .. }
        | LongPress { x, y, .. } => x.as_ref().zip(y.as_ref()),
        _ => None,
    };
    fn absolute(c: &Coord) -> Option<f64> {
        match c {
            Coord::Absolute { absolute: v } | Coord::Scalar(v) => Some(*v),
            Coord::Relative { .. } => None,
        }
    }
    fn number(c: &Coord) -> f64 {
        match c {
            Coord::Absolute { absolute: v }
            | Coord::Scalar(v)
            | Coord::Relative { relative: v } => *v,
        }
    }
    if matches!(
        command,
        Click {
            x: None,
            y: None,
            ..
        } | Drag { x: None, y: None }
            | Hold {
                x: None,
                y: None,
                key: None,
                ..
            }
            | Release { key: None, .. }
    ) {
        if let Some((vx, vy)) = cursor {
            data["x"] = (vx as f64 / geometry.video_w as f64).into();
            data["y"] = (vy as f64 / geometry.video_h as f64).into();
        }
    }
    if let Some((x, y)) = point {
        if let Some((x, y)) = absolute(x).zip(absolute(y)) {
            let (vx, vy) = geometry.map_point(x, y);
            data["x"] = (vx as f64 / geometry.video_w as f64).into();
            data["y"] = (vy as f64 / geometry.video_h as f64).into();
        } else {
            for (axis, c) in [("x", x), ("y", y)] {
                let key = if matches!(c, Coord::Relative { .. }) {
                    "relative"
                } else {
                    "absolute"
                };
                data[format!("wire_{axis}_{key}")] = number(c).into();
            }
        }
    }
    if let Scroll { dx, dy, .. } | Fling { dx, dy, .. } = command {
        if let Some(dx) = dx {
            data["dx"] = number(dx).into();
        }
        if let Some(dy) = dy {
            data["dy"] = number(dy).into();
        }
    }
    match command {
        Pinch {
            scale,
            span,
            duration_ms,
            ..
        } => {
            data["scale"] = json!(scale);
            data["span"] = json!(span);
            data["duration_ms"] = json!(duration_ms);
        }
        Press { key, name, .. } => {
            // Only navigation controls, never printable characters or arbitrary key names.
            if let Some(key) = key.as_ref().or(name.as_ref()) {
                if let Some(known) = [
                    "home",
                    "back",
                    "enter",
                    "escape",
                    "app_switch",
                    "tab",
                    "up",
                    "down",
                    "left",
                    "right",
                ]
                .iter()
                .find(|k| k.eq_ignore_ascii_case(key))
                {
                    data["control"] = json!(known);
                }
            }
        }
        LongPress { ms, .. } => data["duration_ms"] = json!(ms),
        Sleep { ms } => data["duration_ms"] = json!(ms),
        Fling { duration_ms, .. } => data["duration_ms"] = json!(duration_ms),
        _ => {}
    }
    data
}

fn new_file(path: &Path) -> std::io::Result<File> {
    File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

fn write_session(
    dir: tempfile::TempDir,
    mut rx: mpsc::Receiver<Packet>,
    platform: &str,
    (width, height): (u32, u32),
    first: Arc<[u8]>,
) -> Result<()> {
    let path = dir.path();
    let mut movie = MovieWriter::new(&path.join("screen.mp4"))?;
    movie.append(&first, 0)?;
    drop(first);
    let mut events = new_file(&path.join("actions.jsonl"))?;
    writeln!(
        events,
        "{}",
        json!({"t_ms":0,"source":"session","action":"start",
        "platform":platform,"width":width,"height":height})
    )?;
    loop {
        match rx
            .blocking_recv()
            .context("Recording ended without a stop event")?
        {
            Packet::Frame(ms, jpeg, _slot) => movie.append(&jpeg, ms)?,
            Packet::Event(event) => writeln!(events, "{event}")?,
            Packet::End(ms, reason, dropped) => {
                writeln!(
                    events,
                    "{}",
                    json!({"t_ms":ms,"source":"session","action":reason,
                    "dropped_frames":dropped})
                )?;
                events.sync_all()?;
                movie.finish(ms)?;
                break;
            }
        }
    }
    // Keep the video and log even if creating the optional offline player fails.
    let path = dir.keep();
    write_replay(&path)
}

fn write_replay(path: &Path) -> Result<()> {
    let (head, tail) = REPLAY
        .split_once("__SKYPHONE_EVENTS__")
        .expect("missing replay template marker");
    let events = BufReader::new(File::open(path.join("actions.jsonl"))?);
    let mut page = BufWriter::new(new_file(&path.join("replay.html"))?);
    write!(page, "{head}[")?;
    for (index, line) in events.lines().enumerate() {
        if index > 0 {
            page.write_all(b",")?;
        }
        page.write_all(line?.replace('<', "\\u003c").as_bytes())?;
    }
    write!(page, "]{tail}")?;
    page.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::encode_jpeg_rgb;

    fn frame(width: u32, height: u32) -> Arc<[u8]> {
        encode_jpeg_rgb(width, height, &vec![120; (width * height * 3) as usize])
            .unwrap()
            .into()
    }

    fn read_events(dir: &Path) -> Vec<Value> {
        fs::read_to_string(dir.join("actions.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[tokio::test]
    async fn screen_actions_and_results_share_a_private_replay_without_text() {
        let tmp = tempfile::tempdir().unwrap();
        let mut rec =
            Recorder::start(tmp.path(), "ios", (160, 320), frame(160, 320), |_| {}).unwrap();
        let dir = tmp.path().join(&rec.status.name);
        let geometry = GeometrySnapshot::new(320, 640, 160, 320, 1);
        let canary = "SYNTHETIC-INPUT</script>";
        let tap = rec.input("mouse", PreviewAction::Tap { x: 0.5, y: 0.25 });
        rec.command(
            "click",
            &ComputerCommand::Click {
                button: None,
                x: None,
                y: None,
            },
            geometry,
            Some((40, 160)),
        );
        rec.complete(tap, true);
        for (id, command) in [
            (
                canary,
                ComputerCommand::Text {
                    text: canary.into(),
                },
            ),
            (
                "bad",
                ComputerCommand::Invalid {
                    command_type: canary.into(),
                    reason: canary.into(),
                },
            ),
            (
                "key",
                ComputerCommand::Press {
                    key: Some(canary.into()),
                    name: None,
                    character: Some(canary.into()),
                },
            ),
            ("app", ComputerCommand::LaunchApp { app: canary.into() }),
            (
                "draw",
                ComputerCommand::Drawing {
                    payload: json!({"data":canary}),
                },
            ),
        ] {
            rec.command(id, &command, geometry, None);
        }
        rec.result(&ActionLogEntry {
            command_id: "click".into(),
            command_type: canary.into(),
            status: "failed".into(),
            timestamp_ms: 17.,
        });
        let swipe = rec.input(
            "mouse",
            PreviewAction::Swipe {
                x: 0.0,
                y: 0.5,
                to_x: 0.8,
                to_y: 0.5,
                duration_ms: 320,
            },
        );
        rec.complete(swipe, true);
        let key = rec.input(
            "mouse",
            PreviewAction::Key {
                key: skyphone::skydive::PreviewKey::Home,
            },
        );
        rec.complete(key, true);
        rec.frame(frame(320, 160), (320, 160));
        rec.finish("privacy").await.unwrap();
        let events = read_events(&dir);
        assert_eq!(events[0]["action"], "start");
        assert_eq!(
            (events[1]["x"].as_f64(), events[1]["y"].as_f64()),
            (Some(0.5), Some(0.25))
        );
        assert_eq!(
            (events[2]["x"].as_f64(), events[2]["y"].as_f64()),
            (Some(0.25), Some(0.5))
        );
        assert_eq!(events[1]["id"], events[3]["id"]);
        assert_eq!(events[3]["status"], "succeeded");
        assert!(events.iter().any(|e| e["action"] == "swipe"
            && e["to_x"] == 0.8
            && e["to_y"] == 0.5
            && e["duration_ms"] == 320
            && e["width"] == 160
            && e["height"] == 320));
        assert!(events
            .iter()
            .any(|e| e["action"] == "press" && e["control"] == "home"));
        assert!(events.iter().any(|e| e["action"] == "click"
            && e["status"] == "failed"
            && e["id"] == events[2]["id"]));
        assert!(events
            .iter()
            .any(|e| e["action"] == "resize" && e["width"] == 320));
        assert_eq!(events.last().unwrap()["action"], "privacy");
        assert!(events
            .windows(2)
            .all(|p| p[0]["t_ms"].as_u64() <= p[1]["t_ms"].as_u64()));
        assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o700);
        for file in ["screen.mp4", "replay.html", "actions.jsonl"] {
            let m = dir.join(file).metadata().unwrap();
            assert!(m.len() > 0);
            assert_eq!(m.permissions().mode() & 0o777, 0o600);
        }
        let page = fs::read_to_string(dir.join("replay.html")).unwrap();
        assert!(!page.contains(canary));
        assert!(!page.contains("__SKYPHONE_EVENTS__"));
        let (_, data) = page.split_once("id=\"events\">").unwrap();
        let (data, _) = data.split_once("</script>").unwrap();
        assert_eq!(serde_json::from_str::<Vec<Value>>(data).unwrap(), events);
    }

    #[tokio::test]
    async fn sessions_cannot_share_actions_or_files_after_a_restart() {
        let tmp = tempfile::tempdir().unwrap();
        let start =
            || Recorder::start(tmp.path(), "android", (160, 320), frame(160, 320), |_| {}).unwrap();
        let mut old = start();
        let first = tmp.path().join(&old.status.name);
        let pending = old.install();
        old.finish("disconnect").await.unwrap();
        let mut next = start();
        let second = tmp.path().join(&next.status.name);
        next.complete(pending, true);
        next.finish("stop").await.unwrap();
        assert_ne!(first, second);
        assert_eq!(read_events(&first)[1]["action"], "install_apk");
        assert_eq!(read_events(&first)[2]["action"], "disconnect");
        let actions = read_events(&second);
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[1]["action"], "stop");
    }

    #[tokio::test]
    async fn bad_frame_discards_partial_movie_and_timeline_before_reporting_failure() {
        // The session owns the output directory. AVAssetWriter can still be
        // cancelling in the background when the UI learns of the failure.
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_owned();
        let (tx, still_exists) = tokio::sync::oneshot::channel();
        let mut rec = Recorder::start(
            tmp.path(),
            "ios",
            (160, 320),
            frame(160, 320),
            move |name| {
                tx.send(root.join(name).try_exists().unwrap()).unwrap();
            },
        )
        .unwrap();
        rec.frame(frame(160, 320), (160, 320));
        rec.event("user", "instruction");
        rec.frame(Arc::from(b"bad image".as_slice()), (160, 320));
        let err = rec.finish("stop").await.unwrap_err();
        assert_eq!(err.to_string(), "Cannot write screen frame to MP4");
        assert!(!still_exists.await.unwrap());
    }

    #[tokio::test]
    async fn encoder_failure_clears_recording_and_discards_incomplete_output() {
        let tmp = tempfile::tempdir().unwrap();
        let (tx, rx) = tokio::sync::oneshot::channel();
        let rec = Recorder::start(
            tmp.path(),
            "android",
            (160, 320),
            Arc::from(b"broken".as_slice()),
            move |name| {
                tx.send(name.to_owned()).unwrap();
            },
        )
        .unwrap();
        assert_eq!(rx.await.unwrap(), rec.status.name);
        assert!(rec.finish("stop").await.is_err());
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
    }

    #[test]
    fn replay_escapes_markup_without_changing_the_event() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join("actions.jsonl"),
            r#"{"action":"</script><script>bad()"}"#,
        )
        .unwrap();
        write_replay(tmp.path()).unwrap();
        let html = fs::read_to_string(tmp.path().join("replay.html")).unwrap();
        assert!(!html.contains("</script><script>bad()"));
        assert!(html.contains(r#"\u003c/script>\u003cscript>bad()"#));
    }
}
