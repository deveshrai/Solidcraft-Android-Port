# Testing the Android port 0.69.2a

0.69.2a is upstream SolidCraft 0.69.2 with the port's changes, and fixes for dragging a Move arrow
with a finger ([#23](https://github.com/deveshrai/Solidcraft-Android-Port/issues/23)) and for
saving without Android's file picker
([#24](https://github.com/deveshrai/Solidcraft-Android-Port/issues/24)).

- [1. The merge](#1-the-merge)
- [2. A finger on a Move arrow](#2-a-finger-on-a-move-arrow)
- [3. Saving without a file picker](#3-saving-without-a-file-picker)
- [4. A finger with a pen in use](#4-a-finger-with-a-pen-in-use)
- [5. The checks](#5-the-checks)
- [6. On the emulator](#6-on-the-emulator)

## 1. The merge

Upstream 0.69.1 and 0.69.2 changed 18 files, 4 of them carrying port changes. Design format 98, as
in 0.69.0.

## 2. A finger on a Move arrow

Two bugs. The Move arrows' grab area exists only while the pointer is on an arrow, and a press is
matched against the frame before it, so a press with its first moves in the same frame went to the
view, which turned. `apps/solidcraft-android/src/pointers.rs` now gives the press a frame of its
own, the first moves the next one, and the release one after that.

Then a finger's lift takes the pointer away in the same frame, and `crates/ui-egui/src/gizmo.rs`
returned before it ended the drag: the next touch ended it instead, at its own position, and the
part jumped. The drag now ends where the finger last was. Upstream 0.69.2 has the same code.

Test: `a_quick_finger_drags_an_arrow_not_the_view` (the arrow takes a quick drag, and a tap
elsewhere afterwards leaves the value alone).

## 3. Saving without a file picker

With the Files app missing or turned off, the picker can't start. Android then also reports a
"cancelled" result later, which must not end the save that replaced it, so every request has its
own code. A save or an export goes to `Download/SolidCraft` instead, and the message that says so
waits until the file is written. Opening has no such fallback: the other picker Android offers is
the photo picker, which can't pick a design.

## 4. A finger with a pen in use

With a pen in use, a finger's drag during a sketch tool should turn the view (upstream's
`a_finger_drag_during_a_tool_places_no_point`), and that test failed. Two of the port's rules kept
it from doing so: a finger on the sketch's geometry (here its origin) drags that geometry, and a
finger elsewhere in a sketch draws the selection box. Both now apply only with no tool running.

The emulator then showed a third: the finger's lens placed a point where the finger lifted, though
the finger had turned the view. The lens now leaves a finger that turns the view alone (test:
`a_finger_turning_the_view_gets_no_lens_and_places_no_point`, which failed before).

## 5. The checks

`scripts/android-sync.sh --check-only --no-build` passed: the repository checks, the port's
registered files, markers and strings, formatting, clippy for Android and the desktop, the browser
build, and every port area's tests (13 filters, 401 test runs; a test two filters match
counts twice). The touch-related tests of `solidcraft-ui-egui` passed too (2,499, 4 ignored), run again after the lens fix of section 4.

## 6. On the emulator

The Android emulator (the `solidcraft` AVD, API 36, 2560×1600), with a virtual touchscreen for the
finger; no real device.

- **Move arrow:** quick drags moved the part 3 times out of 3, and 0 out of 3 with the old timing.
  A tap on empty space afterwards left it where it was, and applied the Move, as upstream means it to.
- **Files app turned off:** Save As, a second save (numbered), Save to the same file, STEP export,
  and reopening from Open Recent after a restart. Open says the picker is missing.
- **Files app on:** Save As, a cancelled Save As, and Open right after it.
- **Gestures:** tap to select, one-finger orbit, two-finger pan, pinch, long press, two-finger tap
  (the menu), three-finger tap (undo), a quick tap on a ribbon group's name; in a sketch, a line
  by taps and a box selection.

These ran on test builds made while fixing. On the build with every fix in (`1b4ed05169`), the
touch part again: with a finger alone, a slide in the Line tool places its point where it lifts;
after a stylus tap, a finger's drag from the origin and one on empty space turn the view and place
nothing; one quick drag of the Move arrow moves the part, and a tap on empty space applies it with
no jump. Saving was not repeated on it: its code had not changed.

The same quick drag on the X arrow, before the fix (left) and after (right):
![A quick finger drag on a Move arrow, before and after](screenshots/android/move-arrow-before-after-0692a.jpg)
