# Testing the Android port 0.67.1c

0.67.1c is 0.67.1b with one fix: a finger can tap a sketch tool's value box, which then brings up
the number pad ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)).

- [1. The fault](#1-the-fault)
- [2. The fix](#2-the-fix)
- [3. The checks](#3-the-checks)
- [4. On a device](#4-on-a-device)

## 1. The fault

Finger-only (an Honor Magic V5, #17), the value boxes that pop up while drawing, such as a
rectangle's width and height, couldn't be used: the number pad that a dialog's value field has
never came up. On a Galaxy Z Fold with 0.67.1a, a virtual finger tapping a rectangle's width box
moved the rectangle's second corner to the tap, and the boxes with it, twice in a row.

Two things in upstream's `crates/ui-egui/src/sketch_dims.rs` meet a finger badly:

- The boxes keep clear of egui's pointer (`off_pointer`, `rectangle_input_positions`…), so they
  never cover what a mouse points at. A finger has no hover: it is the pointer only while it
  touches. A finger landing on a box moved the box away in that frame, the tap then landed on the
  view, and the view moved the corner there.
- The boxes are drawn with `placement_field`, which doesn't note itself as a value field
  (`note_value_focus`), and the number pad (`touch_keyboard.rs`) opens only for one.

## 2. The fix

In `sketch_dims.rs` (registered in the port's Touch input area): the boxes keep clear of the
pointer unless the app's latest pointer is a finger (`app.pointers.latest()`, the platform's
pointer stream; a mouse and a pen are kept clear of as before), and a box notes itself as a value
field, which only the number pad reads, and only for a finger or a pen.

## 3. The checks

- A new UI test, `a_finger_tap_on_a_tools_value_box_focuses_it_with_the_number_pad`
  (`viewport.rs`, beside the port's other finger tests): a finger's first corner, then a finger's
  tap on the width box: the corner stays, the box has the focus, the number pad shows. Without
  the fix it fails as the device did (the corner moved to the tap).
- The `sketch_dims`, `touch_keyboard` and Touch input area tests (102), `cargo fmt`, clippy with
  `-D warnings` for the desktop (with tests) and for Android, `android-port.py touchpoints` and
  `markers`.

## 4. On a device

The release build (arm64) on a Galaxy Z Fold, installed over 0.67.1b; the owner's real fingers, with
a screen recording:

| Step | 0.67.1a | 0.67.1c |
|---|---|---|
| Rectangle tool: a finger places the first corner, then taps the width box | The box moved away and the corner moved to the tap (virtual finger) | The box stays put, takes the focus and the number pad opens under it (twice) |
| Type 50 (then 23) on the pad, then tap the second corner | | A rectangle 50.00 mm wide (then 23.00 mm), its height where the finger tapped |
| Enter on the pad with only the width typed | | "the corners must differ in x and y" (below); the width stays typed |

Enter places the shape at once, with the pointer for the values not typed (upstream's way). A
mouse's pointer is out on the view; a finger's lift leaves none, so the height is zero and the
command refuses the rectangle. The width stays in its box and the next tap finishes the shape.
Listed in [known issues](android-known-issues.md).
