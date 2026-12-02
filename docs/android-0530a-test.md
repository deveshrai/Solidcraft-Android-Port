# Testing the Android port 0.53.0a

0.53.0a is upstream SolidCraft 0.53.0 with the port's changes. This page says what was checked
before its release, and how.

- [1. The merge](#1-the-merge)
- [2. The checks](#2-the-checks)
- [3. On the emulator](#3-on-the-emulator)
- [4. Not tested](#4-not-tested)

## 1. The merge

Upstream 0.51.1, 0.51.2, 0.52.0 and 0.53.0: 4,777 commits. Eleven files conflicted with the port's
changes, and each kept both sides. Four needed more than that:

- **Drop-down menus.** Upstream now draws every drop-down's rows in the UI kit's shared menu, so
  the port's change that lets a finger scroll a long drop-down moved there
  (`crates/ui-kit/src/menu_popup.rs`). A finger dragging a row scrolls the list; a mouse still
  drags a row onto the ribbon to pin it.
- **Crash reports.** Upstream shows each report as a card with Delete, Report and Copy path. The
  port's **Save a copy** (port issue #4) is now under an opened card.
- **Graphics start-up.** egui-wgpu no longer has the start-up hook and the sample counts the app
  read. The app now uses upstream's own helpers for its anti-aliasing (MSAA), as the desktop
  and web apps do.
- **Design files.** Upstream reads current designs without building a JSON tree first. Designs
  from port releases up to 0.40.0-rc.3b, which name the port's retired helical-thread changes,
  still open: they take the older path, where the threads become upstream's modelled threads.

## 2. The checks

`scripts/android-sync.sh --check-only` passes: formatting, clippy for Android and the desktop,
the browser build, layers, assets, lists, skills, the registered upstream files and markers, and
every port area's tests (touch input, design files including the saved-design corpus, the MCP
server, crash reports, OpenGL ES, GPU tessellation, plugins).

Two things in the checks changed:

- Upstream's new kernel-coupling check judges what a tree adds to `origin/main`. After a merge that
  is the port before it, so every upstream addition counted. `android-sync.sh` now judges it
  against the upstream release merged; the port adds nothing.
- Four ui-egui tests fail the same way on a clean upstream 0.53.0 checkout (three trip egui's
  texture check in the test harness; one ball-joint drag is 0.16° off). They are listed under
  `upstream_failures` in `scripts/android-port-areas.json`.

## 3. On the emulator

An arm64 Android emulator (2560 × 1600, software Vulkan), the debug APK:

- The app starts on Vulkan with 4x MSAA, and the GPU tessellation is ready, with no errors.
- The ribbon's tabs and group drop-downs answer taps.
- With the display at 2560 × 800, Surface › Create is taller than the room below it and shows its
  scroll arrows. A finger dragged up through its rows scrolled them by about three and a half rows;
  the drop-down stayed open and no command started.

## 4. Not tested

- A phone, a tablet or a Googlebook, and OpenGL ES on a real GPU.
- Save a copy on a real crash report (no report was waiting on the emulator); its test passes.
- The DeX mouse offset ([#9](https://github.com/deveshrai/Solidcraft-Android-Port/issues/9)), for
  a Galaxy Tab S12 in DeX later this week.
