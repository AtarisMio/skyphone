use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use tokio::io::AsyncWriteExt;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::mpsc;

use crate::geometry::GeometryTracker;
use crate::skydive::events::{ComputerCommand, Coord};

pub const TYPE_INJECT_KEYCODE: u8 = 0;
pub const TYPE_INJECT_TEXT: u8 = 1;
pub const TYPE_INJECT_TOUCH_EVENT: u8 = 2;
pub const TYPE_SET_CLIPBOARD: u8 = 9;
pub const TYPE_SET_DISPLAY_POWER: u8 = 10;
pub const TYPE_RESET_VIDEO: u8 = 17;

pub const ACTION_DOWN: u8 = 0;
pub const ACTION_UP: u8 = 1;
pub const ACTION_MOVE: u8 = 2;
pub const POINTER_ID_GENERIC_FINGER: i64 = -2;
pub const INJECT_TEXT_MAX_BYTES: usize = 300;
pub const KEYCODE_PASTE: u32 = 279;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchAction {
    Down,
    Up,
    Move,
}

impl TouchAction {
    fn code(self) -> u8 {
        match self {
            Self::Down => ACTION_DOWN,
            Self::Up => ACTION_UP,
            Self::Move => ACTION_MOVE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Down,
    Up,
}

pub fn encode_touch(action: TouchAction, x: u32, y: u32, screen_w: u32, screen_h: u32) -> [u8; 32] {
    let w = screen_w.clamp(1, u16::MAX as u32);
    let h = screen_h.clamp(1, u16::MAX as u32);
    let cx = x.min(w - 1);
    let cy = y.min(h - 1);
    let pressure: u16 = if action == TouchAction::Up { 0 } else { 0xFFFF };
    let mut pkt = [0u8; 32];
    pkt[0] = TYPE_INJECT_TOUCH_EVENT;
    pkt[1] = action.code();
    pkt[2..10].copy_from_slice(&POINTER_ID_GENERIC_FINGER.to_be_bytes());
    pkt[10..14].copy_from_slice(&cx.to_be_bytes());
    pkt[14..18].copy_from_slice(&cy.to_be_bytes());
    pkt[18..20].copy_from_slice(&(w as u16).to_be_bytes());
    pkt[20..22].copy_from_slice(&(h as u16).to_be_bytes());
    pkt[22..24].copy_from_slice(&pressure.to_be_bytes());
    pkt
}

pub fn encode_key(action: KeyAction, keycode: u32) -> [u8; 14] {
    let mut pkt = [0u8; 14];
    pkt[0] = TYPE_INJECT_KEYCODE;
    pkt[1] = match action {
        KeyAction::Down => ACTION_DOWN,
        KeyAction::Up => ACTION_UP,
    };
    pkt[2..6].copy_from_slice(&keycode.to_be_bytes());
    pkt
}

pub fn encode_text(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut pkt = Vec::with_capacity(5 + bytes.len());
    pkt.push(TYPE_INJECT_TEXT);
    pkt.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    pkt.extend_from_slice(bytes);
    pkt
}

/// scrcpy v5.1 TYPE_SET_CLIPBOARD: type(u8), sequence(i64), paste(u8), len(u32 BE), utf8.
pub fn encode_set_clipboard(text: &str, paste: bool) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut pkt = Vec::with_capacity(14 + bytes.len());
    pkt.push(TYPE_SET_CLIPBOARD);
    pkt.extend_from_slice(&0i64.to_be_bytes());
    pkt.push(u8::from(paste));
    pkt.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    pkt.extend_from_slice(bytes);
    pkt
}

pub fn encode_reset_video() -> [u8; 1] {
    [TYPE_RESET_VIDEO]
}

pub fn encode_set_display_power(on: bool) -> [u8; 2] {
    [TYPE_SET_DISPLAY_POWER, u8::from(on)]
}

pub fn split_text_chunks(text: &str, max_bytes: usize) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut chunks = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    while start < bytes.len() {
        let mut end = (start + max_bytes).min(bytes.len());
        while end > start && !text.is_char_boundary(end) {
            end -= 1;
        }
        if end == start {
            end = (start + 1..=bytes.len())
                .find(|&i| text.is_char_boundary(i))
                .unwrap_or(bytes.len());
        }
        chunks.push(&text[start..end]);
        start = end;
    }
    chunks
}

