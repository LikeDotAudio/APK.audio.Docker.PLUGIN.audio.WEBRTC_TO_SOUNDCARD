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

*Part of APK.audio. MIT Licence.*
