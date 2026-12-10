# Testing the Android port 0.60.0a

0.60.0a is upstream SolidCraft 0.60.0 (from 0.59.0) with the port's changes. It was tested on the
Android 16 Pixel Tablet emulator (arm64) that earlier releases were tested on, on the Mac's GPU and
on software Vulkan. It has not been tried on a real device yet.

- [1. The merge](#1-the-merge)
- [2. A crash at the first command, found by the checks](#2-a-crash-at-the-first-command-found-by-the-checks)
- [3. The checks](#3-the-checks)
- [4. A cold start](#4-a-cold-start)
- [5. Back](#5-back)
- [6. Crash reports](#6-crash-reports)
- [7. The cassette and the linear stage over MCP](#7-the-cassette-and-the-linear-stage-over-mcp)
- [8. Not tested](#8-not-tested)

## 1. The merge

2301 upstream commits. Two files conflicted; both keep both sides:

- `crates/ui-egui/src/control_job.rs`: upstream now computes a batch's steps off the window thread
  past steps that leave the design as it is (a view change, a selection), and scripts too; and it
  runs a batch that asks for `timings` on the window thread, so the run's own clock reads the work.
  The port keeps a timed batch off the window thread (a minute-long boolean on a tablet was an ANR,
  0.24.0b) with each step's time taken where it computed, and now stores each time by the step's
  place in the batch, so a step passed over doesn't move the times after it. The port's
  `a_timed_batch_computes_off_the_window_thread` test now has a view step in the middle.
- `crates/ui-egui/src/viewport.rs`: upstream's menu click and its Switch to Radius / Diameter on a
  circle or arc being drawn, with the port's crosshair release and hold.

Upstream's new app ID (`io.tangencylabs.solidcraft`) names the desktop window and the Flatpak
folders; the Android app keeps its own (`io.solidcraft.android`) and its data where it was.

Designs are format 85, upstream's own; the port has no pending format change of its own. Designs
saved by 0.59 rebuild their fillets, booleans, shells, lofts, splits and imports once, beside the
window, when first opened.

## 2. A crash at the first command, found by the checks

Upstream 0.60 moves Cam's commands into a crate of their own (`solidcraft-engine-cam`), which each
program hands to the engine with `solidcraft_engine_app::install()` first thing; a program that
skips it stops at its first command lookup, on purpose, so that nothing runs without them. The
Android app didn't call it: 0.60.0 as merged would have closed at its first command. Three of the
MCP server's tests caught it. The app now calls it at the start of `run`, and the MCP tests in
their server helper (on the Mac the linker drops upstream's install-at-load for a test binary that
names nothing in the crate).

## 3. The checks

`scripts/android-sync.sh --check-only` on the release's last commit: fmt, clippy for Android and
the desktop, the browser build, layers, assets, touchpoints, markers and every area's tests, and a
debug APK.

## 4. A cold start

Installed over 0.59.0a, data cleared, `am start`, with a screenshot as fast as the emulator gives
them; times from the start command.

| Emulator | The app drawn, with the 3D view |
|---|---|
| The Mac's GPU (MoltenVK) | in the first screenshot after the start (1.9 s); GPU tessellation ready 1.5 s after the graphics came up |

**A launch with the screen off** on software Vulkan (the emulator without `-gpu host`): no ANR for
SolidCraft, still on Vulkan (llvmpipe), GPU tessellation ready 45 s later, and the app drawn when
the screen came on. Android's own system UI was reported as not responding during the emulator's
software-drawn boot, before SolidCraft started.

## 5. Back

| Back with… | Emulator (Android 16) |
|---|---|
| The Help menu open | closes it |
| About | closes it |
| Messages | closes it |
| About over Messages | About, then Messages |
| Crash Reports | closes it |
| Nothing open | the app goes to the background |

## 6. Crash reports

| Test | Emulator |
|---|---|
| `am force-stop`, then a start | no report |
| `am crash` (a Java exception), then a start | "SolidCraft closed unexpectedly", 0.60.0a · 2af0f66, android · aarch64 |
| The emulator killed with the app running, then a start | a report that the session "ended without" closing |
| Help › About | version 0.60.0, commit 2af0f66d38, built 2026-12-10 |

## 7. The cassette and the linear stage over MCP

The release build, driven from the Mac through `adb forward` by
[`cassette.py`](../tools/mcp-cassette-test/cassette.py) and
[`stage.py`](../tools/mcp-cassette-test/stage.py). The stage's two plugins (bbonsen's Gears 0.10.0 and
TechSquidTV's Extrusions 0.3.0) were copied to the agent folder for the run and removed after.

| | Emulator (the Mac's GPU) | 0.59.0a, the same emulator |
|---|---|---|
| Cassette housing | 121 calls, all succeeded, 68.7 s | 63.4 s |
| Its volumes | side B 9563.73 mm³, side A 8729.41 mm³, each screw 26.17 mm³, all closed | the same |
| The mesh fit, each screw in its thread | −0.0026 mm (the meshes' faceting) | the same |
| Linear stage (two plugins) | 60 calls, all succeeded, 10.1 s; 7 bodies, all closed; no interference | 10.4 s |
| A timed batch over MCP: hole, `view.fit`, hole, hole | every step timed where it computed (6.8, 0.1, 5.3, 20.5 ms) | — |

## 8. Not tested

- A real device: no phone, tablet, foldable, DeX or Googlebook has run 0.60.0a.
- Two-finger pan and pinch: adb sends one finger.
- Settings kept through an update from 0.59.0a: the cold start cleared the app's data.
- Upstream's new Assemble mode and Capture position with a finger.
