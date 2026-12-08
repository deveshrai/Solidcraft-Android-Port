# Testing the Android port 0.58.2a

0.58.2a is upstream SolidCraft 0.58.2 (from 0.57.0, through 0.58.0 and 0.58.1) with the port's
changes, and one fix of its own: the window no longer stays black at a cold start. No device was at
hand, so everything here ran on two Pixel Tablet emulators (arm64, Vulkan on the Mac's GPU through
MoltenVK): Android 14 for the checks below, and Android 16, the one earlier releases were tested on,
for the release APK, a cold start and the cassette and linear stage builds over MCP.

- [1. The merge](#1-the-merge)
- [2. The checks](#2-the-checks)
- [3. A cold start](#3-a-cold-start)
- [4. On the emulator](#4-on-the-emulator)
- [5. The cassette and the linear stage over MCP](#5-the-cassette-and-the-linear-stage-over-mcp)
- [6. Not tested](#6-not-tested)

## 1. The merge

Four upstream files conflicted with port changes; each keeps upstream's change and the port's hook:

| File | Upstream | The port |
|---|---|---|
| `crates/ui-egui/src/viewport.rs` | the pen's right-click wheel | no wheel or box selection while a finger holds a handle or aims the crosshair |
| `crates/ui-egui/src/lib.rs` | the `ui_intent` import | the `touch_pick` module |
| `crates/viewport-gpu/src/view.rs` | `gl_shader::viewport_shader`, which drops `@invariant` from fragment inputs on OpenGL | its own version of that retired; its test now checks upstream's shader as OpenGL ES 3.0 compiles it |
| `crates/viewport-gpu/Cargo.toml` | a comment | none left: the file is upstream's again |

Two upstream changes needed the Android app to follow the desktop app:

- The workspace takes the kernel without solidcore, and each app turns it on: the Android app has a
  `solidcore` feature, on by default.
- The build's commit and date are handed over at start (`help::set_build`), not built into the UI
  crate: the Android app stamps them with the CLI's `build_stamp.rs`. About shows
  "commit 5c3b55b4aa+ · built 2026-12-08" on the test build.

Designs are format 83, upstream's own; the port has no pending format change of its own.

## 2. The checks

`scripts/android-sync.sh --check-only`: fmt, clippy for Android and the desktop, the browser build,
layers, assets, touchpoints (42 upstream files carry port changes, every one in an area), markers
and every area's tests.

## 3. A cold start

At a cold start the window was black until the 3D view's shaders had compiled. The emulator usually
compiles them in about 1.5 s, but now and then takes 10 to 14 s, and the window stayed black for all
of it. The app built the view's pipelines before its first frame; upstream's desktop app builds them
on a worker thread and draws meanwhile. The port now does the same.

`am start` after `pm clear`, with a screenshot about every 0.25 s:

| Build | The app drawn | Shaders ready |
|---|---|---|
| 0.57.0c, a slow compile | about 10 to 15 s (black until then) | the same |
| The fix on 0.57.0c, a slow compile | 8 s | 14 s |
| 0.58.2a | 1.6 s (the first screenshot) | 3.3 s |
| 0.58.2a release APK, Android 16, the Mac's Metal shader cache moved aside | by 8 s | 13 s |

On the emulator the window can't draw much sooner than that: every Vulkan call goes through to the
Mac (gfxstream), and the window thread's calls wait there behind the compile (its stack while black:
`vkGetSemaphoreCounterValue` waiting on the emulator's pipe). The first start after installing,
while the Mac was still busy with the x86_64 build, compiled for 95 s and stayed black almost all of
it. A real GPU's driver compiles in the app's own process and doesn't hold up the window's calls, but
that is not tested yet.

## 4. On the emulator

| Test | Result |
|---|---|
| The start page (the house icon), then Back | closes |
| Back with nothing open | the app goes to the background |
| The Sample Plate (extrudes, holes, a bored boss, fillets) | rebuilds and shows |
| `am force-stop`, then a start | no crash report; the log says "closed by the user … not a crash" |
| `kill -SEGV`, then a start | a crash report, "SIGSEGV" in the log |
| Back with the crash report open | closes it |
| Help › About | version 0.58.2, the commit and the build date |

## 5. The cassette and the linear stage over MCP

The release APK on the Android 16 emulator, driven from the Mac (`adb forward`) by
[`cassette.py`](../tools/mcp-cassette-test/cassette.py) and
[`stage.py`](../tools/mcp-cassette-test/stage.py):

| | Cassette housing | Linear stage (two plugins) |
|---|---|---|
| Calls | 121, all succeeded | all succeeded |
| Time | 340 s (the emulator draws on the Mac's GPU through its pipe; 0.41.0a took 45 s on a Galaxy Z Fold) | 84.6 s (76.8 s in 0.48.1a, recording both times) |
| Volumes and checks | side B 9563.73 mm³ and each screw 26.17 mm³, as in 0.41.0a; side A 8729.41 mm³ (8729.04 in 0.41.0a); no interference between the halves | 7 bodies, all closed; no interference |

The cassette's thread-fit check, which compares exported meshes, now finds each screw 0.0026 mm into
its tapped thread, where 0.41.0a's run found 0.049 mm of clearance: upstream's modelled M2 threads now
fit with almost nothing between them (side A's extra 0.37 mm³ fits the tapped threads removing a little less).
The exact check (`inspect.interference`, the five screws against side A) finds no interference, so
the overlap is the meshes' faceting; it took 114 s on the emulator.

## 6. Not tested

- Any real device: a phone or tablet by finger, DeX with a mouse, an Adreno GPU (CPU bodies), or
  OpenGL ES on a real GPU. The cold-start fix most needs a device whose shader compile is slow.
- Upstream's new pen wheel with an S Pen.
