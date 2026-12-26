# 0.72.1a on the Android emulator

What the port changed for upstream 0.72.1 and how it was tested. All of it was on the Android
emulator (the `solidcraft` AVD, API 36, Apple M2), at a tablet's size (2560×1600) and at a phone's
(2400×1080 at 480 dpi, sideways and upright). **No real device yet.**

## What the port fixed

- **Letting go of a dragged part froze the app** ([#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26)). The parts' cuts were
  computed again on the window's own thread. They now compute in the background
  (`crates/ui-egui/src/joint_drag.rs`).
- **Undo while the move computes** took back the step before the move, and the move landed anyway.
  Found here, on the emulator, by pressing Ctrl+Z right after letting go. Undo and Redo now wait
  their turn, from the keys, the buttons and a three-finger tap, which presses Ctrl+Z
  (`undo_during_a_slow_release_takes_that_move_back`).
- **The app's window.** Upstream moved its desktop app to a window layer of its own; the Android app
  stays on the earlier one, kept in the port ([android-sync.md](android-sync.md)).

## Letting go of a part

The gearbox attached to #26, its front roller dragged and let go, then a tap at once:

| | 0.71.0a | 0.72.1a |
|---|---|---|
| The tap waited | 4.57 s | 0.37 to 0.39 s (four runs) |
| The move is in the design after | 4.57 s | about 4.5 to 5 s |

- **Ctrl+Z at once** shows *Undo: Queued* behind the move; the move lands, then is taken back. A
  second Ctrl+Z takes back the drag before it, a third says there is nothing to undo. The Undo button
  does the same.
- **Leaving the app** right after letting go, and coming back: the design is still open and the move
  lands.

![A move computing, with an Undo waiting](screenshots/android/undo-queued-0721a.jpg)

## The rest

- **Updating** over 0.71.0a keeps the settings.
- **Older designs** open and draw: on Vulkan a bracket, a spoked wheel and a thickened loft saved by
  0.69.0, and threads and a gear from 0.40; on OpenGL ES the bracket and the threads. The wheel shows
  a warning on one step, as it did in 0.71.0a.
- **Saving**: Save As opens Android's picker, and the file is of format 101.
- **A phone held sideways**: a tab opens its tools and they stay, one finger turns the view, a tap
  turns the crosshair on. **Upright**: the window fits.

## Not tried

A pen, two- and three-finger taps, the lens, the MCP server and DeX were not tried again on this
version; their tests pass. Nor was a theme with blur
([known](android-known-issues.md#planned-larger)).
