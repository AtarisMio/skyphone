use std::io::Cursor;
use std::time::{Duration, Instant};

use image::codecs::jpeg::JpegEncoder;
use image::ImageFormat;
use openh264::decoder::{Decoder, DecoderConfig};
use openh264::formats::YUVSource;
use openh264::OpenH264API;
use skyphone::scrcpy::VideoCodec;
use skyphone::skydive::EncodedVideoFrame;

const MIN_FRAME_INTERVAL: Duration = Duration::from_millis(45);
const PREVIEW_MAX_LONG_EDGE: u32 = 1056;

#[derive(Debug, Clone)]
pub struct DecodedPreview {
    pub width: u32,
    pub height: u32,
    pub jpeg: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewPacing {
    // scrcpy already caps the USB stream at 24 fps. A second 45 ms gate
    // would discard alternate frames arriving 41.7 ms apart.
    Source,
    Throttled,
}

/// Stateful preview decoder shared by Android (scrcpy H.264 Annex-B) and iOS (WDA MJPEG / PNG).
pub struct PreviewDecoder {
    pacing: PreviewPacing,
    h264: Option<Decoder>,
    last_size: Option<(u32, u32)>,
    last_emit: Option<Instant>,
    rgb_buf: Vec<u8>,
}

impl PreviewDecoder {
    fn new(pacing: PreviewPacing) -> Self {
        Self {
            pacing,
            h264: None,
            last_size: None,
            last_emit: None,
            rgb_buf: Vec::new(),
        }
    }

    fn accept_encoded(&mut self, frame: EncodedVideoFrame, render: bool) -> Option<DecodedPreview> {
        if frame.codec != VideoCodec::H264 {
            return None;
        }
        if self.h264.is_none() {
            let cfg = DecoderConfig::new();
            self.h264 = Decoder::with_api_config(OpenH264API::from_source(), cfg).ok();
        }
        let decoder = self.h264.as_mut()?;
        let mut out = None;
        match decoder.decode(&frame.data) {
            Ok(Some(yuv)) => {
                let (w, h) = yuv.dimensions();
                let (w, h) = (w as u32, h as u32);
                if w == 0 || h == 0 {
                    return None;
                }
                self.last_size = Some((w, h));
                // Decode every reference, but only convert the newest frame to
                // RGB/JPEG. Encoding obsolete frames can starve the decoder.
                if !render
                    || !self
                        .pacing
                        .should_emit(&mut self.last_emit, Instant::now(), frame.keyframe)
                {
                    return None;
                }
                self.rgb_buf.resize(yuv.rgb8_len(), 0);
                yuv.write_rgb8(&mut self.rgb_buf);
                if let Some(jpeg) = encode_jpeg_rgb(w, h, &self.rgb_buf) {
                    out = Some(DecodedPreview {
                        width: w,
                        height: h,
                        jpeg,
                    });
                }
            }
            Ok(None) => {}
            Err(_) => {
                // Reset decoder on bitstream discontinuity (e.g. encoder restart / rotation).
                self.h264 = None;
            }
        }
        out
    }

    pub fn accept_image(&mut self, bytes: &[u8], is_jpeg: bool) -> Option<DecodedPreview> {
        self.accept_image_at(bytes, is_jpeg, Instant::now())
    }

