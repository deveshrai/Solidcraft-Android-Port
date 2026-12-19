# Testing the Android port 0.68.0b

0.68.0b is 0.68.0a with one fix: a quick finger tap on a ribbon group's name opens its list
([#20](https://github.com/deveshrai/Solidcraft-Android-Port/issues/20)).

## The cause

The report: after the two-finger menu, the ribbon's drop-downs sometimes didn't open. On a Pixel 9
with 0.68.0a, an 80 ms tap on a group's name (Create, Forms, Sketch) never opened its list, with or
without the two-finger menu first; a 300 ms hold did, and so did an 80 ms tap on the arrow above
the name.

Since 0.67.1b a lone finger's press waits up to 0.1 s for a second finger
(`apps/solidcraft-android/src/pointers.rs`, `hold_press`). A finger lifted within the wait reached
egui as press, release and `PointerGone` (egui-winit's, at every lift) in one frame. With the
pointer already gone, egui had nowhere to test the release against, so a widget that waits for
egui's click (the group's name, `ribbon.rs`'s `lresp.clicked()`) missed it; the arrow acts on the
press and worked. Real taps are often shorter than 0.1 s, so it happened only sometimes.

## The fix

A finger lifted within the wait gets its press in that frame and its release, with `PointerGone`,
in the next. The test `a_lone_fingers_press_reaches_egui` checks the two frames.

## On a Pixel 9

A virtual touchscreen (`adb shell uinput`), 80 ms taps, on a 0.68.0b build:

- Create's name: the list opened at the first tap (on 0.68.0a it didn't).
- A two-finger tap in the view: the menu opened; a tap in the view closed it; then Sketch's name
  and Modify's name each opened their list at the first tap.

Not tried with real fingers before the release.
