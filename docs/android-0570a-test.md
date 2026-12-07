# Testing the Android port 0.57.0a

0.57.0a is upstream SolidCraft 0.57.0 with the port's changes. This page says what was checked
before its release, and how.

- [1. The merge](#1-the-merge)
- [2. The checks](#2-the-checks)
- [3. On a Galaxy Z Fold in DeX](#3-on-a-galaxy-z-fold-in-dex)
- [4. Found and fixed](#4-found-and-fixed)
- [5. Not tested](#5-not-tested)

## 1. The merge

Upstream 0.54.0, 0.54.1, 0.55.0, 0.56.0 and 0.57.0: 8,231 commits. Seven files conflicted with the
port's changes, and each kept both sides. Three needed more than that:

- **Pen and touch.** Upstream now has its own pen and touch input: a **Pen & Touch** page in
  Settings, a number pad for values, and its own record of which fingers to ignore or promote. The
  port's touch preference (touchscreen navigation, on by default on Android) moved to that page
  with upstream's, and the port's finger picks (`touch_pick`) pass through upstream's new
  `TouchSources`: a finger drags sketch geometry and dialog arrows, draws the selection box in a
  sketch and picks with the crosshair as before.
- **The open picker.** Upstream's file picker now takes a list of file-type filters (for its new
  part, assembly and drawing files). Android's picker shows every file, as before.
- **The CLI's tests.** Upstream builds most integration tests into one binary per crate, so the
  port's saved-design corpus runs as `--test integration design_corpus::`.

The skill router and the crash-safety skill each had to lose a few words to stay under upstream's
new length caps with the port's lines in them.

## 2. The checks

`scripts/android-sync.sh --check-only` passes: formatting, clippy for Android and the desktop,
the browser build, layers, assets, lists, skills, the registered upstream files and markers, and
every port area's tests (touch input, design files including the saved-design corpus, the MCP
server, crash reports, OpenGL ES, GPU tessellation, plugins).

The eight tests listed under `upstream_failures` in `scripts/android-port-areas.json` (egui's
texture and time checks in the test harness, a ball-joint drag) pass on a clean upstream 0.57.0
checkout and in the port, so the list is empty.

Designs saved by 0.57.0a are format 81, upstream's own: upstream's release notes say 80, but its
0.57.0 tag carries one pending format change on top.

## 3. On a Galaxy Z Fold in DeX

A Galaxy Z Fold (SM-F971B, Android 17, One UI 9.0) with wireless DeX on a 1920 × 1080 TV, the
signed arm64 release APK installed over 0.53.0a (settings and files kept):

- **It starts** on the TV in a window, on Vulkan, and shows upstream's new File menu (New Part,
  New Assembly, New Drawing File) and Settings pages (Pen & Touch), with the port's MCP server page.
- **The mouse lines up** ([#9](https://github.com/deveshrai/Solidcraft-Android-Port/issues/9),
  [#10](https://github.com/deveshrai/Solidcraft-Android-Port/issues/10)). A USB mouse pointer swept
  across each edge of the Extrude button in 2 px steps; where the button lit up, minus its drawn
  edge, as the window opened, moved, resized and maximized and restored:

  | Window | Top | Bottom | Left | Right |
  |---|---|---|---|---|
  | As opened | -1.0 | +0.8 | +1.0 | +0.9 |
  | Moved | +1.2 | +1.1 | -1.1 | +0.9 |
  | Resized | -0.6 | +1.4 | -0.9 | +0.9 |
  | Maximized, then restored | -0.7 | +1.4 | -1.1 | +0.9 |

  All within the 2 px step, as with 0.53.0a. A window snapped to half the screen (304 px wide)
  folds its ribbon into group buttons and keeps working.
- **A part built over MCP.** Claude Code on a computer on the same Wi-Fi built a USB-C charger from
  a product photo, sized by its USB-C port (8.94 × 3.26 mm): a 44.7 × 20.5 × 55 mm body with rounded
  rims, the recessed front plate, the port with its tongue, and Europlug pins (4 × 19 mm, 19 mm
  apart). Every step showed live on the TV. Its volume matched a hand calculation at each stage
  (48,164 mm³ against 48,172 expected; the difference is the fillets on the curved rims), it
  follows its parameters (`check_parameters` at other port widths rebuilt without errors), and the
  saved `.sc` and the STEP export measure the same on the desktop CLI (8,886.74 mm², 52 faces).
- **Linked files.** The charger saved as an assembly (`.scasm`) linking a part file (`.scprt`) over
  MCP; File › Open picked the assembly through Android's picker and it opened. Its link to the part
  file is shown as missing: see [android-known-issues.md](android-known-issues.md).

## 4. Found and fixed

- **An agent was refused on every design opened through File › Open** ("the active design is
  outside the folders this caller may use"). Upstream 0.55 confines an MCP server given a folder to
  that folder; the port's server always names the agent's folder, and Android's picker opens a
  design into the app's private folder. The server now follows the open design, as
  `solidcraft-cli mcp` does when no folder is named; the agent's own file calls stay confined to
  its folder. Checked on the Fold: `inspect_design` on the picked assembly answers.

## 5. Not tested

- A phone or a tablet held in the hand, a Googlebook, and OpenGL ES on a real GPU.
- Upstream's new number pad and pen input with a real pen.
- Mouse double-clicks on files in Android's picker on the DeX TV didn't open them; a tap did, and a
  double-click on a folder did. Not looked into yet (the picker is Android's).
