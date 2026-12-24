# 0.71.0a on the Android emulator

What the port changed for upstream 0.71.0 and how it was tested. All of it was on the Android
emulator (the `solidcraft` AVD, API 36, Apple M2), at a tablet's size (2560×1600) and at a phone's
(2400×1080 at 480 dpi, sideways and upright). **No real device yet**: speed, and how a real phone's
OpenGL ES driver copes, are unknown.

## What the port fixed

- **An empty 3D view on OpenGL ES.** Upstream's shading in corners (Ambient occlusion), now on for
  everyone, left the view empty. Its depth buffer was made as a kind OpenGL ES seems to keep in use
  when the view's own should take its place; made as a texture, like the shading's other pictures,
  the view draws (one line in `crates/viewport-gpu/src/view/ao.rs`).
- **The folded toolbar closed at once under a finger.** On a small screen upstream folds the
  toolbar's tools behind its tabs. A finger's tap opened them and the lift closed them again
  (`crates/ui-egui/src/toolbar.rs`).
- **The crosshair button on a phone.** Upright it was half off the screen; sideways it covered *Look
  At* in the Sketch panel. It now takes the first free place around the view bar.
- **A quick tap on the crosshair button did nothing** when it was shorter than about 0.12 s. The
  port holds a lone finger's press back for a moment, in case a second finger lands, and the button
  then no longer saw a finger (`crates/ui-egui/src/touch_pick.rs`).
- **The lens** was fitted to upstream's new way of drawing the view.

Each of the toolbar and crosshair fixes has a test beside upstream's own
(`a_fingers_tap_keeps_the_folded_ribbons_panels_open`,
`the_crosshair_button_stays_clear_on_a_phone`, `the_crosshair_button_lets_a_finger_pick`).

## On the emulator

- **Updating** over 0.69.2b keeps the settings.
- **Older designs** open and draw, on Vulkan and on OpenGL ES: a bracket, a spoked wheel and a
  thickened loft saved by 0.69.0, and threads and a gear from 0.40. The wheel shows a warning on one
  step, which wasn't looked into. A bracket saved again in 0.71.0a reopens with everything in place.
- **Touch**: one finger turns the view, a long press opens the wheel, the crosshair picks. The lens
  and the Move arrows were tried on this version's first build.
- **Saving**: Save As opens Android's picker; with the Files app off, the name box saves to
  Download/SolidCraft.
- **A phone held sideways**: the tabs open their tools and they stay; the Create menu opens and
  scrolls by finger; a sketch starts on a face picked with the crosshair.
- **A phone held upright**: a wide bracket fits when it opens and with the Home view; the Sketch
  panel fits the screen. View › Isometric still leaves the bracket running off the side
  ([known](android-known-issues.md#for-the-next-release)): use the Home button.
- **The MCP server**: a wrong token is refused, the 42 tools are listed, a box made over it appears
  on the screen, and turning the server off closes the port.
- **Seen from below** a part is almost black in the new look, on Vulkan and OpenGL ES alike. Classic
  shows its underside in a mid grey. Reported upstream as
  [#36733](https://github.com/tangency-labs/solidcraft/issues/36733).
- **Settings** are saved when the app is left. A change made just before the app was killed on
  screen was lost.

## Speed

Turning the threads design by a finger, on OpenGL ES, frames a second over 12 s, two runs each:

| 3D look | Corner shading | Frames a second |
|---|---|---|
| New (Clean studio) | on | 61, 61 |
| New (Clean studio) | off | 56, 57 |
| Classic | off | 59, 60 |

All are about the screen's 60: on the emulator, which draws with the Mac's graphics, the new look
costs nothing that shows. It says little about a phone. If the view is slow there, turn off **Ambient
occlusion** or choose **Classic**, both under Settings › Graphics.

![An older design in the new look](screenshots/android/new-look-0710a.jpg)

A phone held sideways, with the Create menu open, and in a sketch:
![The Create menu on a phone-sized screen](screenshots/android/phone-create-0710a.jpg)
![A sketch on a phone-sized screen, the crosshair button beside the view bar](screenshots/android/phone-sketch-0710a.jpg)

A phone held upright:
![A bracket on an upright phone-sized screen](screenshots/android/phone-upright-0710a.jpg)
