# Testing the Android port 0.69.0a

0.69.0a is upstream SolidCraft 0.69.0 with the port's changes, and three new ones: a lens above a
finger in sketch tools ([#3](https://github.com/deveshrai/Solidcraft-Android-Port/issues/3)), a
choice for a finger's long press
([#19](https://github.com/deveshrai/Solidcraft-Android-Port/issues/19)), and STEP files too big
for the device's memory refused before they are read
([#21](https://github.com/deveshrai/Solidcraft-Android-Port/issues/21)).

- [1. The merge](#1-the-merge)
- [2. The lens](#2-the-lens)
- [3. A finger's long press](#3-a-fingers-long-press)
- [4. STEP files too big for the memory](#4-step-files-too-big-for-the-memory)
- [5. The checks](#5-the-checks)
- [6. On the emulator](#6-on-the-emulator)

## 1. The merge

Upstream 0.69.0 changed 1,414 files, 20 of them carrying port changes; one conflict, a `mod` line
in `crates/ui-egui/src/lib.rs` (upstream's `tspline_edit` beside the port's `touch_pick`), kept
both. Design format 98, as upstream's. Upstream's new app ID (`io.tangencylabs.solidcraft`) is
for its desktop packages; the Android app's data folders don't use it.

The MCP area's test filter, `mcp_server`, also matched upstream's updater tests; one of them,
`a_running_mcp_server_holding_the_installation_is_closed_and_a_window_is_left_alone`, fails on
this Mac (the copied `sleep` it ends reports SIGKILL where it expects SIGTERM). The port doesn't
change the updater; the filter is now `prefs::mcp_server::`, the port's own MCP page.

## 2. The lens

`crates/ui-egui/src/touch_loupe.rs`, with two hooks in `viewport.rs`. While one finger is down on
the view in a sketch tool, a lens above it shows the spot under it 2.5 times larger: the view's
picture painted again at 2.5 times its size and clipped to the lens (no second render of the
scene), then the shapes drawn over the view since the picture (the sketch, the snap marker, the
tool's preview), copied and scaled. A cross marks the finger. Near the top of the view the lens
goes beside the finger. The zoom is lowered on a device whose largest viewport can't hold the
view at 2.5 times.

On the emulator the first version only showed: a slide in the Line tool placed nothing when the
finger lifted, as a slide isn't a click, so aiming with the lens and lifting did nothing. Now a
slide the tool took no notice of (no point placed, the design unchanged) ends with the tool's
click where the finger lifted, through a tap's path, snapping and all. A tool that draws by
dragging (a rectangle) already did its work and gets no click.

Tests (Touch input area): the lens shows above a finger in the Line tool with the sketch copied
into it, and not after the lift, with the preference off, without a tool or for a mouse; a tap
lands where it does with the lens off; a slide and lift places the point where a tap there would.

## 3. A finger's long press

`crates/ui-egui/src/finger_hold.rs`, one hook in `select_other.rs`: Preferences › Pen & Touch ›
A finger's long press, Select Other (the default), Search Commands or the wheel. A pen's hold
keeps Select Other. Test: `a_fingers_hold_opens_what_the_preference_says`.

## 4. STEP files too big for the memory

The crash in #21 (SIGABRT while importing a 476 MB STEP file on a phone) is memory: reading a STEP
file takes many times its size. On a Mac, 0.61's CLI peaked at 63 to 86 times the file
(a 10.8 MB file 0.93 GB, a 43 MB one 3.3 GB, a 45 MB plate 2.85 GB). Upstream estimates 32 times
against half of the machine's memory and, when it doesn't fit, warns and opens the file (#15588):
a computer falls back on swap. Android has none and closes the app, losing the open design. On
Android the port refuses such a file before it is read, naming the memory it needs and what the
device can spare (`crates/engine/src/cmd/file.rs`, `memory_check`; area "Memory on Android").

On the emulator (4 GB, so 1.9 GB to spare): a 100 MB STEP file was refused ("needs about 3.1 GB of
memory to read, and this device can spare 1.9 GB… the file was not opened"), and the open sketch
was untouched. A 43 MB file, which the estimate lets through (1.4 GB), opened: the app peaked at
2.0 GB (47 times the file), with 0.5 GB of the emulator's memory left at the lowest. So the
estimate runs low, and the half of the memory it allows leaves the room. The 476 MB file of #21
needs about 15 GB by the estimate, against 8 GB to spare on a 16 GB phone: refused.

## 5. The checks

`scripts/android-sync.sh --check-only --no-build`: fmt, clippy for Android and the desktop, wasm,
layers, assets, touchpoints, markers, strings, and every area's tests passed (after the MCP filter
above).

## 6. On the emulator

The Pixel 9 wasn't connected, so the device test ran on the Android emulator (the `solidcraft` AVD,
API 36, 2560×1600, the Mac's GPU through `-gpu host`), with a virtual touchscreen (`adb shell
uinput`) for the finger:

- In the Line tool, a finger sliding: the lens followed above it, showing the grid, the snap
  marker and the rubber-band line magnified; lifting placed the point; a second slide and lift
  finished the line. ![The lens above a finger drawing a line](screenshots/android/finger-lens-line-0690a.jpg)
- Preferences › Pen & Touch shows both new rows; with "The wheel" chosen, a long press on the view
  opened the pen wheel round the finger.
  ![Preferences › Pen & Touch](screenshots/android/finger-prefs-0690a.jpg)
  ![The wheel a finger's long press opens](screenshots/android/finger-hold-wheel-0690a.jpg)
- #21 as in section 4; the published build's refusal:
  ![A STEP file too big for the memory, refused](screenshots/android/step-too-big-0690a.jpg)

Not tried with real fingers before the release: the emulator's virtual touchscreen lands and lifts
exactly. A finger held still for a while in a tool is upstream's long press, a right-click, which
ends the tool; the lens is for a finger that slides.
