//! oMLX borrows the connected preview, never the Skydive activation channel.
use super::{AppController, AppError, Arc, Mutex, PreviewAction, PreviewInput, SessionHandle};
use crate::{
    model_actions::{self, Step},
    omlx,
    state::now_epoch_ms,
};
use skyphone::skydive::{ActionLogEntry, PreviewKey};
use std::time::Duration;

const MAX_ACTIONS: usize = 12;

impl SessionHandle {
    pub(super) async fn cancel_model(&mut self) {
        if let Some(task) = self.model_task.take() {
            task.abort();
            if let Err(e) = task.await {
                if !e.is_cancelled() {
                    tracing::error!("Local model task terminated unexpectedly: {e}");
                }
            }
        }
    }
}

struct Frame {
    jpeg: Arc<[u8]>,
    size: (u32, u32),
}

impl Frame {
    fn capture(input: &Mutex<PreviewInput>, epoch: u64) -> Result<Self, AppError> {
        let input = input.lock().unwrap();
        if input.preview_epoch != epoch {
            return Err(AppError::new("model_screen_changed"));
        }
        let jpeg = input
            .last_image
            .clone()
            .ok_or_else(|| AppError::new("not_connected"))?;
        Ok(Self {
            jpeg,
            size: input.frame.expect("a decoded image has dimensions"),
        })
    }

    fn matches(&self, other: &Self, action: PreviewAction) -> bool {
        if self.size != other.size {
            return false;
        }
        if self.jpeg == other.jpeg {
            return true;
        }
        // Ignore clocks, the caret and codec noise, but don't act on an old
        // layout if a different page appeared during model generation.
        let sample = |bytes: &[u8]| {
            image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
                .expect("preview worker encodes JPEG")
                .thumbnail_exact(32, 48)
                .into_rgb8()
        };
        let before = sample(&self.jpeg);
        let after = sample(&other.jpeg);
        let difference = |a: &[u8], b: &[u8]| -> usize {
            a.iter()
                .zip(b)
                .map(|(&a, &b)| usize::from(a.abs_diff(b)))
                .sum()
        };
        if difference(&before, &after) >= 10 * before.len() {
            return false;
        }
        // A single replaced button can be too small to affect the page average.
        if let PreviewAction::Tap { x, y } = action {
            let px = (x * f64::from(before.width())) as u32;
            let py = (y * f64::from(before.height())) as u32;
            let mut sum = 0;
            let mut count = 0;
            for row in py.saturating_sub(1)..=(py + 1).min(before.height() - 1) {
                for col in px.saturating_sub(1)..=(px + 1).min(before.width() - 1) {
                    sum += difference(&before[(col, row)].0, &after[(col, row)].0);
                    count += 3;
                }
            }
            return sum < 18 * count;
        }
        true
    }
}

impl AppController {
    pub fn confirm_model_action(&self, id: &str) -> Result<(), AppError> {
        self.change_ai(|core| core.confirm(id))
    }

    async fn review(&self, action: PreviewAction) -> Result<(), AppError> {
        let (approval, state) = {
            let mut core = self.core.lock().unwrap();
            (core.propose(action)?, core.desktop_state())
        };
        self.publish(&state);
        tokio::time::timeout(Duration::from_secs(120), approval)
            .await
            .map_err(|_| AppError::new("model_review_expired"))?
            .map_err(|_| AppError::new("preview_ended"))
    }

    pub(super) fn start_model(
        self: &Arc<Self>,
        handle: &mut SessionHandle,
        model: &str,
        text: &str,
    ) -> Result<(), AppError> {
        let device = self
            .snapshot()
            .active_device
            .ok_or_else(|| AppError::new("not_connected"))?;
        let input = Arc::clone(&handle.input);
        let epoch = input.lock().unwrap().preview_epoch;
        self.change_ai(|core| core.begin_model(text))?;
        if let Some(rec) = input.lock().unwrap().recorder.as_mut() {
            rec.event("user", "instruction");
        }
        let model = model.to_owned();
        let task = text.to_owned();
        let ctrl = Arc::clone(self);
        handle.model_task = Some(tokio::spawn(async move {
            let outcome = ctrl.run_model(&input, epoch, &device, &model, &task).await;
            ctrl.update(|core| core.finish_model(outcome));
        }));
        Ok(())
    }

