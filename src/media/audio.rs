use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, bail, Context, Result};
use bytes::Bytes;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use tokio::sync::mpsc;

pub const OPUS_SAMPLE_RATE: u32 = 48_000;
pub const OPUS_FRAME_SAMPLES: usize = 960;

pub struct OpusVoipEncoder {
    inner: opus::Encoder,
}

impl OpusVoipEncoder {
    pub fn new() -> Result<Self> {
        let inner = opus::Encoder::new(
            OPUS_SAMPLE_RATE,
            opus::Channels::Mono,
            opus::Application::Voip,
        )
        .context("failed to initialize Opus encoder (is libopus installed?)")?;
        Ok(Self { inner })
    }

    pub fn encode_frame(&mut self, pcm: &[i16]) -> Result<Bytes> {
        if pcm.len() != OPUS_FRAME_SAMPLES {
            bail!("Opus frame must contain {OPUS_FRAME_SAMPLES} samples");
        }
        let mut out = vec![0u8; 1500];
        let len = self
            .inner
            .encode(pcm, &mut out)
            .context("Opus encode failed")?;
        out.truncate(len);
        Ok(Bytes::from(out))
    }

    pub fn encode_silence(&mut self) -> Result<Bytes> {
        self.encode_frame(&[0i16; OPUS_FRAME_SAMPLES])
    }
}

/// Linear-interpolation streaming resampler to 48 kHz mono i16 PCM.
pub struct MonoResampler {
    step: f64,
    pos: f64,
    tail: Vec<f64>,
}

impl MonoResampler {
    pub fn new(src_rate: u32, _channels: usize) -> Self {
        Self {
            step: src_rate.max(1) as f64 / OPUS_SAMPLE_RATE as f64,
            pos: 0.0,
            tail: Vec::with_capacity(4096),
        }
    }

    pub fn process(&mut self, mono_samples: &[f64], out: &mut VecDeque<i16>) {
        if mono_samples.is_empty() {
            return;
        }
        self.tail.extend_from_slice(mono_samples);
        while (self.pos.floor() as usize) + 1 < self.tail.len() {
            let i = self.pos.floor() as usize;
            let frac = self.pos - i as f64;
            let v = self.tail[i] + (self.tail[i + 1] - self.tail[i]) * frac;
            out.push_back(float_to_i16(v));
            self.pos += self.step;
        }
        let consumed = self.pos.floor() as usize;
        if consumed > 0 {
            let keep_from = consumed.min(self.tail.len().saturating_sub(1));
            self.tail.drain(..keep_from);
            self.pos -= keep_from as f64;
        }
    }
}

fn float_to_i16(v: f64) -> i16 {
    (v.clamp(-1.0, 1.0) * i16::MAX as f64).round() as i16
}

pub struct MicrophoneCapture {
    _stream: cpal::Stream,
}