pub fn map_keycode(name: &str) -> Option<u32> {
    let normalized = name.trim().to_ascii_lowercase().replace(['_', '-'], "");
    match normalized.as_str() {
        "enter" | "return" => Some(66),
        "backspace" | "delete" | "del" => Some(67),
        "escape" | "esc" | "back" => Some(4),
        "home" => Some(3),
        "tab" => Some(61),
        "space" | "spacebar" => Some(62),
        "up" | "arrowup" => Some(19),
        "down" | "arrowdown" => Some(20),
        "left" | "arrowleft" => Some(21),
        "right" | "arrowright" => Some(22),
        "paste" => Some(KEYCODE_PASTE),
        _ => None,
    }
}

enum ControlMsg {
    Packets(Vec<Vec<u8>>),
    Touch(TouchAction, u32, u32, u32, u32),
    Scroll {
        x: f64,
        y: f64,
        dx: f64,
        dy: f64,
        screen_w: u32,
        screen_h: u32,
    },
    PasteText(String),
    Sleep(Duration),
}

#[derive(Clone)]
pub struct ControlHandle {
    tx: mpsc::UnboundedSender<ControlMsg>,
}

impl ControlHandle {
    pub fn new(writer: OwnedWriteHalf) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel::<ControlMsg>();
        tokio::spawn(async move {
            let mut writer = writer;
            while let Some(msg) = rx.recv().await {
                let res = match msg {
                    ControlMsg::Packets(pkts) => {
                        let mut r = Ok(());
                        for p in pkts {
                            if let Err(e) = writer.write_all(&p).await {
                                r = Err(e);
                                break;
                            }
                        }
                        r
                    }
                    ControlMsg::Touch(action, x, y, w, h) => {
                        let pkt = encode_touch(action, x, y, w, h);
                        writer.write_all(&pkt).await
                    }
                    ControlMsg::Scroll {
                        x,
                        y,
                        dx,
                        dy,
                        screen_w,
                        screen_h,
                    } => {
                        let mut r = Ok(());
                        for i in 0..=10 {
                            let t = i as f64 / 10.0;
                            let ix = (x - dx * t).round().clamp(0.0, (screen_w - 1) as f64) as u32;
                            let iy = (y - dy * t).round().clamp(0.0, (screen_h - 1) as f64) as u32;
                            let action = if i == 0 {
                                TouchAction::Down
                            } else if i == 10 {
                                TouchAction::Up
                            } else {
                                TouchAction::Move
                            };
                            let pkt = encode_touch(action, ix, iy, screen_w, screen_h);
                            if let Err(e) = writer.write_all(&pkt).await {
                                r = Err(e);
                                break;
                            }
                            if i < 10 {
                                tokio::time::sleep(Duration::from_millis(15)).await;
                            }
                        }
                        r
                    }
                    ControlMsg::PasteText(text) => {
                        let pkt = encode_set_clipboard(&text, false);
                        let mut r = writer.write_all(&pkt).await;
                        if r.is_ok() {
                            tokio::time::sleep(Duration::from_millis(50)).await;
                            let down = encode_key(KeyAction::Down, KEYCODE_PASTE);
                            let up = encode_key(KeyAction::Up, KEYCODE_PASTE);
                            r = writer.write_all(&down).await;
                            if r.is_ok() {
                                r = writer.write_all(&up).await;
                            }
                        }
                        r
                    }
                    ControlMsg::Sleep(dur) => {
                        tokio::time::sleep(dur).await;
                        Ok(())
                    }
                };
                if let Err(e) = res {
                    tracing::warn!("scrcpy control channel write failed: {e}");
                    break;
                }
            }
            let _ = writer.shutdown().await;
        });
        Self { tx }
    }

    pub fn request_keyframe(&self) -> Result<()> {
        self.tx
            .send(ControlMsg::Packets(vec![encode_reset_video().to_vec()]))
            .context("control channel closed")
    }

    pub fn turn_display_on(&self) -> Result<()> {
        self.tx
            .send(ControlMsg::Packets(vec![
                encode_set_display_power(true).to_vec(),
                encode_reset_video().to_vec(),
            ]))
            .context("control channel closed")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CursorState {
    pub wire_x: f64,
    pub wire_y: f64,
    pub dragging: bool,
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            wire_x: 0.0,
            wire_y: 0.0,
            dragging: false,
        }
    }
}

pub struct ActionExecutor {
    control: ControlHandle,
    geometry: Arc<GeometryTracker>,
    pub cursor: CursorState,
}

impl ActionExecutor {
    pub fn new(control: ControlHandle, geometry: Arc<GeometryTracker>) -> Self {
        let snap = geometry.load();
        let cursor = CursorState {
            wire_x: snap.wire_w as f64 / 2.0,
            wire_y: snap.wire_h as f64 / 2.0,
            dragging: false,
        };
        Self {
            control,
            geometry,
            cursor,
        }
    }

