# 0.75.0a on the Android emulator and a Samsung foldable

What the port changed for upstream 0.75.0 and how it was tested. Before the release, all of it was on
the Android emulator (the `solidcraft` AVD, API 36, Apple M2), at a tablet's size (2560×1600) and at a
phone's (2400×1080 at 480 dpi, sideways and upright). After it, the published APK was tried on a real
device: see [On a real device](#on-a-real-device).

## What changed in the port

- **Letting go of a dragged part.** Upstream 0.75.0 has the port's fix from 0.72.1a
  ([#40501](https://github.com/tangency-labs/solidcraft/pull/40501)). The port keeps two corrections
  for an Undo that waits behind the move, still offered upstream in
  [#41770](https://github.com/tangency-labs/solidcraft/pull/41770).
- **Timed batches over MCP.** Upstream now times the readings at the start of a batch itself. The
  port's own timer wrote over some of those times, so a measure could be reported as taking about
  0 ms. Found by upstream's tests in the merge, and fixed before this release; only the reported
  times were wrong, never a result.

## Older designs

16 designs saved by earlier versions (219 bodies), opened in 0.74.0a and then in 0.75.0a over the
MCP server: every volume, area, count of faces, name, feature and error is the same.

On OpenGL ES, with the shading in corners, a bracket, a spoked wheel, a thickened loft, two designs
with gears and threads, and the gearbox below draw correctly.

## Letting go of a part

The gearbox attached to [#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26) (658
steps), its roller dragged and let go:

- **A tap on another ribbon tab at once** shows that tab, while the move computes behind a progress
  bar with a Cancel.
- **Ctrl+Z at once** shows *Undo: Queued*; the move lands, then is taken back, and every joint has
  the angle it had before. Twice.
- **Cancel with an Undo waiting** cancels both, and the drag before it stays.
- **Saved and opened again**, every joint has the angle it was left at.

## Touch

- **Press Pull**, which now moves the whole face: a tap takes the face, it starts at 2 mm, and the
  arrow drags by finger. Dragged to 8 mm, the block's volume was exactly right.
- **A two-finger tap** on a face opens its menu, and ends a chain of lines without a stray point.
  **A three-finger tap** undoes. Both were made with touch events, not real fingers.
- **The lens** in the Line tool shows the spot under a sliding finger, and lifting places the point.
- **A phone held sideways**: a quick and a slow tap on a folded tab open its tools and they stay.
  **Upright** and sideways, the start page fits.

## The MCP server

It connects, and refuses a wrong token. Opening, measuring, saving, opening again, a new design, a
timed batch and Undo work, and saving outside the agent's folder is refused.

## The rest

- **Updating** over 0.74.0a keeps the settings, the MCP token among them.

## On a real device

A Samsung foldable (SM-F971B, Android 17) on 28 December 2026. First with touches sent over adb, the
device unfolded:

- **Updating** from 0.67.1c kept the layout. At the first start the 3D view was there in under 4 s.
- **The gearbox** opens through Android's file picker and draws correctly. With Touchscreen navigation
  off, its roller was dragged and let go: a tap on another ribbon tab at once shows that tab while the
  move computes, and Ctrl+Z at once puts everything back as it was.
- **Saved** (with Capture Position) and opened again after a restart, it shows in under 2 s.
- **Three more designs**, with a gear and a thread, a hinge and components, open and draw correctly.
- **The lens** follows a sliding finger in the Line tool, and lifting places the point on the corner it
  snapped to. The closed outline was extruded, its arrow dragged by finger to 25 mm, and undone.
- **Leaving the app and coming back** keeps the open design as it was.

Then by hand, with real fingers, recorded and checked:

- **One finger** turns the view, **two fingers** zoom and pan it.
- **A two-finger tap** on a face opens its menu, and **a three-finger tap** undid an Extrude.
- **Folded**, on the outer screen, the same design was still open, in the layout for small windows;
  turning, zooming, panning, picking a face and its menu work there. **Unfolded** again, the full layout
  came back with the design and the view kept.

No crash and no "not responding" in the log.

## Not tried

A long press by hand, a pen, plugins and DeX; the port's tests for them pass. Nor were upstream's new tools, one by one, apart from Press Pull.