impl MicrophoneCapture {
    pub fn start(tx: mpsc::UnboundedSender<Bytes>) -> Result<Self> {
        let host = cpal::default_host();
        let device = host.default_input_device().ok_or_else(|| {
            anyhow!(
                "No microphone input device found. On macOS, terminal CLIs without an app bundle \
                 may lack microphone permission; grant access in System Settings > Privacy & Security \
                 > Microphone, or run with `--text`."
            )
        })?;
        let supported = device.default_input_config().map_err(|e| {
            anyhow!(
                "Could not open default microphone ({e}). On macOS, check microphone permission \
                 for your terminal app, or use `--text`."
            )
        })?;
        let sample_rate = supported.sample_rate();
        let channels = supported.channels() as usize;
        let config: cpal::StreamConfig = supported.into();

        let queue: Arc<Mutex<VecDeque<i16>>> = Arc::new(Mutex::new(VecDeque::new()));
        let mut resampler = MonoResampler::new(sample_rate, channels);
        let mut encoder = OpusVoipEncoder::new()?;
        let queue_cb = Arc::clone(&queue);
        let ch = channels.max(1);

        let mut handle_samples = move |mono: Vec<f64>| {
            let mut local_q = VecDeque::new();
            resampler.process(&mono, &mut local_q);
            let mut guard = queue_cb.lock().unwrap_or_else(|e| e.into_inner());
            guard.extend(local_q);
            while guard.len() >= OPUS_FRAME_SAMPLES {
                let frame: Vec<i16> = guard.drain(..OPUS_FRAME_SAMPLES).collect();
                if let Ok(pkt) = encoder.encode_frame(&frame) {
                    let _ = tx.send(pkt);
                }
            }
        };

        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                config,
                move |data: &[f32], _| {
                    let mono = data
                        .chunks(ch)
                        .map(|c| c.iter().map(|&v| v as f64).sum::<f64>() / ch as f64)
                        .collect();
                    handle_samples(mono);
                },
                |e| tracing::warn!("microphone stream error: {e}"),
                None,
            ),
            cpal::SampleFormat::I16 => device.build_input_stream(
                config,
                move |data: &[i16], _| {
                    let mono = data
                        .chunks(ch)
                        .map(|c| {
                            c.iter().map(|&v| v as f64 / i16::MAX as f64).sum::<f64>() / ch as f64
                        })
                        .collect();
                    handle_samples(mono);
                },
                |e| tracing::warn!("microphone stream error: {e}"),
                None,
            ),
            cpal::SampleFormat::U16 => device.build_input_stream(
                config,
                move |data: &[u16], _| {
                    let mono = data
                        .chunks(ch)
                        .map(|c| {
                            c.iter()
                                .map(|&v| (v as f64 - 32768.0) / 32768.0)
                                .sum::<f64>()
                                / ch as f64
                        })
                        .collect();
                    handle_samples(mono);
                },
                |e| tracing::warn!("microphone stream error: {e}"),
                None,
            ),
            other => bail!("unsupported microphone sample format: {other}"),
        }
        .map_err(|e| {
            anyhow!(
                "Failed to start microphone capture ({e}). On macOS, a bare CLI binary without \
                 Info.plist cannot request microphone access in some terminals; grant permission \
                 to your terminal app or use `--text`."
            )
        })?;

        stream
            .play()
            .context("failed to start audio input stream")?;
        tracing::info!(
            "microphone capture started ({sample_rate} Hz, {channels} ch -> 48 kHz mono Opus)"
        );
        Ok(Self { _stream: stream })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resamples_44100_to_48000_mono() {
        let mut rs = MonoResampler::new(44_100, 2);
        let input: Vec<f64> = (0..44_100)
            .map(|i| (i as f64 / 100.0).sin() * 0.25)
            .collect();
        let mut out = VecDeque::new();
        for chunk in input.chunks(441) {
            rs.process(chunk, &mut out);
        }
        assert!(
            (out.len() as i64 - 48_000).abs() <= 4,
            "got {} samples",
            out.len()
        );
    }

    #[test]
    fn opus_encodes_and_decodes_20ms_frame() {
        let mut enc = OpusVoipEncoder::new().unwrap();
        let silence = enc.encode_silence().unwrap();
        assert!(!silence.is_empty());
        let pcm: Vec<i16> = (0..OPUS_FRAME_SAMPLES)
            .map(|i| {
                ((i as f64 * 440.0 * 2.0 * std::f64::consts::PI / 48_000.0).sin() * 8000.0) as i16
            })
            .collect();
        let pkt = enc.encode_frame(&pcm).unwrap();
        let mut dec = opus::Decoder::new(OPUS_SAMPLE_RATE, opus::Channels::Mono).unwrap();
        let mut decoded = vec![0i16; OPUS_FRAME_SAMPLES];
        let n = dec.decode(&pkt, &mut decoded, false).unwrap();
        assert_eq!(n, OPUS_FRAME_SAMPLES);
        assert!(decoded.iter().any(|&s| s.abs() > 1000));
    }
}