    fn accept_image_at(
        &mut self,
        bytes: &[u8],
        is_jpeg: bool,
        now: Instant,
    ) -> Option<DecodedPreview> {
        if bytes.len() > 16 * 1024 * 1024 {
            return None;
        }
        if !self.pacing.should_emit(&mut self.last_emit, now, false) {
            return None;
        }
        let format = if is_jpeg {
            ImageFormat::Jpeg
        } else {
            ImageFormat::Png
        };
        let reader = image::ImageReader::with_format(Cursor::new(bytes), format);
        let img = reader.decode().ok()?.to_rgb8();
        let (src_w, src_h) = img.dimensions();
        let (dst_w, dst_h) =
            skyphone::geometry::compute_stream_size(src_w, src_h, PREVIEW_MAX_LONG_EDGE);
        let resized = if (src_w, src_h) == (dst_w, dst_h) {
            img
        } else {
            image::imageops::resize(&img, dst_w, dst_h, image::imageops::FilterType::Triangle)
        };
        let jpeg = encode_jpeg_rgb(dst_w, dst_h, resized.as_raw())?;
        Some(DecodedPreview {
            width: dst_w,
            height: dst_h,
            jpeg,
        })
    }
}

impl PreviewPacing {
    fn should_emit(self, last_emit: &mut Option<Instant>, now: Instant, keyframe: bool) -> bool {
        if self == Self::Source {
            return true;
        }
        if !keyframe
            && last_emit
                .is_some_and(|last| now.saturating_duration_since(last) < MIN_FRAME_INTERVAL)
        {
            return false;
        }
        *last_emit = Some(now);
        true
    }
}

pub fn encode_jpeg_rgb(width: u32, height: u32, rgb: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((width as usize * height as usize) / 4);
    let mut encoder = JpegEncoder::new_with_quality(&mut out, 78);
    encoder
        .encode(rgb, width, height, image::ExtendedColorType::Rgb8)
        .ok()?;
    Some(out)
}

/// Keep H.264 reference frames in order without blocking the video reader.
/// Independently decodable images can replace the entire queue.
#[derive(Clone)]
pub struct PreviewMailbox {
    slot: std::sync::Arc<std::sync::Mutex<PreviewQueue>>,
    ready: std::sync::mpsc::SyncSender<()>,
}

#[derive(Default)]
struct PreviewQueue {
    frames: std::collections::VecDeque<PreviewSlot>,
    needs_keyframe: bool,
}

enum PreviewSlot {
    H264(EncodedVideoFrame),
    Image(Vec<u8>, bool),
}

impl PreviewQueue {
    fn push(&mut self, frame: PreviewSlot) -> bool {
        if !matches!(&frame, PreviewSlot::H264(f) if !f.keyframe) {
            self.frames.clear();
            self.needs_keyframe = false;
        } else if self.needs_keyframe || self.frames.len() >= 12 {
            // A gap breaks the reference chain. Resume at the next IDR.
            self.frames.clear();
            self.needs_keyframe = true;
            return false;
        }
        self.frames.push_back(frame);
        true
    }
}

impl PreviewMailbox {
    pub fn needs_keyframe(&self) -> bool {
        self.slot.lock().unwrap().needs_keyframe
    }

    fn push(&self, frame: PreviewSlot) {
        if !self.slot.lock().unwrap().push(frame) {
            return;
        }
        // A pending notification already covers the newest frame.
        let _ = self.ready.try_send(());
    }

    pub fn push_h264(&self, frame: EncodedVideoFrame) {
        self.push(PreviewSlot::H264(frame));
    }

    pub fn push_image(&self, bytes: &[u8], is_jpeg: bool) {
        self.push(PreviewSlot::Image(bytes.to_vec(), is_jpeg));
    }
}

pub fn spawn_preview_worker<F>(pacing: PreviewPacing, mut on_frame: F) -> PreviewMailbox
where
    F: FnMut(DecodedPreview) + Send + 'static,
{
    let (ready, notifications) = std::sync::mpsc::sync_channel(1);
    let slot = std::sync::Arc::new(std::sync::Mutex::new(PreviewQueue::default()));
    let mailbox = PreviewMailbox {
        slot: slot.clone(),
        ready,
    };
    std::thread::spawn(move || {
        let mut decoder = PreviewDecoder::new(pacing);
        while notifications.recv().is_ok() {
            loop {
                let (item, latest) = {
                    let mut queue = slot.lock().unwrap();
                    let Some(item) = queue.frames.pop_front() else {
                        break;
                    };
                    (item, queue.frames.is_empty())
                };
                let next = match item {
                    PreviewSlot::H264(frame) => decoder.accept_encoded(frame, latest),
                    PreviewSlot::Image(bytes, is_jpeg) => decoder.accept_image(&bytes, is_jpeg),
                };
                if let Some(frame) = next {
                    on_frame(frame);
                }
            }
        }
    });
    mailbox
}

#[cfg(test)]
mod tests {
    use super::*;
    use openh264::encoder::{Encoder, EncoderConfig};
    use openh264::formats::{RgbSliceU8, YUVBuffer};

    #[test]
    fn usb_preview_keeps_each_scrcpy_frame_and_other_streams_keep_their_gate() {
        let fps = u64::from(skyphone::reconnect::StreamTier::USB_DEFAULT.fps);
        let start = Instant::now();
        let mut usb = None;
        for i in 0..fps {
            let now = start + Duration::from_nanos(i * 1_000_000_000 / fps);
            assert!(PreviewPacing::Source.should_emit(&mut usb, now, i == 0));
        }

        let mut limited = Some(start);
        let soon = start + Duration::from_millis(30);
        assert!(!PreviewPacing::Throttled.should_emit(&mut limited, soon, false));
        assert!(PreviewPacing::Throttled.should_emit(&mut limited, soon, true));
        assert!(PreviewPacing::Throttled.should_emit(
            &mut limited,
            soon + MIN_FRAME_INTERVAL,
            false
        ));
    }

