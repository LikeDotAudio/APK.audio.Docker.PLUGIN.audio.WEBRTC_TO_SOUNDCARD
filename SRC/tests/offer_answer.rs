// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! The contract between the two halves, end to end (audit 2026-10-30).
//!
//! SOUNDCARD_IN's real offerer (`session::build` + `session::run`) against this
//! crate's real answerer, joined by `signal::loopback()` — every message passes
//! through the versioned wire form both sides read from the one `signal` module.
//! No broker, no sound card: the peer connections negotiate over loopback ICE.
//! What it proves is the protocol the two plugins speak on
//! `APK.audio/Audio/WebRTC/{room}/…`: the answerer asks (`hello`), the offerer
//! offers, the answerer answers, candidates trickle both ways, and the call comes up.
use apkaudio_soundcard_to_webrtc::session as sender;
use apkaudio_webrtc_to_soundcard::session as receiver;
use apkaudio_webrtc_to_soundcard::signal::{self, Role};
use std::time::Duration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;

/// A STUN address nothing answers on: host candidates are all a loopback call needs.
const NO_STUN: &str = "stun:127.0.0.1:3478";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_offerer_and_an_answerer_complete_the_call() {
    let (offerer, answerer, transcript) = signal::loopback();

    // The sending half: a track, and a packet channel kept open (no encoder here).
    let (pc_in, track) = sender::build(NO_STUN).await.expect("the offerer builds");
    let (_packets_tx, packets_rx) = tokio::sync::mpsc::unbounded_channel();
    // The receiving half: its packets go nowhere in this test.
    let (decoded_tx, _decoded_rx) = tokio::sync::mpsc::unbounded_channel();
    let pc_out = receiver::build(NO_STUN, decoded_tx).await.expect("the answerer builds");

    let watch_in = pc_in.clone();
    let watch_out = pc_out.clone();
    let send = tokio::spawn(sender::run(pc_in, track, packets_rx, offerer));
    let answer = tokio::spawn(receiver::run(pc_out, answerer));

    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        let up = watch_in.connection_state() == RTCPeerConnectionState::Connected
            && watch_out.connection_state() == RTCPeerConnectionState::Connected;
        if up {
            break;
        }
        assert!(!send.is_finished(), "the offerer ended before the call came up: {:?}", transcript.lock().unwrap());
        assert!(!answer.is_finished(), "the answerer ended before the call came up: {:?}", transcript.lock().unwrap());
        assert!(
            tokio::time::Instant::now() < deadline,
            "no call in 20 s: in={:?} out={:?} transcript={:?}",
            watch_in.connection_state(),
            watch_out.connection_state(),
            transcript.lock().unwrap()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let said = transcript.lock().unwrap().clone();
    let first = |role: Role, kind: &str| said.iter().position(|(r, k)| *r == role && *k == kind);
    let hello = first(Role::Answerer, "hello").expect("the answerer asked");
    let answered = first(Role::Answerer, "answer").expect("the answerer answered");
    assert!(first(Role::Offerer, "offer").expect("the offerer offered") < answered, "{said:?}");
    assert!(hello < answered, "{said:?}");
    assert!(first(Role::Offerer, "ice").is_some(), "the offerer trickled no candidate: {said:?}");
    assert!(first(Role::Answerer, "ice").is_some(), "the answerer trickled no candidate: {said:?}");

    send.abort();
    answer.abort();
    let _ = watch_in.close().await;
    let _ = watch_out.close().await;
}
