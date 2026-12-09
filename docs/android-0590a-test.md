# Testing the Android port 0.59.0a

0.59.0a is upstream SolidCraft 0.59.0 (from 0.58.2, through 0.58.3) with the port's changes, and
two fixes to Back that testing on a real device found. It was tested on a **Pixel 9** (Android 17,
Tensor G4 with a Mali-G715 GPU, so bodies are built on the GPU) by finger and over MCP, and on the
Android 16 Pixel Tablet emulator (arm64) that earlier releases were tested on.

- [1. The merge](#1-the-merge)
- [2. The checks](#2-the-checks)
- [3. A cold start](#3-a-cold-start)
- [4. Back](#4-back)
- [5. By finger on the Pixel 9](#5-by-finger-on-the-pixel-9)
- [6. Crash reports](#6-crash-reports)
- [7. The cassette and the linear stage over MCP](#7-the-cassette-and-the-linear-stage-over-mcp)
- [8. Found, not fixed](#8-found-not-fixed)
- [9. Not tested](#9-not-tested)

## 1. The merge

One file conflicted: `AGENTS.md`, where upstream added two rules (all geometry maths in solidcore;
only `crates/kernel` uses truck) next to the port's shortened header and its Android skill row; it
keeps both. Every other upstream change to files the port touches merged cleanly, among them the
agent chat, the issue report, the viewport, the toolbar and the pen preferences.

Designs are format 84, upstream's own; the port has no pending format change of its own. Designs
saved by 0.58 rebuild their fillets and booleans once, beside the window, when first opened.

## 2. The checks

`scripts/android-sync.sh --check-only`, on the merge and again on the release's last commit: fmt,
clippy for Android and the desktop, the browser build, layers, assets, touchpoints, markers and
every area's tests. The new `back.rs` has a test of its own.

## 3. A cold start

`am start`, with a screenshot as fast as the device gives them; times from the start command.

| Device | The app drawn | The 3D view |
|---|---|---|
| Pixel 9, the first start after installing over 0.41.0a | in the first screenshot (1.6 s), "Preparing the 3D view…" | by 4.8 s; GPU tessellation ready 4.6 s after the process started |
| Pixel 9, after a force-stop | in the first screenshot (1.8 s) | by 4.3 s |
| Emulator, the Mac's GPU (MoltenVK) | by 1.2 s | by 1.5 s |
| Emulator, software Vulkan (llvmpipe) | by 4.9 s (black before) | by about 11 s |

On the Pixel the window is never black: the shaders compile beside it, as 0.58.2a made them, and
on a real GPU the window's own calls don't wait behind the compile as they do on the emulator.

**A launch with the screen off** on software Vulkan (the emulator without `-gpu host`), the case
that 0.51.0a had Android stop as not responding: no ANR, still on Vulkan, and the app was drawn
when the screen came on.

## 4. Back

On the Pixel 9 Back did nothing: Android 17 hands Back to the activity's back callback, which
queued it, and the app, drawing nothing while idle, only took it at its next frame, after the next
touch. Java now releases a permit with each result it posts (Back, a picker's answer, a finished
copy), and a thread waits on it and asks for a frame. Back also left the app with About or Messages
still open: it now closes any of the app's windows (each publishes `dialog:window` while drawn), and
Messages, which has no Escape of its own, last. On Android 16 one press reached the app both as a key
and through the callback, and now that the callback wakes the app, counted twice: a press within
200 ms of the last is the same press.

| Back with… | Pixel 9 (Android 17) | Emulator (Android 16) |
|---|---|---|
| The Help menu open | closes it | closes it |
| About | closes it | closes it |
| Keyboard Shortcuts (Settings) | not tried | closes it |
| Messages | closes it | closes it |
| About over Messages | About, then Messages, then the app leaves | the same |
| Crash Reports | closes it | closes it |
| A sketch tool (Rectangle) | ends the tool | not tried |
| Nothing open | the app goes to the background | the same |

## 5. By finger on the Pixel 9

With `adb shell input`, which sends one finger:

| Test | Result |
|---|---|
| One finger in the 3D view | orbits |
| The view cube's Home | back to the home view |
| New Sketch, a tap on the XY plane | the sketch opens on it |
| Rectangle: a drag, then a tap | the first corner, a preview with its sizes (the keyboard stays down until a field is tapped), then the rectangle |
| A tap on one of its lines (upstream 0.59) | the line's size, 22.50 mm, beside it |
| A tap on that size, 30, Enter | "Dimension applied"; the line is 30.00 mm |
| One finger dragged across the sketch from empty space | the selection box selects the rectangle |
| The crosshair, then a finger held in the view | the crosshair above the finger, its leader to the finger, the profile under it lit |
| Cancel in the ribbon | the sketch is gone |

## 6. Crash reports

| Test | Pixel 9 |
|---|---|
| The first start after installing over 0.41.0a | "Android closed it to free memory; not a crash" |
| `am force-stop`, then a start | "closed by the user (swiped away or from Settings); not a crash" |
| `am crash` (a Java exception), then a start | a crash report, "Java exception" in the log |
| Help › About | version 0.59.0, the commit and the build date |

`kill -SEGV` needs root, which the Pixel doesn't have; 0.58.2a tested it on the emulator.

## 7. The cassette and the linear stage over MCP

The release build, driven from the Mac through `adb forward` by
[`cassette.py`](../tools/mcp-cassette-test/cassette.py) and
[`stage.py`](../tools/mcp-cassette-test/stage.py). The stage's two plugins (bbonsen's Gears 0.10.0 and
TechSquidTV's Extrusions 0.3.0) were copied to the Pixel's agent folder for the run and removed after.

| | Pixel 9 | Emulator (the Mac's GPU) |
|---|---|---|
| Cassette housing | 121 calls, all succeeded, 107.6 s | 121 calls, all succeeded, 63.4 s |
| Its volumes | side B 9563.73 mm³, side A 8729.41 mm³, each screw 26.17 mm³, all closed: as 0.58.2a | the same |
| Exact interference, the five screws against side A | none, 26.9 s | not run (none in 0.58.2a) |
| Linear stage (two plugins) | 60 calls, all succeeded, 18.9 s; 7 bodies, all closed; no interference | the same, 10.4 s |

0.58.2a's cassette took 340 s on the emulator while the Mac was busy with a release build; 0.41.0a's
took 45 s on a Galaxy Z Fold. The slowest calls on the Pixel were the side-A STL exports for the
fit check (5.6 s each). The mesh fit check finds each screw 0.0026 mm into its tapped thread on
both, as on 0.58.2a: upstream's modelled M2 threads fit with almost nothing between them, and the
exact check finds no interference, so it is the meshes' faceting.

## 8. Found, not fixed

- **On a phone held upright a sketch's panel runs off the screen**: the Sketch panel opens beside
  the Browser and its right side, with Finish, is cut off. Finish Sketch is in the ribbon too.
- **Crash reports show their time in UTC**: a report from 03:22 in India lists as "9 Dec, 21:52".
  Upstream's crash list reads the report's UTC stamp, on the desktop too.

Both are in [android-known-issues.md](android-known-issues.md).

## 9. Not tested

- Two-finger pan and pinch: adb sends one finger.
- A tablet in the hand, DeX, an Adreno GPU (CPU bodies), and OpenGL ES on a real GPU.
- Upstream's pen wheel and Line strokes with a pen.
