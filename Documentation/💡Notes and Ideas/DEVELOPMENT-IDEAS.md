# Development ideas in PLUGIN.SOUNDCARD_OUT

← [Notes and Ideas](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

These are directions that the code and its history show. This page holds no to-do list. Roadmap items live only in the monorepo `roadmap.htm`.

## Play, do not pretend

A user process cannot make a kernel card. The plugin plays into a device that you name, and a loopback gives the other programs a recording source.

## Receiver answers

The side with no media waits for the offer. Two receivers in one room do not connect, which is better than two cards on one stream.

*Part of APK.audio. MIT Licence.*
