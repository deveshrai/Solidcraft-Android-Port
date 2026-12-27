# 0.74.0a on the Android emulator

What the port changed for upstream 0.73.0 and 0.74.0 and how it was tested. All of it was on the
Android emulator (the `solidcraft` AVD, API 36, Apple M2), at a tablet's size (2560×1600) and at a
phone's (2400×1080 at 480 dpi, sideways and upright). **No real device yet.**

## What changed in the port

- **Letting go of a dragged part.** Upstream 0.74.0 has the port's fix from 0.72.1a
  ([#40501](https://github.com/tangency-labs/solidcraft/pull/40501)), so the port's own copy is gone.
- **Undo while a move computes**, two corrections, offered upstream in
  [#41770](https://github.com/tangency-labs/solidcraft/pull/41770): when the move fails or is
  cancelled, a waiting Undo no longer takes back the edit before it, and an Undo asked for after a
  later command is kept.

## Letting go of a part

The gearbox attached to [#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26) (658
steps, saved by an earlier version), its front roller dragged and let go:

- **A tap on another ribbon tab at once** shows that tab in the first picture taken after it, within
  about half a second. The move computes behind a progress bar with a Cancel, and is in the design
  after about 5 s.
- **Ctrl+Z at once** shows *Undo: Queued* behind the move; the move lands, then is taken back.
- **Cancel with an Undo waiting** cancels both, and the drag before it stays.

## The rest

- **Updating** over 0.72.1a keeps the settings.
- **Older designs** open and draw on OpenGL ES, with the shading in corners: a bracket, a spoked
  wheel and a thickened loft saved by 0.69.0, and threads and a gear from 0.40. The gearbox opens on
  Vulkan too.
- **Saving** the gearbox after a drag asks whether to keep the new position, writes the file back to
  the device's Download folder, and it opens again with the part where it was left. The file is of
  format 103.
- **The lens** in the Line tool: it shows the spot under a sliding finger, and lifting places the
  point, snapped. Near the ribbon the lens's top edge is behind the ribbon
  ([known](android-known-issues.md#for-the-next-release)).
- **A phone held sideways**: a folded tab opens its tools and they stay. **Upright** and sideways,
  the start page fits.
- **Opening a design while a sketch tool is in use** puts it in a tab behind the one shown. That is
  upstream's choice, so a drawing isn't interrupted.

## Not tried

A pen, two- and three-finger taps, the MCP server, plugins and DeX were not tried again on this
version; their tests pass. Nor were upstream's new tools, one by one.
