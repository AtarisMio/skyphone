//! A device owns its preview for the entire connection. AI work borrows it.
//! Only explicit desktop input may wake a peer. No timers or telemetry heuristics.
use std::collections::VecDeque;

use skyphone::cli::SpeedTier;
use skyphone::skydive::{cloud::CloudRequest, SessionPhase};
use tokio::sync::{mpsc, oneshot, watch};

use super::{AppCore, AppPhase};
use crate::error::AppError;

#[derive(Default)]
pub(super) struct Cloud {
    ready: Option<oneshot::Sender<()>>,
    // Keep even a cancelled wake until the receiver consumes it. An upgrade
    // without a request is reserved for the legacy CLI/observer path.
    opening: Option<CloudRequest>,
    peer: Option<Peer>,
    pending: VecDeque<String>,
}

struct Peer {
    stop: watch::Sender<bool>,
    voice: watch::Sender<bool>,
    instructions: mpsc::UnboundedSender<String>,
    // A dispatched prompt is active even before input.accepted, and between
    // command batches. Only a terminal event or cancellation releases it.
    waiting: bool,
}

impl Cloud {
    fn close_peer(&mut self) {
        if let Some(peer) = self.peer.take() {
            peer.stop.send_replace(true);
            peer.voice.send_replace(false);
        }
    }
}

impl AppCore {
    pub fn local_ready(&mut self) -> oneshot::Receiver<()> {
        // A proposal from the previous stream cannot follow a reconnect.
        #[cfg(target_os = "macos")]
        {
            self.pending_action = None;
        }
        // A server close, handshake error or transport loss is terminal. Never
        // re-send work from that peer. Input accepted *after* a clean stop,
        // while the peer was closing, belongs to the next activation.
        if self.cloud.peer.is_some() {
            self.stop_ai();
        }
        // Device EOF may have won the race with a wake. Discard its unread
        // instruction and receiver before registering the new local stream.
        self.cloud.opening = None;
        let (ready, rx) = oneshot::channel();
        self.cloud.ready = Some(ready);
        if self.snapshot.cloud_active {
            if let Err(error) = self.dispatch_ai() {
                self.cloud_failed(error);
            }
        } else if self.snapshot.phase != AppPhase::PreviewOnly {
            self.enter_local_preview();
        }
        rx
    }

    pub fn take_cloud_request(&mut self) -> CloudRequest {
        self.cloud
            .opening
            .take()
            .expect("desktop wake without an AI request")
    }

    fn require_ai_input(&self) -> Result<(), AppError> {
        self.snapshot.require_public()?;
        if !self.snapshot.auth.signed_in {
            return Err(AppError::new("auth_required"));
        }
        if !self.snapshot.can_control_remote() {
            return Err(AppError::new("remote_unavailable"));
        }
        Ok(())
    }

    pub fn submit_instruction(&mut self, text: String) -> Result<(), AppError> {
        self.require_ai_input()?;
        self.cloud.pending.push_back(text);
        self.dispatch_ai()
    }

    pub fn request_voice(&mut self, enabled: bool) -> Result<(), AppError> {
        if enabled {
            self.require_ai_input()?;
        }
        if self.snapshot.voice_enabled == enabled {
            return Ok(());
        }
        self.set_voice(enabled);
        if let Some(peer) = &self.cloud.peer {
            peer.voice.send_replace(enabled);
        }
        self.dispatch_ai()
    }

    fn dispatch_ai(&mut self) -> Result<(), AppError> {
        if self.cloud.peer.as_ref().is_some_and(|p| p.waiting) {
            return Ok(());
        }
        let voice = self.snapshot.voice_enabled;
        if !voice && self.cloud.pending.is_empty() {
            self.stop_ai();
            return Ok(());
        }
        self.snapshot.cloud_active = true;
        if self.cloud.peer.is_none() {
            let Some(ready) = self.cloud.ready.take() else {
                // The previous peer is still closing. local_ready will dispatch
                // this *new* explicit input when the local loop has resumed.
                return Ok(());
            };
            let (instructions, instruction_rx) = mpsc::unbounded_channel();
            let (voice_tx, voice_rx) = watch::channel(voice);
            let (stop, stop_rx) = watch::channel(false);
            self.cloud.opening = Some(CloudRequest {
                instruction_rx,
                voice_rx,
                stop_rx,
                mic: self.effective_mic(),
                speed: SpeedTier::parse_opt(&self.snapshot.preferences.speed)
                    .expect("validated speed"),
                reasoning: self.snapshot.preferences.reasoning.clone(),
            });
            self.cloud.peer = Some(Peer {
                stop,
                voice: voice_tx,
                instructions,
                waiting: false,
            });
            if ready.send(()).is_err() {
                self.cloud.opening = None;
                self.stop_ai();
                return Err(AppError::new("preview_ended"));
            }
            self.snapshot.error = None;
            self.snapshot.error_kind = None;
            self.on_session_phase(SessionPhase::Connecting);
        }
        if let Some(text) = self.cloud.pending.pop_front() {
            let peer = self.cloud.peer.as_mut().unwrap();
            if peer.instructions.send(text.clone()).is_err() {
                self.stop_ai();
                return Err(AppError::new("session_closing"));
            }
            peer.waiting = true;
            self.set_instruction(Some(text));
        }
        Ok(())
    }

    pub fn cloud_phase(&mut self, phase: SessionPhase) {
        if self.cloud.peer.is_some() {
            self.on_session_phase(phase);
        }
    }

    pub fn cloud_task_started(&mut self) {
        if let Some(peer) = &mut self.cloud.peer {
            peer.waiting = true;
        }
    }

    pub fn cloud_task_complete(&mut self) {
        let Some(peer) = &mut self.cloud.peer else {
            return;
        };
        peer.waiting = false;
        self.set_instruction(None);
        if let Err(error) = self.dispatch_ai() {
            self.cloud_failed(error);
        }
    }

    pub fn stop_ai(&mut self) {
        if self.snapshot.model_active() {
            self.set_instruction(None);
        }
        self.cloud.pending.clear();
        self.cloud.close_peer();
        if self.snapshot.cloud_active {
            self.enter_local_preview();
        }
    }

    pub fn cloud_failed(&mut self, error: AppError) {
        // A callback from a peer already cancelled must not discard a new
        // request queued while its sender tasks finish.
        if self.cloud.peer.is_some() {
            self.stop_ai();
            self.preview_only(error);
        }
    }
}
