# Testing the Android port 0.64.0a

0.64.0a is upstream SolidCraft 0.64.0 (from 0.63.0) with the port's changes, a pen that hovers,
and a pen button that Android sends as a key (#12). It was tested on a Galaxy Z Fold (SM-F971B,
Android 17, inner screen) with a pen and a Bluetooth key made by Android's `uinput` tool.

- [1. The merge](#1-the-merge)
- [2. A hovering pen, and a pen button sent as a key](#2-a-hovering-pen-and-a-pen-button-sent-as-a-key)
- [3. The checks](#3-the-checks)
- [4. The pen on the Galaxy Z Fold](#4-the-pen-on-the-galaxy-z-fold)
- [5. Not tested](#5-not-tested)

## 1. The merge

1858 upstream commits past 0.63.0. One file conflicted, and it keeps both sides:

- `crates/ui-egui/src/control_job.rs`: upstream now answers a batch's readings ahead, beside the
  window (#31677); the port times a timed batch's steps where they compute (`--timings` over MCP).
  One watcher now times the readings and the design changes, and upstream's
  `batch_computes_ahead` lets a timed batch compute ahead as the port's did. The port's test of a
  timed batch also sends one that starts with a reading.

No port string collides with upstream's. Upstream 0.64.0 folds its format changes to 91; the port
has none pending, so 0.64.0a writes 91 too. Upstream's new app ID is its desktop packages'; the
Android app keeps `io.solidcraft.android`, so 0.64.0a installs over 0.63.0a.

## 2. A hovering pen, and a pen button sent as a key

0.63.0a reported a pen only while it touched. Two of #12's findings needed more:

- **A hovering pen** reached nothing: no highlight, no tooltip, and a side-button click with the
  pen above the screen did nothing. The patched winit now reports a lone pen's hover as the
  pointer, as a browser does (`CursorEntered`, `CursorMoved`, then `CursorLeft` when it goes out
  of range), and a barrel button pressed while hovering as that button's click where the pen is.
- **The OPPO AI Pen's button** never shows in the pen's events (`buttons=0x0` in #12's log): the
  pen sends it as `KEYCODE_F21` from a separate Bluetooth keyboard device. The patched winit now
  takes F21, and Android's stylus button keys (`STYLUS_BUTTON_PRIMARY` and `SECONDARY` as the
  first button, `TERTIARY` as the second), as the pen's button at the pen's last place, if the
  pen was seen in the last 5 s and isn't touching. Otherwise the key stays a key.

`src/pointers.rs` names both a pen's, so upstream's pen handling (the pen wheel) sees a pen.

## 3. The checks

`scripts/android-sync.sh --check-only` on the release's last commit: fmt, clippy for Android and
the desktop, the browser build, layers, assets, touchpoints, markers and every area's tests, and a
debug APK (2 h 21 min). The pen reader's tests now also feed it a barrel click while hovering and a
plain hover. The winit patch is checked to equal a diff against stock winit 0.30.13.

## 4. The pen on the Galaxy Z Fold

A virtual tablet pen (tip, eraser, two barrel buttons, pressure, tilt) and, in a separate process,
a Bluetooth keyboard with one key, F21 (scan code 191, as #12's pen sends). Android listed the
pen as a touchscreen stylus on the inner screen. Its coordinates arrived turned 180° there, so the
test sent each point turned back.

| Step | Result |
|---|---|
| The pen hovers over a Browser row | The row lights up; it goes back when the pen leaves |
| The pen hovers over Extrude | Its tooltip opens |
| A barrel click with the pen hovering over the view | The pen wheel opens there |
| The pen hovers over the view and leaves; F21 1 s later | The pen wheel opens where the pen was |
| The pen hovers over Origin in the Browser and leaves; F21 1 s later | Origin's menu opens |
| F21 6 s after the pen left | Nothing |
| A pen drag with nothing open | The view turns |
| A tap with the barrel held (0.63.0a's click) | The pen wheel opens |
| A finger drag | The view turns |

The first hover also brought upstream's offer to turn on Pencil mode, which upstream shows when it
first sees a pen.

![The pen hovering over Extrude: its tooltip](screenshots/android/pen-hover-tooltip-fold-0640a.jpg)

![F21 after a hover over the view: the pen wheel](screenshots/android/pen-key-wheel-fold-0640a.jpg)

![F21 after a hover over Origin: its menu](screenshots/android/pen-key-row-menu-fold-0640a.jpg)

## 5. Not tested

- A real OPPO AI Pen (#12): the test's key device sends what #12's log shows, but whether the
  pen's key and its hover arrive as they did there is for #12 to confirm.
- A real pen that sends Android's stylus button keys.
- Settings › Pen's button jobs, which still don't apply on Android.
