# Testing the Android port 0.67.1b

0.67.1b is 0.67.1a with one fix: a two-finger tap in a tool no longer draws a stray shape or
corner ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)).

- [1. The fault](#1-the-fault)
- [2. Real fingers, measured](#2-real-fingers-measured)
- [3. The fix](#3-the-fix)
- [4. The checks](#4-the-checks)
- [5. On the Galaxy Z Fold](#5-on-the-galaxy-z-fold)
- [6. Not tested](#6-not-tested)

## 1. The fault

On 0.67.1a, finger-only on an Honor Magic V5, ending a tool with a two-finger tap sometimes left
"messy extra lines" (#17). On a Galaxy Z Fold with 0.67.1a, seven two-finger taps by real fingers
in the Rectangle tool placed a stray first corner (its value boxes at the fingers) most times, and
once drew a whole rectangle; none ended the tool cleanly (a screen recording).

egui makes the first finger the mouse. Real fingers land a moment apart, so the first finger's
press reached egui alone, frames before the second finger. 0.67.1a then moved egui's pointer to
the second finger, so the still first finger would not click; but that made the press a
press-and-drag. With a tool open and no pen used, upstream's touch navigation leaves the fingers to
the tool, and the Rectangle, Circle and Polygon tools draw by press and drag: a corner, or a whole
shape. The Fold's tests of 0.67.1a used a virtual touchscreen whose fingers landed in the same
frame, and the Line tool, which doesn't draw by dragging, so they missed it.

## 2. Real fingers, measured

Android's `getevent` on the Fold's inner touchscreen, while the owner tapped:

| Gesture | Landed after the first finger | Lifted |
|---|---|---|
| Two-finger taps (11) | 0 to 66 ms (0, 7, 8, 8, 8, 16, 17, 24, 25, 33, 66) | together, or the second about 7 ms first; 98 to 315 ms after landing |
| Three-finger taps (2) | 8 and 16 ms; 0 and 19 ms | 8 to 12 ms apart, 95 to 199 ms after landing |
| One-finger taps | | 32 to 182 ms after landing, still |

No finger of a tap slid more than a few units of 4096, well within the tap's 16 points; every tap
lifted within its 0.4 s.

## 3. The fix

`apps/solidcraft-android/src/pointers.rs`: a lone finger's press waits 0.1 s
(`FINGER_PRESS_WAIT`) before egui has it. A second finger landing meanwhile drops the press and
its release, so the tool sees only the tap's right-click. A lift hands the press to egui just
before the release (a one-finger tap is as quick as before); a slide of more than 16 points, a pen
joining, or the end of the wait hands it over where the finger landed. A second finger that comes
later still moves the pointer to it, as in 0.67.1a. Pens and the mouse never wait. The 0.1 s
covers every landing measured above.

## 4. The checks

`cargo fmt --check`; the 14 `pointers::` tests (new: `a_second_finger_drops_the_first_fingers_waiting_press`,
`a_lone_fingers_press_reaches_egui`, `a_later_second_finger_takes_the_first_fingers_click_away`);
clippy with `-D warnings` for the desktop (with tests) and for Android.

## 5. On the Galaxy Z Fold

The release build (arm64) installed over 0.67.1a. Real fingers on 0.67.1a first (a screen
recording and `getevent`); then 0.67.1b with the virtual touchscreen of the
[0.67.1a test](android-0671a-test.md#5-on-the-galaxy-z-fold), now with fingers that land apart in
time as the measured ones did:

| Step | 0.67.1a | 0.67.1b |
|---|---|---|
| Rectangle tool, a two-finger tap on empty space, real fingers (7 taps on 0.67.1a 8 to 25 ms apart; 4 on 0.67.1b 7 to 16 ms apart) | A stray first corner most times, once a whole rectangle; the tool stayed on | No stray corner or shape: two taps ended the tool, two cancelled the rectangle being drawn (a corner and a dragged preview), as a right-click does |
| Rectangle tool, a two-finger tap, virtual fingers 25 ms apart, the second lifting first | A stray first corner, value boxes at the fingers, the right-click on a box's text menu | The tool ended; no corner, no geometry |
| The same with fingers 66 ms apart, the first lifting first | | The tool ended; no corner |
| Two one-finger taps in the Rectangle tool | A rectangle | A rectangle |
| A three-finger tap, fingers 12 ms apart | | The rectangle undone |
| A one-finger press and drag in the Rectangle tool | | The rectangle drawn from where the finger landed; left as a preview with its value boxes when the finger lifts (below) |

A rectangle dragged out by a finger isn't finished when the finger lifts: upstream finishes it at
the pointer's latest position, which egui-winit clears in the frame a finger lifts. The release
and that clearing are untouched by 0.67.1b, so this is as before; two taps draw it.

## 6. Not tested

- 0.67.1b with real fingers beyond the four taps above: #17 on the Honor Magic V5.
- A finger's press and drag in the Rectangle tool on 0.67.1a, to confirm the unfinished drag is
  as before.
- A sketch tool's value boxes still run from a finger (the corner they ride beside follows it), so
  a finger can't tap one and its number pad doesn't come up (#17); listed in
  [known issues](android-known-issues.md).
