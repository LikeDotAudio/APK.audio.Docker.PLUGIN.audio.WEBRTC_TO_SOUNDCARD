# 🔍 Architecture audit — PLUGIN.SOUNDCARD_OUT (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
Playback half of WebRTC audio: answer an offer signalled over MQTT, decode Opus, conform to the card's format and play through cpal/ALSA. Rust crate `apkaudio-webrtc-to-soundcard` (~1.35k lines over 11 modules in `SRC/src`), bin `webrtc-to-soundcard`, container `Plugin-SOUNDCARD_OUT`, member of the `DISCOVERY.Engine/SRC` workspace via symlink. Sampled: every source file's surface, `main.rs` in full, `card_state.rs`, `signal.rs`/`settings.rs` diffs against the twin `PLUGIN.SOUNDCARD_IN`, compose, config, CI; ran `cargo test -p apkaudio-webrtc-to-soundcard` (22 passed).

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| APK.plugin.SDK | `apk-plugin-runner`, `apkaudio-contracts` by git `tag = "sdk-v0.5"`; `serve`, `stamp!`, `topics::webrtc_signal`, `baremetal_io::module_incoming`, `broker_auth`, `AgentState` | Conformist (Shared Kernel) |
| PLUGIN.SOUNDCARD_IN / browser senders | `APK.audio/Audio/WebRTC/{room}/offerer` (sub) and `/answerer` (pub), unretained; `Signal` JSON `{"type":"hello"|offer|answer|candidate}` | Partnership — Published Language, but shared by copy |
| Bus consumers (DockTor, shell) | retained `APK.audio/System/Protocols/soundcard_out/incoming/{state,detail}` + runner's `config`, `api`, telemetry | Supplier — Published Language |
| STUN server | `stun = stun:stun.l.google.com:19302` (`SRC/config.ini`), via `webrtc` crate | external, configurable |
| ALSA / host | `/dev/snd`, group `audio`, `cpal` | Customer of the host |
| DISCOVERY.Engine | compose `extends: ../../../DISCOVERY.Engine/Docker/plugin-base.yml`; binary from its shared image; workspace member by symlink | Customer–Supplier (file-level) |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 3 | Clean one-direction domain on the shared runner; the link is a dependency on SOUNDCARD_IN by rev; compose `extends` and the engine `[patch]` are the documented house pattern; CI pinned to `@sdk-v0.5`. |
| Boundary Integrity | 3 | Vendor crates sit behind local modules: `cpal` in `devices`/`playback`, `audiopus` in `decode`, `webrtc` in `session`; signalling and card state come from SOUNDCARD_IN; sessions from the runner's `Session`. |
| Duplication Control | 3 | No copied modules left; `signal`, `card_state`, `settings` are re-exported from SOUNDCARD_IN. |
| Testing & Contracts | 3 | Unit tests on this crate's token; `tests/offer_answer.rs` runs the real offerer against this answerer end to end. |
| Change management | 3 | SDK and CI pinned by tag; `Signal` carries `v`. |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good — adapters per vendor.** `SRC/src/lib.rs` splits the chain into `devices`, `playback`, `decode`, `format`, `session`; `main.rs` composes them and never names a cpal/opus/webrtc type except `DeviceTrait::name`.
2. **Good — topics come from the contract.** Signalling topics via `topics::webrtc_signal`, state/detail via `baremetal_io::module_incoming` (SOUNDCARD_IN's modules); a bad room is refused before a card opens.
3. **Good — state, not crash.** No card → retained `unavailable` + detail + suggestions, retried every 30 s; a missing Opus decoder is a hard failure before `listening` is said.

Delivered items are recorded in [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).
