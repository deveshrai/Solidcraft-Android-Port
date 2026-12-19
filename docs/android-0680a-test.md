# Testing the Android port 0.68.0a

0.68.0a is upstream SolidCraft 0.68.0 with the port's changes, and one new fix: with a finger,
Enter on the number pad moves to the next empty value box
([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)).

- [1. The merge](#1-the-merge)
- [2. The Enter fix](#2-the-enter-fix)
- [3. The checks](#3-the-checks)
- [4. On a Pixel 9](#4-on-a-pixel-9)

## 1. The merge

Upstream 0.68.0 changed 846 files, 17 of them carrying port changes; one conflict, in
`crates/ui-egui/src/lib.rs`. Upstream moved its desktop app to the web's input hook
(`raw_input_hook_with_input`: Pencil mode, the pen's wider tap, pen button jobs) and dropped the
desktop-only hook, `raw_input_hook_with_pointers`, which the Android app calls. The port keeps that
hook, now marked as the port's: the web hook takes a pen's touches out of egui's input, which on
Android would make a pen box-select where it turns the view
([why](android.md#pens-upstreams-input-stream)). Upstream's desktop and web apps use theirs.

Upstream 0.68 also builds QuickJS for the browser; Apple's clang has no wasm32 target, so the sync
script's browser check now builds it with the NDK's clang. Upstream's assets check now covers
`docs/screenshots`, so two port screenshots from 0.67.1a got their attribution rows.

## 2. The Enter fix

On 0.67.1c (a Galaxy Z Fold, real fingers), Enter on the pad with only a rectangle's width typed
showed "the corners must differ in x and y": Enter places the shape with the pointer for the values
not typed, and a lifted finger leaves none, so the height was zero. In `sketch_dims.rs` (the Touch
input area): with a finger, Enter in a box moves to the next box while a later one is still empty,
as Tab does, and doesn't place; the number pad follows the focus (`touch_keyboard::allow`). Enter
with every later box typed places the shape as before. A mouse, a pen and a hardware keyboard's
Enter are unchanged.

## 3. The checks

- A new UI test, `a_fingers_enter_on_the_number_pad_moves_to_the_next_empty_box` (`viewport.rs`):
  a finger's first corner, the width box tapped, 2 0 Enter on the pad: nothing placed, the height
  box has the focus and the pad; 1 0 Enter: a 20 by 10 rectangle. Without the fix it fails (the
  focus stays on the width box).
- The Touch input area (29 tests), the `sketch_dims` and `touch_keyboard` tests (88), clippy with
  `-D warnings` for the desktop (with tests) and for Android, and `scripts/android-sync.sh
  --check-only`: fmt, layers, assets, lists, touchpoints, markers, strings, the browser build, and
  every area's tests.

## 4. On a Pixel 9

The release build (arm64) installed over 0.63.0a, portrait; the owner's real fingers, with a
screen recording and Android's `getevent`:

| Step | Result |
|---|---|
| Rectangle tool: first corner, tap the width box, 2 5 Enter on the pad | The focus and the pad move to the height box; nothing placed |
| 6 1 Enter | A rectangle 25 by 61 mm, fully constrained; no error |
| Three-finger taps after it (fingers 0 to 17 ms apart, lifted within 0.18 s, no slide) | Each undid a step: the sketch's finish, the rectangle, the sketch |
| Three-finger taps in an empty sketch | Nothing (nothing to undo) |

Three-finger undo had been reported not to work on another phone (#13); on the Pixel it does, so
that phone may keep three-finger gestures for the system. Asked in #13.
