// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! Opus over WebRTC in, system sound card out.
//!
//! The chain is one direction and four hops: a WebRTC audio track -> Opus
//! decode -> conform to whatever the card opened at -> a cpal output stream,
//! with SDP and ICE carried over MQTT to match the sending half.
//!
//! WHAT THIS CRATE DOES NOT DO: it does not create a kernel sound card. No
//! userspace process can. It plays into an output device you name, and
//! `devices` documents the loopback and null-sink setups that make that device
//! visible to the rest of the system as a recordable card.
pub mod decode;
pub mod devices;
pub mod format;
pub mod playback;
pub mod session;
pub mod self_test;

// THE LINK IS SOUNDCARD_IN'S (audit 2026-10-30). These three were copies of the
// sending half's files "kept identical by hand"; they are now that crate's own
// modules, so the protocol, the card state and the settings rule exist once.
pub use apkaudio_soundcard_to_webrtc::{card_state, settings, signal};

/// This crate's `config.ini`, baked in at compile time: the settings' defaults,
/// the config the runner publishes (rendered with the running values) and what
/// the self test checks the section name against. One statement, read by
/// `main` and `self_test` alike.
pub const CONFIG_INI: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/config.ini"));

#[cfg(test)]
mod tests {
    //! THIS crate's token through the shared modules — the copied test that
    //! asserted `soundcard_in` here is gone with the copy.
    use super::*;
    use apkaudio_contracts::baremetal_io;

    const TOKEN: &str = self_test::MODULE;

    #[test]
    fn the_shipped_config_is_read_under_this_token() {
        let s = settings::resolve(CONFIG_INI, TOKEN, None, None, None, None);
        assert_eq!((s.room.as_str(), s.device.as_deref()), ("default", None));
        let rendered = settings::render(CONFIG_INI, TOKEN, &s);
        let config = apk_plugin_runner::ini_to_json(&rendered);
        assert_eq!(apk_plugin_runner::module_topic(&config, TOKEN), "APK.audio/System/Protocols/soundcard_out");
    }

    #[test]
    fn the_card_state_topics_are_soundcard_out_s() {
        let (state, retained) = baremetal_io::module_incoming(TOKEN, "state").unwrap();
        assert_eq!(state, "APK.audio/System/Protocols/soundcard_out/incoming/state");
        assert!(retained);
    }

    /// The manifest the binary compiles in parses, declares the loopback port
    /// and lists every key of config.ini's [soundcard_out] as read (ROAD-3478).
    #[test]
    fn the_compiled_in_manifest_parses_and_reads_every_config_key() {
        let manifest = apkaudio_contracts::embedded_manifest!().expect("agent.toml parses");
        assert_eq!(manifest.name, "soundcard_out");
        assert_eq!(manifest.telemetry_port, 8217);
        let config = apk_plugin_runner::ini_to_json(include_str!("../config.ini"));
        let keys: Vec<&str> = config["soundcard_out"].as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(manifest.unread_config_keys(keys), Some(0), "a [soundcard_out] key nothing reads");
    }

    #[test]
    fn this_half_answers() {
        assert_eq!(session::ROLE, signal::Role::Answerer);
    }
}
