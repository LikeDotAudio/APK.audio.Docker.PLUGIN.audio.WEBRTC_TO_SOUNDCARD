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

* No CI builds or tests it; no test exercises a real card or a real call.
* No release artefact or version: the image is built locally on each node (`up -d --build`).
* The compose healthcheck is disabled (the binary is not on the runner as committed).
* `snd-aloop` is loaded by hand on the host when a loopback card is wanted.
