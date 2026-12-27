# 0.75.0a on the Android emulator

What the port changed for upstream 0.75.0 and how it was tested. All of it was on the Android
emulator (the `solidcraft` AVD, API 36, Apple M2), at a tablet's size (2560×1600) and at a phone's
(2400×1080 at 480 dpi, sideways and upright). **No real device yet.**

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

## Not tried

A real device, a pen, plugins and DeX; the port's tests for them pass. Nor were upstream's new
tools, one by one, apart from Press Pull.