    async fn run_model(
        &self,
        input: &Mutex<PreviewInput>,
        epoch: u64,
        device: &super::DeviceSummary,
        model: &str,
        task: &str,
    ) -> Result<String, AppError> {
        let read_only =
            model_actions::read_only(task, &self.i18n().t("composer.quick.screen.prompt"));
        let mut worker = omlx::Worker::start(model).await?;
        let mut history: Vec<String> = Vec::new();
        loop {
            self.snapshot().require_public()?;
            let frame = Frame::capture(input, epoch)?;
            let step = worker
                .next_step(
                    &device.platform,
                    task,
                    &history,
                    frame.jpeg.clone(),
                    read_only,
                )
                .await?;
            let action = match step {
                Step::Finish(message) => return Ok(message),
                Step::Input(action) => action,
            };
            let (kind, description) = describe(action);
            if history.len() == MAX_ACTIONS || history.last() == Some(&description) {
                return Err(AppError::new("model_limit"));
            }
            if !frame.matches(&Frame::capture(input, epoch)?, action) {
                return Err(AppError::new("model_screen_changed"));
            }
            self.review(action).await?;
            let current = Frame::capture(input, epoch)?;
            if !frame.matches(&current, action) {
                return Err(AppError::new("model_screen_changed"));
            }
            let at = now_epoch_ms();
            let outcome = self
                .inject_input(&device.id, action, frame.size.0, frame.size.1, "agent")
                .await;
            self.update(|core| {
                core.on_action(&ActionLogEntry {
                    command_id: format!("omlx-{at}-{}", history.len()),
                    command_type: kind.into(),
                    status: if outcome.is_ok() {
                        "succeeded"
                    } else {
                        "failed"
                    }
                    .into(),
                    timestamp_ms: at,
                })
            });
            outcome?;
            history.push(description);
            // The USB acknowledgement can precede the next animation frame.
            tokio::time::sleep(Duration::from_millis(520)).await;
        }
    }
}

