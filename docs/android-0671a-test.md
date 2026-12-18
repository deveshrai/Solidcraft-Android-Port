# Testing the Android port 0.67.1a

0.67.1a is upstream SolidCraft 0.67.1 (from 0.64.0) with the port's changes, code mode left out,
and taps of two and three fingers (#13, #14, #18). It was tested on a Galaxy Z Fold (SM-F971B,
Android 17, inner screen) with a virtual touchscreen made by Android's `uinput` tool. Real fingers
haven't tried it yet.

- [1. The merge](#1-the-merge)
- [2. Code mode](#2-code-mode)
- [3. Taps of two and three fingers](#3-taps-of-two-and-three-fingers)
- [4. The checks](#4-the-checks)
- [5. On the Galaxy Z Fold](#5-on-the-galaxy-z-fold)
- [6. Not tested](#6-not-tested)

## 1. The merge

4539 upstream commits past 0.64.0, through 0.65.0, 0.66.0, 0.67.0 and 0.67.1. Four files
conflicted, and each keeps both sides:

- `crates/ui-egui/src/control.rs`: a timed batch's total is the port's per-step timings
  (`ahead_timings`) when there are any, else upstream's new time computed ahead (`ahead_ms`).
- `crates/ui-egui/src/control_job.rs`: upstream added `batch_timed` (for answers read ahead) and
  `batch_refused`; the port's rule that a timed batch computes ahead stays, except for a profiled
  one, which must do the work where the profile measures it.
- `crates/ui-egui/src/viewport.rs`: upstream's "placing an anchor" guard sits beside the port's
  touch-handle and crosshair-hold guards on the same condition.
- `Cargo.lock`: upstream's, with the port's own dependencies resolved again; no upstream version
  changed.

No port string collides with upstream's. Upstream 0.67.1 folds its format changes to 95; the port
has none pending, so 0.67.1a writes 95 too. 0.67.1a installs over 0.64.0a and keeps its settings.

Upstream 0.66.0 has [#32853](https://github.com/tangency-labs/solidcraft/pull/32853), the fix for
[#27064](https://github.com/tangency-labs/solidcraft/issues/27064), which the port profiled: an
agent's long run of design changes no longer works out every mated pair of the whole body again.

## 2. Code mode

Upstream 0.67.0's `run_script` runs an agent's TypeScript program on QuickJS through `rquickjs`
0.15. `rquickjs-sys` ships bindings for a list of targets that has no Android one, so the crate
doesn't build for Android. Upstream already leaves the runtime out on 32-bit Windows and FreeBSD;
the port adds Android to that list in `crates/script` (`Cargo.toml`, `src/ts/mod.rs`,
`src/ts/tests.rs`) and says why in `src/ts/unavailable.rs`. A new area in
`scripts/android-port-areas.json`, "TypeScript code mode", lists the four files, their markers and
upstream's 66 `ts::` tests, which still run on the desktop.

## 3. Taps of two and three fingers

`apps/solidcraft-android/src/pointers.rs` watches the fingers of each touch gesture (`TapTracker`):
two or three fingers that all lift within 0.4 s of the first landing, none sliding more than 16
points, are a tap. Two fingers become a right-click at the middle of where they landed; three
become Ctrl+Z. A pen in the gesture, a cancelled finger or a fourth finger make no tap.

The Fold found two faults in the first build, both fixed before the release:

- **The menu was the view's, not the face's.** The right-click came in the frame the last finger
  lifted, while upstream's touch navigation still took the fingers for a pan, so the view found
  nothing under the pointer. The tap now waits for the next frame without touches
  (`a_tap_waits_for_a_frame_without_touches`).
- **The Line tool got a stray point.** egui makes the first finger the mouse, so a still first
  finger clicked where it lifted: a two-finger tap after a line added a segment to the first
  finger. When a second finger lands, egui's pointer now moves to it, just after its touch, so the
  first finger's press is a drag that upstream's touch navigation owns, never a click
  (`a_second_finger_takes_the_first_fingers_click_away`). This also stops a pinch with one still
  finger clicking in a tool.

## 4. The checks

`scripts/android-sync.sh --check-only` on the merge (`3b60ca5681`): fmt, clippy for Android and the
desktop, the browser build, layers, assets, touchpoints, markers, every area's tests and a debug
APK, all passing (4 h 27 min, with the APK below building beside it). The browser build needs a
clang that targets wasm for QuickJS's C code: on macOS, Homebrew's LLVM through
`CC_wasm32_unknown_unknown` and `AR_wasm32_unknown_unknown`. Then fmt, both clippy runs and the 12
`pointers::` tests again on the release's last commit.

## 5. On the Galaxy Z Fold

A release build (arm64) installed over 0.64.0a. A virtual multi-touch screen (protocol B) was
registered with `adb shell uinput`, the size of the inner screen, its coordinates turned to match
the screen's 180° rotation; fingers land 80 px apart. Screenshots after each step:

| Step | Result |
|---|---|
| Two-finger tap on empty space | The view's menu at the fingers |
| Box, then a two-finger tap on its top face | The face selected and its menu open (Create Sketch, Extrude, Shell…), first build: the view's menu (fixed) |
| Three-finger tap after the box | The box undone, the timeline empty |
| Sketch on the face, Line: two points, then a two-finger tap | One line; the chain ended, nothing added at the first finger (first build: a second segment to the first finger, fixed) |
| A second two-finger tap | The Line tool ended |
| Three-finger tap in the sketch | The line undone |
| On the published APK: a line dimensioned to 42 mm, a two-finger tap on empty space, then one on the dimension | The Dimension tool ended; the dimension selected and its menu open (Repeat, Toggle Driven Dimension, Delete…); Delete removed it |
| Two fingers moved 400 px together | The view panned by the fingers' travel; no menu, no point |
| Two fingers spread from 150 to 650 px | The view zoomed about the point between them; no menu, no point |
| One-finger taps throughout (ribbon tabs, OK, Create Sketch in the menu) | Each did what a tap does |

## 6. Not tested

- **Real fingers**: they land and lift tens of milliseconds apart and roll a little, where the
  virtual ones were exact. #13, #14 and #18 are asked to try it; the 0.4 s and 16-point limits are
  the ones to tune from what they report.
- A two-finger tap on a sketch constraint, on a phone, and in
  DeX with a mouse (the mouse never makes a finger tap, so nothing should change).
- Code mode, which isn't on Android.
