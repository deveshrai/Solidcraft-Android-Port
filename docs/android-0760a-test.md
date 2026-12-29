# 0.76.0a on the Android emulator and a Samsung foldable

What the port changed for upstream 0.76.0 and how it was tested: before the release on the Android
emulator (the `solidcraft` AVD, API 36, Apple M2), at a tablet's size (2560×1600) and at a phone's
(2400×1080 at 480 dpi, sideways and upright), with touches sent over adb; after it
[on a real device](#on-a-real-device), with real fingers too.

## What changed in the port

Nothing new of its own. It still carries two changes offered upstream that 0.76.0 doesn't have yet:

- the two corrections for an Undo that waits behind a dragged part's move
  ([#41770](https://github.com/tangency-labs/solidcraft/pull/41770));
- the shading in corners on OpenGL ES ([#39620](https://github.com/tangency-labs/solidcraft/pull/39620)).

## Older designs

16 designs saved by earlier versions (219 bodies), opened in 0.75.0a and then in 0.76.0a over the
MCP server: every volume, area, count of faces, name, feature and error is the same.

On OpenGL ES, with the shading in corners, a detailed enclosure draws correctly.

## Letting go of a part

The gearbox attached to [#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26) (658
steps), its roller dragged and let go:

- **A tap on another ribbon tab at once** shows that tab while the move computes.
- **Ctrl+Z at once** shows *Undo: Queued*; the move lands, then is taken back, and every joint has
  the angle it had before.
- **Ctrl+Z after the move** puts every joint back too.

## Touch

- **Press Pull** starts at 2 mm, and its arrow drags by finger: dragged to 9 mm, the block's volume was
  exactly right.
- **A two-finger tap** on a face opens its menu, **a three-finger tap** undoes, and **a long press**
  opens the wheel.
- **The lens** in the Line tool shows the point the finger snaps to, and lifting places it.
- **A phone held sideways**: a quick and a slow tap on a folded tab open its tools and they stay.
  **Upright**, the layout fits.

## The MCP server

It connects, and refuses a wrong token. Opening, measuring, saving, opening again, a new design, a
timed batch and Undo work, and saving outside the agent's folder is refused.

## The rest

- **Updating** over 0.75.0a keeps the settings, the MCP token among them.
- **Starting**: the 3D view was there 4.9 s after the first start, and 1.4 s after a later one.

No crash and no "not responding" in the log.

## On a real device

A Samsung foldable (SM-F971B, Android 17), unfolded, on 29 December 2026, with the published release.
First with touches sent over USB:

- **Updating** over 0.75.0a kept the settings and layout.
- **A sketch** with the lens, **an Extrude** dragged by its arrow, and **two- and three-finger taps** work.
- **A new design** saved and opened again after a restart, and two older designs open and draw correctly.
- **Turning a simple box** ran at 121 frames per second.
- **Leaving the app and coming back** kept the open Extrude.

Then by hand, with real fingers: the Extrude arrow, a long press, and repeated three-finger taps to undo.

No crash in the log.

## Found

When Android's display size setting changes while SolidCraft runs, the app keeps the size of text and
buttons it started with, until it is restarted. Taps still land where they should. The code behind it
is the same in 0.75.0a. It is in [the known issues](android-known-issues.md#for-the-next-release).

## Not tried

A design saved by 0.75.0a and the outer screen, on the real device; a pen, plugins and DeX anywhere. Cancel with an Undo waiting, and saving after a drag, were
tried in [0.75.0a](android-0750a-test.md) and not again. Nor were upstream's new tools, one by one.
