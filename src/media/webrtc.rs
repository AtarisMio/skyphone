use std::sync::Arc;

use anyhow::{Context, Result};
use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::media_engine::{MediaEngine, MIME_TYPE_H264, MIME_TYPE_OPUS};
use webrtc::api::APIBuilder;
use webrtc::data_channel::data_channel_init::RTCDataChannelInit;
use webrtc::data_channel::RTCDataChannel;
use webrtc::interceptor::registry::Registry;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::rtcp::payload_feedbacks::full_intra_request::FullIntraRequest;
use webrtc::rtcp::payload_feedbacks::picture_loss_indication::PictureLossIndication;
use webrtc::rtp_transceiver::rtp_codec::{
    RTCRtpCodecCapability, RTCRtpHeaderExtensionCapability, RTPCodecType,
};
use webrtc::rtp_transceiver::rtp_sender::RTCRtpSender;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;
use webrtc::track::track_local::TrackLocal;

pub const DATA_CHANNEL_LABEL: &str = "skydive_v1";
pub const H264_FMTP: &str =
    "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42e01f";

pub struct RtcPeer {
    pub pc: Arc<RTCPeerConnection>,
    pub video_track: Arc<TrackLocalStaticSample>,
    pub audio_track: Arc<TrackLocalStaticSample>,
    pub data_channel: Arc<RTCDataChannel>,
}

pub fn configure_media_engine() -> Result<MediaEngine> {
    let mut media_engine = MediaEngine::default();
    media_engine.register_default_codecs()?;
    for kind in [RTPCodecType::Audio, RTPCodecType::Video] {
        media_engine.register_header_extension(
            RTCRtpHeaderExtensionCapability {
                uri: webrtc::sdp::extmap::SDES_MID_URI.to_owned(),
            },
            kind,
            None,
        )?;
    }
    Ok(media_engine)
}

pub async fn create_peer_and_offer() -> Result<(RtcPeer, String)> {
    let mut media_engine = configure_media_engine()?;

    let mut registry = Registry::new();
    registry = register_default_interceptors(registry, &mut media_engine)?;

    let api = APIBuilder::new()
        .with_media_engine(media_engine)
        .with_interceptor_registry(registry)
        .build();

    let config = RTCConfiguration::default();
    let pc = Arc::new(
        api.new_peer_connection(config)
            .await
            .context("failed to create RTCPeerConnection")?,
    );

    let audio_track = Arc::new(TrackLocalStaticSample::new(
        RTCRtpCodecCapability {
            mime_type: MIME_TYPE_OPUS.to_owned(),
            clock_rate: 48_000,
            channels: 2,
            sdp_fmtp_line: "minptime=10;useinbandfec=1".to_owned(),
            rtcp_feedback: vec![],
        },
        "audio0".to_owned(),
        "stream0".to_owned(),
    ));
    let video_track = Arc::new(TrackLocalStaticSample::new(
        RTCRtpCodecCapability {
            mime_type: MIME_TYPE_H264.to_owned(),
            clock_rate: 90_000,
            channels: 0,
            sdp_fmtp_line: H264_FMTP.to_owned(),
            rtcp_feedback: vec![],
        },
        "video0".to_owned(),
        "stream0".to_owned(),
    ));

    pc.add_track(audio_track.clone() as Arc<dyn TrackLocal + Send + Sync>)
        .await
        .context("failed to add audio track")?;
    pc.add_track(video_track.clone() as Arc<dyn TrackLocal + Send + Sync>)
        .await
        .context("failed to add video track")?;

    let dc = pc
        .create_data_channel(
            DATA_CHANNEL_LABEL,
            Some(RTCDataChannelInit {
                ordered: Some(true),
                ..Default::default()
            }),
        )
        .await
        .context("failed to create skydive_v1 data channel")?;

    let mut gathering_done = pc.gathering_complete_promise().await;
    let offer = pc.create_offer(None).await.context("create_offer failed")?;
    pc.set_local_description(offer)
        .await
        .context("set_local_description failed")?;
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), gathering_done.recv()).await;

    let local = pc
        .local_description()
        .await
        .context("missing local description after ICE gathering")?;
    Ok((
        RtcPeer {
            pc,
            video_track,
            audio_track,
            data_channel: dc,
        },
        local.sdp,
    ))
}

impl RtcPeer {
    pub async fn apply_answer(&self, answer_sdp: &str) -> Result<()> {
        let answer = RTCSessionDescription::answer(answer_sdp.to_owned())
            .context("invalid SDP answer from Skydive")?;
        self.pc
            .set_remote_description(answer)
            .await
            .context("set_remote_description failed")?;
        Ok(())
    }

    pub fn spawn_rtcp_keyframe_listener<F>(&self, sender: Arc<RTCRtpSender>, on_keyframe: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let on_keyframe = Arc::new(on_keyframe);
        tokio::spawn(async move {
            while let Ok((pkts, _)) = sender.read_rtcp().await {
                let needs_idr = pkts.iter().any(|p| {
                    p.as_any().is::<PictureLossIndication>() || p.as_any().is::<FullIntraRequest>()
                });
                if needs_idr {
                    tracing::debug!("received PLI/FIR; requesting scrcpy keyframe reset");
                    on_keyframe();
                }
            }
        });
    }
}
