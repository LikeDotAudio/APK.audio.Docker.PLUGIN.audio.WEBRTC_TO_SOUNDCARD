# PLUGIN.SOUNDCARD_OUT contracts

← [Standards and Protocols](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

Every contract that this code keeps. The paths are under `SRC/`.

## Signalling (the Published Language, version 1)

One JSON object for each message, on `APK.audio/Audio/WebRTC/{room}/{offerer|answerer}`, QoS 1, not retained.

| Message | Direction |
|---|---|
| `{"v":1,"type":"hello"}` | answerer to offerer: say the offer again |
| `{"v":1,"type":"offer","sdp":"…"}` | offerer to answerer |
| `{"v":1,"type":"answer","sdp":"…"}` | answerer to offerer |
| `{"v":1,"type":"ice","candidate":"…"}` | either way |

A message with no `v` is version 1. A message with a greater `v` is ignored and logged.

The signalling code is `apkaudio-soundcard-to-webrtc` (PLUGIN.SOUNDCARD_IN), re-exported by `SRC/src/lib.rs:23`. This side is the answerer.

## State topics (under `APK.audio/System/Protocols/soundcard_out/`)

`incoming/state` (`listening`, `unavailable`) and `incoming/detail`, both retained. The plugin says `listening` only after it made the Opus decoder (`SRC/src/main.rs:186`).

## Command line and environment

| Name | Meaning | Kept by |
|---|---|---|
| `--list-devices` | print the output devices and exit | `SRC/src/main.rs:15` |
| `--device`, `APK_SOUNDCARD_DEVICE` | output device | `SRC/src/main.rs:87` |
| `--broker`, `--broker-port`, `--room`, `--stun` | broker, room, ICE server | `SRC/src/main.rs:36` |

## Configuration (`config.ini`, `[soundcard_out]`)

`raise` = `compose`, `room`, `stun`, `device`.

## Test contract

`SRC/tests/offer_answer.rs` runs the offerer of SOUNDCARD_IN against this answerer over a loopback signalling.

## Shared runner contracts

The binary is built on `apk-plugin-runner` (the `APK.plugin.SDK` repository). The runner keeps these contracts for this module. The file paths are those of the monorepo engine tree.

| Contract | Value | Kept by |
|---|---|---|
| Broker | `MQTT_HOST`, `MQTT_PORT`, `APK_MQTT_USERNAME`, `APK_MQTT_PASSWORD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:338`, `DISCOVERY.Engine/SRC/RUNNER/src/session.rs:27` |
| Config, retained | `APK.audio/System/Protocols/soundcard_out/config` (`config.ini` as JSON), `/status` = `online`, `/host` on a broker that the bench owns | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:181` |
| Last will, retained | `APK.audio/System/Protocols/soundcard_out/incoming/state` = `unavailable` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:36` |
| Tick | `APK.audio/System/Protocols/soundcard_out/incoming/telemetry` with `uptime_s`, `pid`, `last_tick_age_s` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:68` |
| API description, retained | `APK.audio/System/Protocols/soundcard_out/incoming/api`; `APK.audio/System/Protocols/soundcard_out/outgoing/api_get` asks for it again | `DISCOVERY.Engine/SRC/RUNNER/src/api.rs:5` |
| Self test | `APK.audio/System/Protocols/soundcard_out/outgoing/selftest` and `/outgoing/selftest_run`; the result comes back in `incoming/` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:337` |
| Config override | `APK_PLUGIN_CONFIG` = a `config.ini` file that replaces the compiled-in one | `DISCOVERY.Engine/SRC/RUNNER/src/group.rs:34` |
| Watchdog and stop | `APK_PLUGIN_STALL_SECS` (default 120), `APK_PLUGIN_DRAIN_SECS` (default 8), `APK_POD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:370` |
| Command line | no argument runs the agent; `--help` and `--version` print and exit | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:365` |
| Disable | `enabled = false`: the process idles and reports "disabled in config" | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:434` |
| Loopback telemetry | `GET /status` and `GET /telemetry` on `127.0.0.1:8217`; `APK_TELEMETRY_PORT` moves it, `0` turns it off | `agent.toml` `[telemetry]`, `DISCOVERY.Engine/SRC/RUNNER/src/loopback.rs:53` |

## Call rules

| Item | Contract | Kept by |
|---|---|---|
| Start | publishes `hello`, then answers the offer; the same offer is answered once | `SRC/src/session.rs:103`, `:125` |
| Transceiver | audio, receive only | `SRC/src/session.rs:54` |
| Liveness tick | 10 s | `SRC/src/session.rs:209` |
| Output | F32, I16, U16; ring of 200 ms; a full ring drops samples | `SRC/src/playback.rs:26`, `:54`, `:101` |
| Missing card | `unavailable` plus `incoming/detail`, retry every 30 s | `SRC/src/main.rs:169` |
| Device match | exact name, else a unique case-insensitive part | `SRC/src/devices.rs:45` |
| `APK_PLUGIN_CONFIG`, `RUST_LOG`, exit codes 1 and 2 | as in PLUGIN.SOUNDCARD_IN | `SRC/src/main.rs:57`, `:80`, `:98` |
| Shared crate | git `APK.audio.Docker.PLUGIN.audio.SOUNDCARD_TO_WEBRTC`, pinned to revision `94f84d7d752097a04b5014ecfa87c633ecb2c35b` | `SRC/Cargo.toml:14` |

## Exported API

Crate `apkaudio_webrtc_to_soundcard`: modules `decode`, `devices`, `format`, `playback`, `session`, `self_test`; re-exports `card_state`, `settings`, `signal`; `CONFIG_INI`.

Compose runs `webrtc-to-soundcard --broker ... --broker-port ... --room ${APK_SOUNDCARD_ROOM}` with `/dev/snd` and group `audio` (`Docker/docker-compose.yml:39`).

## Container and build

| Item | Contract | Kept by |
|---|---|---|
| Compose | project `apk-audio`, service `soundcard-out`, container `Plugin-SOUNDCARD_OUT`, profile `sound`, extends `plugin-host` | `Docker/docker-compose.yml` |
| Labels | `audio.apk.raise`, `audio.apk.serves`, `audio.apk.purpose` (with `.what`, `.why`) | `Docker/docker-compose.yml` |
| From `plugin-host` | host network, all capabilities dropped, read-only root, `/tmp` tmpfs, volumes `apk-audio-logs` on `/logs` and `apk-audio-mac-lookup-cache` on `/var/lib/apkaudio/mac`, healthcheck `apk-plugin-health` | `DISCOVERY.Engine/Docker/plugin-base.yml` |
| Environment from `plugin-host` | `MQTT_HOST` (from `APK_BAREMETAL_MQTT_HOST`, default `127.0.0.1`), `MQTT_PORT` (from `APK_BAREMETAL_MQTT_PORT`, default `1883`), `APK_MQTT_USERNAME`, `APK_MQTT_PASSWORD`, `APK_NODE`, `APK_IMAGE_REV` | `DISCOVERY.Engine/Docker/plugin-base.yml` |
| CI | reusable workflow `APK.plugin.SDK/.github/workflows/plugin-ci.yml@sdk-v2.5` | `.github/workflows/ci.yml` |

## Self-test checks

Names in the report, kept by `SRC/src/self_test.rs`: `landing_spots_build`, `config_section_still_names_this_module`, `the_default_room_is_one_topic_segment`, `a_bad_room_is_refused`, `the_frame_is_48k_stereo_20ms`, `48k_stereo_is_not_resampled`. The exported entry is `self_test_json(depth_word)`.

## Log lines and problem records (shared runner)

| Topic | Retained | Content | Kept by (engine tree) |
|---|---|---|---|
| `APK.audio/System/Log/soundcard_out/{level}` | no | contract `LogLine` | `DISCOVERY.Engine/SRC/RUNNER/src/report.rs:5`, `:273` |
| `APK.audio/System/Problems/soundcard_out/{key}` | yes, cleared when the fault ends | contract `ProblemRecord` | `DISCOVERY.Engine/SRC/RUNNER/src/report.rs:177`, `:185` |

## Audit coverage

Line-by-line contract audit. Blank lines, punctuation-only lines, comment lines, Rust `use` lines and `#[cfg(test)]` modules were filtered out before reading; their contents are not audited.

Read: `Docker/docker-compose.yml`, `.github/workflows/ci.yml`, `SRC/Cargo.toml`, `SRC/agent.toml`, `SRC/config.ini`, `SRC/src/decode.rs`, `devices.rs`, `format.rs`, `lib.rs`, `main.rs`, `playback.rs`, `self_test.rs`, `session.rs`, `SRC/tests/offer_answer.rs`.

Not read: `README.md` and other `Documentation/` pages, lock files, pictures, `.gitignore`.

The runner line references under `DISCOVERY.Engine/SRC/RUNNER/` belong to another repository. Only those lines and their neighbours were checked, not that whole source.

*Part of APK.audio. MIT Licence.*