    pub fn request_keyframe(&self) -> Result<()> {
        self.control.request_keyframe()
    }

    pub fn control_turn_on(&self) -> Result<()> {
        self.control.turn_display_on()
    }

    fn coord_value(c: &Coord) -> (Option<f64>, bool) {
        match c {
            Coord::Absolute { absolute } => (Some(*absolute), false),
            Coord::Relative { relative } => (Some(*relative), true),
            Coord::Scalar(v) => (Some(*v), false),
        }
    }

    /// Applies one command using a single consistent GeometrySnapshot.
    pub fn execute(&mut self, cmd: &ComputerCommand) -> Result<(), String> {
        let snap = self.geometry.load();
        match cmd {
            ComputerCommand::Move { x, y } => {
                let (xv, x_rel) = Self::coord_value(x);
                let (yv, y_rel) = Self::coord_value(y);
                if let Some(v) = xv {
                    if x_rel {
                        self.cursor.wire_x += v;
                    } else {
                        self.cursor.wire_x = v;
                    }
                }
                if let Some(v) = yv {
                    if y_rel {
                        self.cursor.wire_y += v;
                    } else {
                        self.cursor.wire_y = v;
                    }
                }
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                self.cursor.wire_x = vx as f64 * snap.wire_w as f64 / snap.video_w as f64;
                self.cursor.wire_y = vy as f64 * snap.wire_h as f64 / snap.video_h as f64;
                if self.cursor.dragging {
                    self.control
                        .tx
                        .send(ControlMsg::Touch(
                            TouchAction::Move,
                            vx,
                            vy,
                            snap.video_w,
                            snap.video_h,
                        ))
                        .map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Click { x, y, .. } => {
                if let Some(x) = x {
                    let (v, rel) = Self::coord_value(x);
                    if let Some(v) = v {
                        self.cursor.wire_x = if rel { self.cursor.wire_x + v } else { v };
                    }
                }
                if let Some(y) = y {
                    let (v, rel) = Self::coord_value(y);
                    if let Some(v) = v {
                        self.cursor.wire_y = if rel { self.cursor.wire_y + v } else { v };
                    }
                }
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                self.control
                    .tx
                    .send(ControlMsg::Packets(vec![
                        encode_touch(TouchAction::Down, vx, vy, snap.video_w, snap.video_h)
                            .to_vec(),
                        encode_touch(TouchAction::Up, vx, vy, snap.video_w, snap.video_h).to_vec(),
                    ]))
                    .map_err(|e| e.to_string())?;
            }
            ComputerCommand::Drag { x, y } => {
                if let Some(x) = x {
                    if let (Some(v), rel) = Self::coord_value(x) {
                        self.cursor.wire_x = if rel { self.cursor.wire_x + v } else { v };
                    }
                }
                if let Some(y) = y {
                    if let (Some(v), rel) = Self::coord_value(y) {
                        self.cursor.wire_y = if rel { self.cursor.wire_y + v } else { v };
                    }
                }
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                self.cursor.dragging = true;
                self.control
                    .tx
                    .send(ControlMsg::Touch(
                        TouchAction::Down,
                        vx,
                        vy,
                        snap.video_w,
                        snap.video_h,
                    ))
                    .map_err(|e| e.to_string())?;
            }
            ComputerCommand::Release => {
                if self.cursor.dragging {
                    self.cursor.dragging = false;
                    let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                    self.control
                        .tx
                        .send(ControlMsg::Touch(
                            TouchAction::Up,
                            vx,
                            vy,
                            snap.video_w,
                            snap.video_h,
                        ))
                        .map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Scroll { dx, dy, .. } => {
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                let raw_dx = dx
                    .as_ref()
                    .map(Self::coord_value)
                    .and_then(|v| v.0)
                    .unwrap_or(0.0);
                let raw_dy = dy
                    .as_ref()
                    .map(Self::coord_value)
                    .and_then(|v| v.0)
                    .unwrap_or(0.0);
                let (sdx, sdy) = snap.map_delta(raw_dx, raw_dy);
                self.control
                    .tx
                    .send(ControlMsg::Scroll {
                        x: vx as f64,
                        y: vy as f64,
                        dx: sdx,
                        dy: sdy,
                        screen_w: snap.video_w,
                        screen_h: snap.video_h,
                    })
                    .map_err(|e| e.to_string())?;
            }
            ComputerCommand::Sleep { ms } => {
                let ms = ms.unwrap_or(0.0).clamp(0.0, 30_000.0);
                if ms > 0.0 {
                    self.control
                        .tx
                        .send(ControlMsg::Sleep(Duration::from_millis(ms as u64)))
                        .map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Press { key, name } => {
                let k = key.as_deref().or(name.as_deref()).unwrap_or("");
                if let Some(kc) = map_keycode(k) {
                    self.control
                        .tx
                        .send(ControlMsg::Packets(vec![
                            encode_key(KeyAction::Down, kc).to_vec(),
                            encode_key(KeyAction::Up, kc).to_vec(),
                        ]))
                        .map_err(|e| e.to_string())?;
                } else if k.chars().count() == 1 {
                    self.send_text(k).map_err(|e| e.to_string())?;
                } else {
                    tracing::debug!("ignoring unmapped key '{k}'");
                }
            }
            ComputerCommand::Text { text } => {
                if !text.is_empty() {
                    self.send_text(text).map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Stop | ComputerCommand::Wait | ComputerCommand::Unknown => {}
        }
        Ok(())
    }

    fn send_text(&self, text: &str) -> anyhow::Result<()> {
        if text.is_ascii() {
            let pkts: Vec<Vec<u8>> = split_text_chunks(text, INJECT_TEXT_MAX_BYTES)
                .into_iter()
                .map(encode_text)
                .collect();
            if !pkts.is_empty() {
                self.tx_send(ControlMsg::Packets(pkts))?;
            }
        } else {
            self.tx_send(ControlMsg::PasteText(text.to_owned()))?;
        }
        Ok(())
    }

    fn tx_send(&self, msg: ControlMsg) -> anyhow::Result<()> {
        self.control.tx.send(msg).context("control channel closed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_packet_32b_byte_exact() {
        let down = encode_touch(TouchAction::Down, 330, 969, 480, 1056);
        let expected: [u8; 32] = [
            2, 0, // type=TOUCH, action=DOWN
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe, // pointer_id = -2
            0, 0, 0x01, 0x4a, // x = 330
            0, 0, 0x03, 0xc9, // y = 969
            0x01, 0xe0, // screen_w = 480
            0x04, 0x20, // screen_h = 1056
            0xff, 0xff, // pressure = 0xFFFF
            0, 0, 0, 0, // action_button = 0
            0, 0, 0, 0, // buttons = 0
        ];
        assert_eq!(down, expected);

        let up = encode_touch(TouchAction::Up, 330, 969, 480, 1056);
        assert_eq!(up[1], ACTION_UP);
        assert_eq!(&up[22..24], &[0, 0]);
        assert_eq!(&up[2..22], &expected[2..22]);

        let mv = encode_touch(TouchAction::Move, 9999, 9999, 480, 1056);
        assert_eq!(mv[1], ACTION_MOVE);
        assert_eq!(&mv[10..14], &479u32.to_be_bytes());
        assert_eq!(&mv[14..18], &1055u32.to_be_bytes());
        assert_eq!(&mv[22..24], &[0xff, 0xff]);
    }

    #[test]
    fn key_text_clipboard_and_reset_packets() {
        let k_down = encode_key(KeyAction::Down, 66);
        assert_eq!(k_down, [0, 0, 0, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 0]);
        let k_up = encode_key(KeyAction::Up, 66);
        assert_eq!(k_up[1], 1);

        let txt = encode_text("hi");
        assert_eq!(txt, [1, 0, 0, 0, 2, b'h', b'i']);

        let clip = encode_set_clipboard("你好", false);
        let mut expected = vec![9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6];
        expected.extend_from_slice("你好".as_bytes());
        assert_eq!(clip, expected);

        assert_eq!(encode_reset_video(), [17]);
        assert_eq!(encode_set_display_power(true), [10, 1]);
        assert_eq!(encode_set_display_power(false), [10, 0]);
        assert_eq!(map_keycode("enter"), Some(66));
        assert_eq!(map_keycode("backspace"), Some(67));
        assert_eq!(map_keycode("delete"), Some(67));
        assert_eq!(map_keycode("escape"), Some(4));
        assert_eq!(map_keycode("home"), Some(3));
        assert_eq!(map_keycode("tab"), Some(61));
        assert_eq!(map_keycode("paste"), Some(279));

        let long = "a".repeat(700);
        let chunks = split_text_chunks(&long, 300);
        assert_eq!(
            chunks.iter().map(|s| s.len()).collect::<Vec<_>>(),
            vec![300, 300, 100]
        );
        let repeated = "中".repeat(150);
        let utf8_chunks = split_text_chunks(&repeated, 300);
        assert!(utf8_chunks.iter().all(|s| s.len() <= 300));
        assert_eq!(utf8_chunks.concat(), repeated);
    }
}