fn describe(action: PreviewAction) -> (&'static str, String) {
    let point = |x: f64, y: f64| format!("[{:.0},{:.0}]", x * 1000.0, y * 1000.0);
    match action {
        PreviewAction::Tap { x, y } => ("click", format!("tap {}", point(x, y))),
        PreviewAction::Swipe {
            x, y, to_x, to_y, ..
        } => (
            "swipe",
            format!("swipe {} -> {}", point(x, y), point(to_x, to_y)),
        ),
        PreviewAction::Key {
            key: PreviewKey::Home,
        } => ("home", "home".into()),
        PreviewAction::Key {
            key: PreviewKey::Back,
        } => ("back", "back".into()),
        PreviewAction::Key { .. } => unreachable!("unexpected key from model parser"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::encode_jpeg_rgb;

    fn synthetic_screen(swapped: bool) -> Arc<[u8]> {
        let mut screen = image::RgbImage::from_pixel(480, 960, image::Rgb([244, 244, 244]));
        for (x, y, pixel) in screen.enumerate_pixels_mut() {
            if (280..440).contains(&x) && (160..320).contains(&y) {
                *pixel = image::Rgb([245, 20, 20]);
            }
            if (40..200).contains(&x) && (640..800).contains(&y) {
                *pixel = image::Rgb([20, 40, 245]);
            }
        }
        if swapped {
            image::imageops::rotate180_in_place(&mut screen);
        }
        encode_jpeg_rgb(480, 960, screen.as_raw()).unwrap().into()
    }

    #[tokio::test]
    #[ignore = "requires the installed oMLX runtime and 2B weights; uses synthetic screens and a mock input channel"]
    async fn synthetic_screen_to_preview_input() {
        use crate::config::{self, AiChoice, Preferences};
        use crate::state::{AppCore, DeviceSummary};
        use skyphone::skydive::{PreviewPixels, PreviewTap};
        use tokio::sync::{mpsc, oneshot};

        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config.json");
        let mut core = AppCore::with_config_path(dir.path().join("auth.json"), config.clone());
        let id = "mlx-community/Qwen3-VL-2B-Instruct-4bit";
        core.set_preferences(Preferences {
            ai: AiChoice::Omlx { model: id.into() },
            ..Preferences::default()
        })
        .unwrap();
        let selected = config::load_preferences(&config).ai;
        let mut worker = omlx::Worker::start(selected.local_model().unwrap())
            .await
            .unwrap();
        for (platform, swapped) in [("android", false), ("ios", true)] {
            let phone = DeviceSummary {
                id: format!("test-{platform}"),
                platform: platform.to_owned(),
                connection: "usb".to_owned(),
                status: "online".to_owned(),
                width: 480,
                height: 960,
                ..Default::default()
            };
            core.apply_devices(vec![phone.clone()]);
            core.begin_connect(&phone).unwrap();
            let mut wake = core.local_ready();
            let (send, mut receive) = mpsc::channel(1);
            let input = Mutex::new(PreviewInput {
                frame: Some((480, 960)),
                taps: Some(send),
                last_image: Some(synthetic_screen(swapped)),
                ..Default::default()
            });
            let task = "点击红色方块的中心。";
            core.begin_model(task).unwrap();
            let frame = Frame::capture(&input, 0).unwrap();
            let step = worker
                .next_step(platform, task, &[], frame.jpeg.clone(), false)
                .await
                .unwrap();
            let Step::Input(action) = step else {
                panic!("expected a tap, got {step:?}")
            };
            let approval = core.propose(action).unwrap();
            let proposal = core.desktop_state().view.settings.proposal.unwrap();
            assert_eq!(proposal.action, action);
            assert!(receive.try_recv().is_err());
            core.confirm(&proposal.id).unwrap();
            approval.await.unwrap();
            let (reply, result) = oneshot::channel();
            input
                .lock()
                .unwrap()
                .send(
                    &core.snapshot(),
                    &phone.id,
                    PreviewTap {
                        action,
                        width: frame.size.0,
                        height: frame.size.1,
                        reply,
                    },
                )
                .unwrap();
            let tap = receive.try_recv().unwrap();
            let PreviewPixels::Tap { x, y } = tap.pixels(480, 960).unwrap() else {
                panic!("expected a tap")
            };
            let (cx, cy) = if swapped { (120, 720) } else { (360, 240) };
            assert!(x.abs_diff(cx) < 80 && y.abs_diff(cy) < 80);
            tap.reply.send(Ok(())).unwrap();
            result.await.unwrap().unwrap();
            core.finish_model(Ok("ok".to_owned()));

            let question = "屏幕左下角的方块是什么颜色？只回答颜色，不要操作。";
            core.begin_model(question).unwrap();
            let answer = worker
                .next_step(
                    platform,
                    question,
                    &[],
                    frame.jpeg,
                    model_actions::read_only(question, ""),
                )
                .await
                .unwrap();
            let Step::Finish(text) = answer else {
                panic!("question generated input")
            };
            eprintln!("{platform} synthetic tap ({x}, {y}), answer {text}");
            assert!(text.contains(if swapped { '红' } else { '蓝' }));
            core.finish_model(Ok(text));
            assert_eq!(wake.try_recv(), Err(oneshot::error::TryRecvError::Empty));
            core.on_session_ended(None);
        }
        core.set_preferences(Preferences::default()).unwrap();
        assert_eq!(config::load_preferences(&config).ai, AiChoice::Skydive);
    }

    #[test]
    fn stale_results_never_cross_streams_or_a_screen_transition() {
        let frame = |color| Frame {
            jpeg: Arc::from(encode_jpeg_rgb(96, 160, &vec![color; 96 * 160 * 3]).unwrap()),
            size: (96, 160),
        };
        let screen = frame(210);
        let center = PreviewAction::Tap { x: 0.5, y: 0.5 };
        assert!(screen.matches(&frame(209), center));
        assert!(!screen.matches(&frame(15), center));
        let mut button = image::RgbImage::from_pixel(96, 160, image::Rgb([210; 3]));
        for y in 74..86 {
            for x in 42..54 {
                button.put_pixel(x, y, image::Rgb([0; 3]));
            }
        }
        let changed = Frame {
            jpeg: encode_jpeg_rgb(96, 160, button.as_raw()).unwrap().into(),
            size: screen.size,
        };
        assert!(!screen.matches(&changed, center));
        assert!(screen.matches(&changed, PreviewAction::Tap { x: 0.0, y: 0.0 }));
        let input = Mutex::new(PreviewInput {
            preview_epoch: 3,
            frame: Some(screen.size),
            last_image: Some(screen.jpeg),
            ..Default::default()
        });
        assert!(Frame::capture(&input, 3).is_ok());
        assert_eq!(
            Frame::capture(&input, 2).err().unwrap().code,
            "model_screen_changed"
        );
    }

    #[tokio::test]
    async fn stopping_inference_drops_the_pending_input_before_returning() {
        let (stop_tx, _rx) = tokio::sync::watch::channel(false);
        let (sent, received) = tokio::sync::oneshot::channel::<()>();
        let mut session = SessionHandle {
            input: Default::default(),
            stop_tx,
            join: tauri::async_runtime::spawn(async {}),
            model_task: Some(tokio::spawn(async {
                std::future::pending::<()>().await;
                sent.send(()).unwrap();
            })),
        };
        session.cancel_model().await;
        assert!(received.await.is_err());
    }
}