    #[test]
    fn preview_exits_when_last_sender_is_dropped() {
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let mailbox = spawn_preview_worker(PreviewPacing::Source, move |_| {
            let _ = &tx;
        });
        let other = mailbox.clone();
        drop(mailbox);
        assert!(matches!(
            rx.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        ));
        drop(other);
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(3)),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
        );
    }

    fn gradient_rgb(w: usize, h: usize) -> Vec<u8> {
        let mut out = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 3;
                out[i] = (x * 255 / w.max(1)) as u8;
                out[i + 1] = (y * 255 / h.max(1)) as u8;
                out[i + 2] = 96;
            }
        }
        out
    }

    #[test]
    fn overflow_discards_the_broken_chain_and_requests_a_keyframe_until_recovery() {
        let mut queue = PreviewQueue::default();
        let h264 = |keyframe| {
            PreviewSlot::H264(EncodedVideoFrame {
                codec: VideoCodec::H264,
                keyframe,
                data: Default::default(),
            })
        };
        for i in 0..12 {
            assert!(queue.push(h264(i == 0)));
        }
        assert!(!queue.push(h264(false)));
        assert!(queue.needs_keyframe);
        assert!(queue.frames.is_empty());
        assert!(!queue.push(h264(false)));
        assert!(queue.push(h264(true)));
        assert!(!queue.needs_keyframe);
        assert!(queue.push(h264(false)));
        assert_eq!(queue.frames.len(), 2);
    }

    #[test]
    fn queued_reference_frame_is_decoded_without_emitting_an_obsolete_jpeg() {
        let (w, h) = (160, 320);
        let rgb = gradient_rgb(w, h);
        let yuv = YUVBuffer::from_rgb8_source(RgbSliceU8::new(&rgb, (w, h)));
        let mut encoder = Encoder::with_api_config(
            OpenH264API::from_source(),
            EncoderConfig::new().skip_frames(false),
        )
        .unwrap();
        let mut decoder = PreviewDecoder::new(PreviewPacing::Source);
        let mut encode = |keyframe| EncodedVideoFrame {
            codec: VideoCodec::H264,
            keyframe,
            data: skyphone::media::h264::ensure_annexb(&encoder.encode(&yuv).unwrap().to_vec()),
        };
        assert!(decoder.accept_encoded(encode(true), false).is_none());
        let latest = decoder.accept_encoded(encode(false), true).unwrap();
        assert_eq!((latest.width, latest.height), (160, 320));
    }

    #[test]
    fn decodes_openh264_annexb_stream_into_valid_jpeg() {
        let (w, h) = (320usize, 640usize);
        let mut encoder = Encoder::with_api_config(
            OpenH264API::from_source(),
            EncoderConfig::new().skip_frames(false),
        )
        .unwrap();
        let mut decoder = PreviewDecoder::new(PreviewPacing::Throttled);
        let mut decoded_any = false;
        for _ in 0..3 {
            encoder.force_intra_frame();
            let rgb = gradient_rgb(w, h);
            let yuv = YUVBuffer::from_rgb8_source(RgbSliceU8::new(&rgb, (w, h)));
            let bits = encoder.encode(&yuv).unwrap().to_vec();
            let annexb = skyphone::media::h264::ensure_annexb(&bits);
            if let Some(preview) = decoder.accept_encoded(
                EncodedVideoFrame {
                    codec: VideoCodec::H264,
                    keyframe: true,
                    data: annexb,
                },
                true,
            ) {
                assert_eq!((preview.width, preview.height), (w as u32, h as u32));
                assert!(preview.jpeg.starts_with(&[0xFF, 0xD8]));
                assert!(preview.jpeg.ends_with(&[0xFF, 0xD9]));
                let img = image::load_from_memory(&preview.jpeg).unwrap();
                assert_eq!((img.width(), img.height()), (w as u32, h as u32));
                decoded_any = true;
                break;
            }
        }
        assert!(decoded_any, "expected at least one decoded H.264 frame");
    }

    #[test]
    fn converts_png_and_throttles_burst_frames() {
        let mut decoder = PreviewDecoder::new(PreviewPacing::Throttled);
        let rgb = gradient_rgb(120, 240);
        let mut png = Vec::new();
        let img = image::RgbImage::from_raw(120, 240, rgb).unwrap();
        img.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();
        let t0 = Instant::now();
        let first = decoder
            .accept_image_at(&png, false, t0)
            .expect("first PNG frame");
        assert_eq!((first.width, first.height), (112, 240));
        assert!(first.jpeg.starts_with(&[0xFF, 0xD8]));
        assert!(
            decoder
                .accept_image_at(&png, false, t0 + Duration::from_millis(10))
                .is_none(),
            "burst should throttle"
        );
        assert!(
            decoder
                .accept_image_at(&png, false, t0 + Duration::from_millis(60))
                .is_some(),
            "frame after interval should be emitted"
        );
    }
}
