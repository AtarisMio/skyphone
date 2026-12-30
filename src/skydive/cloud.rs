//! One explicit desktop activation. These channels never outlive a cloud peer.
use crate::cli::{MicSource, SpeedTier};
use tokio::sync::{mpsc, watch};

/// Only the protocol handshake is time-limited, never a pending AI task.
pub(crate) const SESSION_CREATED_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

pub struct CloudRequest {
    pub stop_rx: watch::Receiver<bool>,
    pub voice_rx: watch::Receiver<bool>,
    pub instruction_rx: mpsc::UnboundedReceiver<String>,
    pub mic: MicSource,
    pub speed: SpeedTier,
    pub reasoning: String,
}
