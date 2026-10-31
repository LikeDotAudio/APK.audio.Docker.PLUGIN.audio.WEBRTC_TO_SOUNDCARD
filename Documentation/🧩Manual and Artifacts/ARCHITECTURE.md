# PLUGIN.SOUNDCARD_OUT architecture

How to use it, and how it works inside. Flags and topics are tabled in the [repo README](../../README.md);
the sending half is `PLUGIN.SOUNDCARD_IN`.

← [Manual and Artifacts](INDEX.md)

## Use

```sh
# from PODS/POD.THICK/DISCOVERY.Engine/SRC (the cargo workspace)
cargo test -p apkaudio-webrtc-to-soundcard
cargo run -p apkaudio-webrtc-to-soundcard -- --list-devices
sudo modprobe snd-aloop          # optional: a loopback card the rest of the box can record
cargo run -p apkaudio-webrtc-to-soundcard -- --device Loopback --room studio-a
COMPOSE_PROFILES=sound docker compose -f PODS/POD.THICK/PLUGINS/PLUGIN.SOUNDCARD_OUT/Docker/docker-compose.yml up -d --build
```

## Entry points

| File | What |
|---|---|
| [`SRC/src/main.rs`](../../SRC/src/main.rs) | args and room check, then `apk_plugin_runner::serve` with one agent, `run_playback`: the card open loop, decoder thread, signalling and the session on a tokio runtime |
| [`SRC/src/self_test.rs`](../../SRC/src/self_test.rs) | the runner's self-test door: room refusal, frame shape, 48 kHz identity |
| [`SRC/src/devices.rs`](../../SRC/src/devices.rs) | `list`, `resolve` (exact name, else unambiguous substring, else host default) |
| [`SRC/src/playback.rs`](../../SRC/src/playback.rs) | `start`: cpal output stream + 200 ms SPSC ring; `Sink::push` conforms and writes |
| [`SRC/src/decode.rs`](../../SRC/src/decode.rs) | `OpusStream`: decode and conceal, 48 kHz stereo, 20 ms |
| [`SRC/src/format.rs`](../../SRC/src/format.rs) | `conform`: 48 kHz stereo → whatever the card opened at |
| [`SRC/src/signal.rs`](../../../PLUGIN.SOUNDCARD_IN/SRC/src/signal.rs) | MQTT signalling — SOUNDCARD_IN's module, re-exported (`pub use` in `SRC/src/lib.rs`); the versioned wire form is tabled in SOUNDCARD_IN's ARCHITECTURE.md |
| [`SRC/src/session.rs`](../../SRC/src/session.rs) | `build` (recvonly transceiver, `on_track` → `read_track`), `run` (hello, answer, candidates), `decode_loop` |
| [`SRC/src/card_state.rs`](../../../PLUGIN.SOUNDCARD_IN/SRC/src/card_state.rs) | retained `incoming/state` + `incoming/detail` — SOUNDCARD_IN's module, re-exported |
| [`SRC/tests/offer_answer.rs`](../../SRC/tests/offer_answer.rs) | the contract test: SOUNDCARD_IN's offerer against this answerer over `signal::loopback()`, hello → offer → answer → ice → connected |

## Data flow

```
peer ─▶ WebRTC track ─▶ read_track (RTP payloads) ─▶ unbounded channel
   ─▶ decode_loop thread (Opus → PCM) ─▶ Sink::push (conform) ─▶ SPSC ring ─▶ cpal callback ─▶ card
MQTT  APK.audio/Audio/WebRTC/{room}/answerer  ◀─ hello, answer, ice (this side says)
      APK.audio/Audio/WebRTC/{room}/offerer   ─▶ offer, ice        (this side hears)
```

1. The card is opened in a loop; until it opens, `card_state` says `unavailable` and why.
2. Once open, `listening` is retained, the decoder thread starts, signalling connects, and `hello` is
   said.
3. An offer is answered; ICE trickles both ways; `on_track` spawns `read_track`. A signalling or
   peer-connection error returns the runner's agent; the runner exits and Docker restarts it.
