# Principles PLUGIN.SOUNDCARD_OUT keeps

Each rule is pointed at the code that keeps it; where the code bends one, it says so. Ecosystem
rules live in the root: [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Doctrine.md),
[Dockers](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Dockers/readme.Dockers.md).

← [Philosophy](INDEX.md) · [Repo README](../../README.md)

| Principle | Kept by |
|---|---|
| **One peer, one card, one direction.** Playback only, into a device you name; it does not pretend to be a kernel card (point it at `snd-aloop` or a PipeWire null sink to make it recordable). | crate header [`SRC/src/lib.rs`](../../SRC/src/lib.rs); [`SRC/src/devices.rs`](../../SRC/src/devices.rs). |
| **The receiver answers — and asks.** It has no media, so it never offers; once subscribed it says `hello`, so a sender that offered first says its offer again. | `session::run`, [`SRC/src/session.rs:95`](../../SRC/src/session.rs); `Signal::Hello`, [`SRC/src/signal.rs`](../../SRC/src/signal.rs); test `hello_is_a_bare_type`. |
| **A retained offer is a stale offer.** Signalling is never retained; only the conclusions `state` and `detail` are. | `SignalSender::send` (retain `false`), `signal.rs:106`; [`SRC/src/card_state.rs`](../../SRC/src/card_state.rs). |
| **The audio callback never locks and never allocates.** A single-producer / single-consumer ring is the only synchronisation; overflow is dropped and counted, never blocked on. | [`SRC/src/playback.rs`](../../SRC/src/playback.rs) `Sink::push` (`:101`), `RING_MS` (`:26`). |
| **Silence, not stale memory.** An empty ring plays zeros. | the output callback in `playback::start` (`:44`). |
| **Opus off the async runtime.** Decoding runs on its own OS thread. | `decode_loop`, `session.rs:150`. |
| **Say the state, do not crash-loop.** A card that will not open is `unavailable` + why + which devices would open, retried every 30 s. | `card_state.rs` (`RETRY`, `:25`); the open loop in [`SRC/src/main.rs`](../../SRC/src/main.rs). |
| **On the runner, like every plugin.** The runner owns config, last will, `incoming/api`, telemetry and the self-test door; this crate owns the card and the call. Its status session uses the client id `apk-plugin-soundcard_out-card-<pid>` so it never kicks the runner's `apk-plugin-soundcard_out-<pid>` off the broker. | [`SRC/src/main.rs`](../../SRC/src/main.rs) `apk_plugin_runner::serve`; [`SRC/src/self_test.rs`](../../SRC/src/self_test.rs); `CardState::connect`. |
| **One statement of a topic.** Topics come from `apkaudio_contracts::topics`; a bad room is refused before a card opens. | `topics_for`, `check_room` (`signal.rs:69`, `:86`). |

## Where the code bends a rule

* **The healthcheck.** The binary now writes the runner's health file, but the compose file still
  disables the healthcheck it was given while it did not.
* **No silent success.** If the decoder cannot be created, `decode_loop` logs `decoder unavailable`
  and returns; the process stays up saying `listening` with nothing played.
* **Broker credentials.** `signal::connect` does not set `APK_MQTT_USERNAME` / `APK_MQTT_PASSWORD`
  (the card-state session does), so signalling fails on a broker that requires auth.
* **Declared config is read config.** [`SRC/config.ini`](../../SRC/config.ini) is published by the
  runner but no key in it is read.
