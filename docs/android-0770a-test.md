# 0.77.0a on a Pixel 9 and the Android emulator

What the port changed for upstream 0.77.0 and how it was tested before the release, on
29 December 2026:

- on a **Pixel 9** (Android 17), with touches sent over USB and a virtual pen: no real fingers, and no
  real pen;
- on the **Android emulator** (Apple M2), with touches sent over adb: the `solidcraft` AVD (API 36) at a
  tablet's size (2560×1600) and a phone's (2400×1080 at 480 dpi, sideways and upright), and an
  Android 14 one with desktop windows.

## What changed in the port

- **Learn pen button** ([#27](https://github.com/deveshrai/Solidcraft-Android-Port/issues/27)), in Settings › Input › Pen & Touch.
- **The picture in a desktop window** whose shadow Android leaves to the app ([#9](https://github.com/deveshrai/Solidcraft-Android-Port/issues/9), [#10](https://github.com/deveshrai/Solidcraft-Android-Port/issues/10)).
- **A new display size** reaches the running app.
- **The finger lens** is drawn above a sketch's value boxes.
- **Settings on a phone held upright**: drop-downs stay on one line, and the Pen & Touch page fits.

It still carries two changes that upstream merged after 0.77.0: the corrections for an Undo that waits
behind a dragged part's move ([#41770](https://github.com/tangency-labs/solidcraft/pull/41770)), and the
shading in corners on OpenGL ES ([#39620](https://github.com/tangency-labs/solidcraft/pull/39620)).

## The pen's button

On the Pixel, with a virtual pen that sends its button as the key F20, which SolidCraft doesn't know:

- **Learn pen button**, then the button: the page says it is learned.
- The button then opens the pen wheel at the pen's tip, also after a restart.
- **Forget** removes it, and it stays forgotten after a restart.

![Learn pen button on the Pen & Touch page of a Pixel 9](screenshots/android/learn-pen-button-pixel-0770a.jpg)

## A desktop window on Android 14

The emulator was set to leave a window's shadow to the app. In 0.75.0a (left) the drawing surface is
80 px larger than the window on each side: the picture is shifted and cut off, and a tap on the gear
where it is drawn does nothing. In 0.77.0a (right) the picture fills the window, also after resizing it
and after opening the notification shade, and the gear opens Preferences. Full screen is as before.

![0.75.0a, shifted and cut off, and 0.77.0a, filling the window](screenshots/android/desktop-window-shadow-emu-0770a.jpg)

This is one way to get the fault reported in Samsung DeX. Whether it is what happens on the
reporters' tablets isn't known: no device here shows it.

## Also on the Pixel

- **Display size**: larger, smaller and back in Android's settings, while the app runs; its text and
  buttons follow each time.
- **The lens** covers the value boxes of a rectangle, not the reverse.
- **Modelling**: a rectangle, Finish Sketch, an Extrude of 10 mm, Undo and Redo.
- **Updating** over 0.68.0b works.

## Older designs

On the emulator, 16 designs saved by earlier versions (219 bodies), opened in 0.76.0a and then in
0.77.0a over the MCP server: every volume, area, count of faces, feature and error is the same. Four
designs saved by 0.76.0a open, save and open again with the same bodies.

That doesn't test the sketches that move in 0.77.0 (a line, circle or arc tangent to a spline, conic
or ellipse): a body made from one keeps its saved shape, so its volume wouldn't show it.

On OpenGL ES, with the shading in corners, a detailed enclosure draws correctly.

## Letting go of a part

On the emulator, the gearbox attached to [#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26) (658 steps), its roller
dragged and let go:

- **A tap on another ribbon tab at once** shows that tab while the move computes.
- **Ctrl+Z at once** shows *Undo: Queued*; every joint ends at the angle it had before.
- **Ctrl+Z after the move** puts every joint back too.

## Touch

On the emulator:

- **Press Pull**: its arrow dragged to 9 mm, then OK; the block's volume is exactly right.
- **A two-finger tap** on a face opens its menu, **a three-finger tap** undoes, and **a long press**
  opens the wheel.
- **At a phone's size**, sideways and upright, the layout fits.

## The MCP server

It connects, and refuses a wrong token. Opening, measuring, saving, opening again, a new design, a
batch and Undo work, and saving outside the agent's folder is refused.

## The rest

**Updating** over 0.76.0a keeps the settings, the MCP token among them.

No crash and no "not responding" in the log, on the Pixel or the emulator.

## Not tried

A real pen, real fingers, Samsung DeX, a Samsung device and plugins. Nor upstream's new tools, one by
one.
