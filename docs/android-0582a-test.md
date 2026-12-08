# Testing the Android port 0.58.2a

0.58.2a is upstream SolidCraft 0.58.2 (from 0.57.0, through 0.58.0 and 0.58.1) with the port's
changes, and one fix of its own: the window no longer stays black at a cold start. No device was at
hand, so everything here ran on the Android 14 emulator (arm64, Vulkan on the Mac's GPU through
MoltenVK).

- [1. The merge](#1-the-merge)
- [2. The checks](#2-the-checks)
- [3. A cold start](#3-a-cold-start)
- [4. On the emulator](#4-on-the-emulator)
- [5. Not tested](#5-not-tested)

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

## 5. Not tested

- Any real device: a phone or tablet by finger, DeX with a mouse, an Adreno GPU (CPU bodies), or
  OpenGL ES on a real GPU. The cold-start fix most needs a device whose shader compile is slow.
- Upstream's new pen wheel with an S Pen.
