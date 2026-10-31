# Principles PLUGIN.SOUNDCARD_OUT keeps

Each rule is pointed at the code that keeps it; where the code bends one, it says so. Ecosystem
rules live in the root: [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Doctrine.md),
[Dockers](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Dockers/readme.Dockers.md).

← [Philosophy](INDEX.md) · [Repo README](../../README.md)

| Principle | Kept by |
|---|---|
| **One peer, one card, one direction.** Playback only, into a device you name; it does not pretend to be a kernel card (point it at `snd-aloop` or a PipeWire null sink to make it recordable). | crate header [`SRC/src/lib.rs`](../../SRC/src/lib.rs); [`SRC/src/devices.rs`](../../SRC/src/devices.rs). |
| **The receiver answers — and asks.** It has no media, so it never offers; once subscribed it says `hello`, so a sender that offered first says its offer again. | `session::run`, [`SRC/src/session.rs:95`](../../SRC/src/session.rs); `Signal::Hello`, [`SRC/src/signal.rs`](../../../PLUGIN.SOUNDCARD_IN/SRC/src/signal.rs); test `hello_is_a_bare_type`. |
| **A retained offer is a stale offer.** Signalling is never retained; only the conclusions `state` and `detail` are. | `SignalSender::send` (retain `false`), SOUNDCARD_IN `signal.rs`; [`SRC/src/card_state.rs`](../../../PLUGIN.SOUNDCARD_IN/SRC/src/card_state.rs). |
| **The audio callback never locks and never allocates.** A single-producer / single-consumer ring is the only synchronisation; overflow is dropped and counted, never blocked on. | [`SRC/src/playback.rs`](../../SRC/src/playback.rs) `Sink::push` (`:101`), `RING_MS` (`:26`). |
| **Silence, not stale memory.** An empty ring plays zeros. | the output callback in `playback::start` (`:44`). |
| **Opus off the async runtime.** Decoding runs on its own OS thread. | `decode_loop`, `session.rs:156`. |
| **No silent success.** A decoder that cannot be created ends the process (the container restarts); it is made before `listening` is said. A missing card, by contrast, is a state. | `call` in [`SRC/src/main.rs`](../../SRC/src/main.rs) (`OpusStream::new()?` before `AgentState::Listening`). |
| **Say the state, do not crash-loop.** A card that will not open is `unavailable` + why + which devices would open, retried every 30 s. | `card_state.rs` (`RETRY`, `:25`); the open loop in [`SRC/src/main.rs`](../../SRC/src/main.rs). |
| **On the runner, like every plugin.** The runner owns config, last will, `incoming/api`, telemetry and the self-test door; this crate owns the card and the call. Its card-state and signalling sessions take their options from the runner's `Session` (unique client ids), so they never kick the runner's own session off the broker. | [`SRC/src/main.rs`](../../SRC/src/main.rs) `apk_plugin_runner::serve`; [`SRC/src/self_test.rs`](../../SRC/src/self_test.rs); `CardState::connect`. |
| **One statement of a topic.** Topics come from `apkaudio_contracts::topics`; a bad room is refused before a card opens. | `topics_for`, `check_room` (`signal.rs:69`, `:86`). |

## Where the code bends a rule

* **Declared config is read config — no longer bent** (LOOSE-soundcard-config-unread). [`SRC/config.ini`](../../SRC/config.ini)
  gives `room`, `stun` and `device` as defaults, read by [`SRC/src/settings.rs`](../../../PLUGIN.SOUNDCARD_IN/SRC/src/settings.rs);
  argv and `APK_SOUNDCARD_DEVICE` override them, and the config the runner publishes retained is
  the file rendered with the values the process runs with.

## Kept by design (audit 2026-10-30)

* **Three broker sessions per process.** The runner's synchronous session owns the last will; card
  state and signalling run on tokio and need an `AsyncClient`. One constructor, though: both take
  their options from `apk_plugin_runner::session::Session`.
* **The link is a dependency on the sending half.** No new repository: SOUNDCARD_IN hosts
  `signal`, `card_state` and `settings`, and this crate names it by git rev (the
  `plugin_standalone.py` sibling convention), patched back to the local checkout in the engine.
* **Compose `extends` plugin-base.yml; the image builds the engine `[patch]`.** The house pattern
  for every plugin (`.apk.scripts/plugin_standalone.py` docstring).
