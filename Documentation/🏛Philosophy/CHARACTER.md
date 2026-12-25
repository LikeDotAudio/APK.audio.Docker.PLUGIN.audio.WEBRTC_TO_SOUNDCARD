# The character of PLUGIN.SOUNDCARD_OUT

← [Philosophy](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

## What it cares about

It cares that the word `listening` is true. It does not say it when it cannot play.

## Its voice

"NO DECODER IS A FAILURE, NOT A STATE" (`SRC/src/main.rs:183`). The receiver's help tells the operator how to use a loopback: "Point this at a loopback or null sink" (`SRC/src/main.rs:19`).

## Odd choices, and the scars behind them

- **The audio callback never locks and never allocates.** One producer and one consumer share a ring (`src/playback.rs`).
- **An empty ring plays silence**, not old memory (`src/playback.rs`).
- **The room is checked before the card.** A room with `/` would build a topic two levels deep, and the call would not connect with no log (`SRC/src/main.rs:76`).
- **No second copy of the link.** It imports the modules of SOUNDCARD_IN (`src/lib.rs`).

*Part of APK.audio. MIT Licence.*
