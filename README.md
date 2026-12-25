# APK:plugin:SOUNDCARD_OUT

**Documentation:** [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) · [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md) · [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md) · [Development ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)

Receive WebRTC audio and play it on a sound card, one container. One peer to
one card: a WebRTC audio track → Opus decode → conform to whatever the card
opened at → a cpal output stream, with the SDP and ICE carried over MQTT. The
sending half is `PLUGIN.SOUNDCARD_IN`.

It does not create a kernel sound card — no userspace process can. Point it at
an ALSA loopback (`modprobe snd-aloop`, `--device Loopback`) or a PipeWire
null sink to make the stream recordable by the rest of the box
(`SRC/src/devices.rs`).

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture and delivery, each checked against the code.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: the service `soundcard-out` `extends` `plugin-host` in `PODS/POD.THICK/DISCOVERY.Engine/Docker/plugin-base.yml` and runs a binary from the shared plugin image `DISCOVERY.Engine/Docker/Dockerfile` builds (it links `libasound2` and `libopus`) |
| **Container** | `Plugin-SOUNDCARD_OUT`, compose project `apk-audio`, profile `sound`, host networking (ICE), `/dev/snd` + group `audio`, the base `apk-plugin-health` healthcheck |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.audio.Docker.PLUGIN.audio.WEBRTC_TO_SOUNDCARD.git) — crate `apkaudio-webrtc-to-soundcard`, bin `webrtc-to-soundcard` (`SRC/src/main.rs`), a member of the `DISCOVERY.Engine/SRC` cargo workspace |
| **Talks to** | the broker (signalling and state), the STUN server (`--stun`, default `stun:stun.l.google.com:19302`), and the offering peer over WebRTC |

A real binary that nothing ran until PLAN-3316.01. Moved into its own container
by PLAN-3316.01.

## Run, build, test

```bash
COMPOSE_PROFILES=sound docker compose -f 'PODS/POD.THICK/PLUGINS/PLUGIN.SOUNDCARD_OUT/Docker/docker-compose.yml' up -d --build

# From PODS/POD.THICK/DISCOVERY.Engine/SRC (the workspace root):
cargo test -p apkaudio-webrtc-to-soundcard
cargo run -p apkaudio-webrtc-to-soundcard -- --list-devices    # every output device, then exit
cargo run -p apkaudio-webrtc-to-soundcard -- --help
```

| Flag / variable | Default | What |
|---|---|---|
| `--device` / `APK_SOUNDCARD_DEVICE` | `device` in config.ini, empty = the host default | output device, exact name or unambiguous substring; the flag wins, empty means default |
| `--broker`, `--broker-port` | `MQTT_HOST` / `MQTT_PORT`, else `127.0.0.1`, `1883` | compose passes `APK_BAREMETAL_MQTT_HOST` / `_PORT`; given, they are written to `MQTT_HOST` / `MQTT_PORT` so the runner's session and the signalling share one broker |
| `--room` / `APK_SOUNDCARD_ROOM` (compose) | `room` in config.ini (`default`) | one topic segment; the sender must use the same room |
| `--stun` | `stun` in config.ini (`stun:stun.l.google.com:19302`) | ICE server |

`SRC/config.ini` (compiled in; `APK_PLUGIN_CONFIG` names a file instead) holds
the defaults for `room`, `stun` and `device`; the flags and `APK_SOUNDCARD_DEVICE`
override them ([`SRC/src/settings.rs`](../PLUGIN.SOUNDCARD_IN/SRC/src/settings.rs)). The config
`apk-plugin-runner` publishes retained at `…/soundcard_out/config` is that file with
the values the process actually runs with written in.

## On the bus

| Topic | Kept? | What |
|---|---|---|
| `APK.audio/Audio/WebRTC/{room}/answerer` | no | this side's `hello`, answer and ICE candidates |
| `APK.audio/Audio/WebRTC/{room}/offerer` | no | subscribed: the peer's offer and candidates |
| `APK.audio/System/Protocols/soundcard_out/incoming/state` | retained | `listening` once the card is open, `unavailable` while none opens — the runner's last will says `unavailable` on the same leaf |
| `APK.audio/System/Protocols/soundcard_out/incoming/detail` | retained | why: the device opened, or the error and the devices that would open |

It is built on `apk-plugin-runner` (PLAN-3402.01): the runner publishes the
retained config, `incoming/api` (with this crate's own `build.plugin_version`),
telemetry and the health file, answers `selftest_run` through
`SRC/src/self_test.rs`, and runs the card and the call as its one agent,
`run_playback`. A call that ends returns the agent, and the runner exits so
Docker restarts the container.

## When something goes wrong

- **No card that opens is a state, not a crash** (SOUNDCARD_IN `SRC/src/card_state.rs`):
  `unavailable` + why + which devices would open, retried every 30 s.
- The status and signalling sessions reconnect on the contract's `broker_backoff` curves (a refusal backs off to a minute and says why), never fatal; the session loop ticks the runner's stall clock every 10 s.
- A bad `--room` is refused before any card is opened (`signal::check_room`).
- An empty ring plays silence, not stale memory (`SRC/src/playback.rs`).
- A rejected candidate is logged and skipped; a bad offer or a signalling error
  returns from `main` with exit 1, and `restart: unless-stopped` restarts the
  container.
- It asks for the offer: once subscribed it says `{"type": "hello"}`, and the
  sender says its (unretained) offer again, so starting after the sender, or
  restarting after a call ends, still connects (`session::run`).

## Philosophy

- **One peer, one card, one direction.** Playback only; it plays into a device
  you name and does not pretend to be a kernel card (`SRC/src/lib.rs`,
  `SRC/src/devices.rs`).
- **The receiver answers.** It has no media of its own, so it waits for an
  offer; two receivers on one room simply never connect, which beats two cards
  fighting over one stream (`SRC/src/session.rs`).
- **The audio callback never locks and never allocates.** A single-producer /
  single-consumer ring is the only synchronisation (`SRC/src/playback.rs`);
  Opus decodes on its own OS thread (`session::decode_loop`).
- **Say the state, do not crash-loop** (SOUNDCARD_IN `SRC/src/card_state.rs`).
- **No silent success.** A missing card is a state to wait out; a missing Opus decoder is not.
  `call` (`SRC/src/main.rs`) creates the decoder before it says `listening`, and a failure
  ends the process so the container restarts, never a `listening` that plays nothing.
- **A retained offer is a stale offer** — signalling is unretained; only the
  conclusions `state` and `detail` are kept.

Shared: `signal`, `card_state` and `settings` are `PLUGIN.SOUNDCARD_IN`'s modules, re-exported by `SRC/src/lib.rs` (one copy of the link); `SRC/tests/offer_answer.rs` runs SOUNDCARD_IN's offerer against this answerer.

## Plans

Plans live only in `Documentation/🛣Roadmap/roadmap.htm` at the root of APK.audio.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 2/2 since 2026-10-30 18:01 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
