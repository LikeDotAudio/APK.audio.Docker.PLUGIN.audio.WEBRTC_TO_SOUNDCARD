# PLUGIN.SOUNDCARD_OUT delivery

← [Publishing](INDEX.md) · [Repo README](../../README.md)

## Built and tested

The crate `apkaudio-webrtc-to-soundcard` (`SRC/`) is a member of the plugin workspace
`PODS/POD.THICK/DISCOVERY.Engine/SRC`: `cargo test -p apkaudio-webrtc-to-soundcard` there. The binary
`webrtc-to-soundcard` is compiled with every other plugin into the shared image `apk-plugins:local`
by [`DISCOVERY.Engine/Docker/Dockerfile`](../../../../DISCOVERY.Engine/Docker/Dockerfile), whose
build stage installs `libasound2-dev` and `libopus-dev` for it. This repo has no Dockerfile.

## Shipped

As the container `Plugin-SOUNDCARD_OUT` from [`Docker/docker-compose.yml`](../../Docker/docker-compose.yml):
service `soundcard-out`, profile `sound`, host network (ICE), `/dev/snd` and group `audio`,
`extends: plugin-host` in [`plugin-base.yml`](../../../../DISCOVERY.Engine/Docker/plugin-base.yml).
Broker and room come on the command line from `APK_BAREMETAL_MQTT_HOST` / `_PORT` and
`APK_SOUNDCARD_ROOM`; the device from `APK_SOUNDCARD_DEVICE`. `DISCOVERY.Engine/Docker/docker-compose.yml`
`include:`s the file into the project `apk-audio`, so it starts on a node whose role list names `sound`.

It lands as audio on the chosen card, and on the node's broker
(`APK.audio/Audio/WebRTC/{room}/answerer`, unretained, and
`APK.audio/System/Protocols/soundcard_out/incoming/{state,detail}`, retained). There is no live URL.
The repository (https://github.com/LikeDotAudio/APK.audio.Docker.PLUGIN.audio.WEBRTC_TO_SOUNDCARD.git)
is pushed with every other submodule by `.apk.scripts/deploy_all.py` at the APK.audio root.

## Not automated

* CI ([`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)) runs the SDK's reusable plugin
  workflow pinned at `@sdk-v0.9`; no test exercises a real card. The call itself is tested in
  process (`SRC/tests/offer_answer.rs`).
* No release artefact or version: the image is built locally on each node (`up -d --build`).
* `snd-aloop` is loaded by hand on the host when a loopback card is wanted.

## Delivered from the 2026-10-30 audit

Part of the plugin image (`apk-plugins:local`, DISCOVERY.Engine) as `Plugin-SOUNDCARD_OUT`; reaches
the running container on the next `up-stack.sh` of the plugins (needs owner).

- **One shared WebRTC link** — `SRC/src/signal.rs`, `card_state.rs`, `settings.rs` deleted; `SRC/src/lib.rs` `pub use apkaudio_soundcard_to_webrtc::{card_state, settings, signal}` from SOUNDCARD_IN by git rev (`SRC/Cargo.toml`). The rev is SOUNDCARD_IN's HEAD `c98eba6` (unpushed — Needs owner: push SOUNDCARD_IN; until then only a machine whose cargo git cache holds the rev resolves it). Inside the monorepo the engine `[patch]` (handoff to DISCOVERY.Engine: `plugin_standalone.py --apply` writes it, plus a Cargo.lock refresh) builds the local copy. Verified: `cargo test` in `SRC/` (local `[patch]`) and `cargo test -p apkaudio-webrtc-to-soundcard` in the engine workspace — 14 unit + 1 integration passed.
- **Loopback contract test** — `SRC/tests/offer_answer.rs`: SOUNDCARD_IN's real offerer against this answerer over `signal::loopback()`; asserts hello → offer → answer, candidates both ways, and both peer connections `Connected` (0.05 s, no broker).
- **Versioned signalling** — `Signal` travels as `{"v":1,"type":…}` (SOUNDCARD_IN `signal::encode`/`decode`); documented in SOUNDCARD_IN's ARCHITECTURE.md as the WebRTC signalling Published Language.
- **Crossed offer** — `session::run` ignores a repeated identical offer (the contract test caught hello and the first offer crossing); SOUNDCARD_IN ignores the second answer.
- **Copied test fixed** — the `soundcard_in` assertion left with the copy; `SRC/src/lib.rs` tests `the_shipped_config_is_read_under_this_token`, `the_card_state_topics_are_soundcard_out_s`, `this_half_answers` assert this crate's own token.
- **One session constructor** — card state and signalling use the runner's `Session` options. Kept by design: separate connections (PRINCIPLES.md).
- **CI pinned** — `plugin-ci.yml@sdk-v0.5`. Standalone CI needs the next SDK tag (Session, plugin-volumes.yml) — publishing tags: needs owner.
- **Shared volumes included** — `Docker/docker-compose.yml` includes `DISCOVERY.Engine/Docker/plugin-volumes.yml`; `docker compose config` byte-identical before and after.
- **Compose `extends` / patched image build** — Kept by design (PRINCIPLES.md).
- **SDK tag `sdk-v0.7`** (a39c9f5 → 7a0d5bc) — `SRC/Cargo.toml` (runner and contracts) and `.github/workflows/ci.yml` (`plugin-ci.yml@sdk-v0.7`). SOUNDCARD_IN is taken by rev `bbde443` (pushed, on `sdk-v0.7`; 1467d67 — the earlier rev `c98eba6` was on `sdk-v0.5`, which has no `session`, and the standalone build stopped at E0432). Verified 2026-10-31: `git archive HEAD`, extracted alone, `cd SRC && cargo test` — 14 + 1 pass.
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`; `.github/workflows/ci.yml` calls `plugin-ci.yml@sdk-v0.9`; PLUGIN.SOUNDCARD_IN at `2443498` (each released on `sdk-v0.9`). Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC` — 15 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 and the providers re-released on it (ROAD-3731: contracts 2.4.0 published) (`d449c07`)
- ROAD-3731: error/warn prints go through apk_plugin_runner::elog! (5 lines) so they reach System/Log/<token>/<level> (`db123ff`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
