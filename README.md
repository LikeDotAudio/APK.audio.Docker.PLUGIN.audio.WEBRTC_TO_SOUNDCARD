# APK:plugin:SOUNDCARD_OUT

Receive WebRTC audio and play it on a sound card, one container.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: it runs a binary from the shared plugin image built by `APK:plugins:Build` |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.audio.Docker.PLUGIN.audio.WEBRTC_TO_SOUNDCARD.git) — bin `webrtc-to-soundcard`; built by the shared plugin image |
| **Profile** | `sound` |
| **Talks to** | the broker only |

A real binary that nothing ran until PLAN-3316.01. Moved into its own container by PLAN-3316.01.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*
