# SolidCraft for Android and Googlebook OS

![SolidCraft for Android and Googlebook OS: the same cassette housing built over MCP on a Googlebook-sized screen, an Android tablet and an Android phone, each finishing at its real time](docs/screenshots/android/hero-cassette-race-0410a.gif)

*One cassette housing, 121 MCP calls, on three screens, played 3× faster: the Android emulator in a
laptop-sized window standing in for a Googlebook (39.8 s), a Galaxy Tab (41.8 s) and a Pixel 9
(66.5 s) ([MP4](docs/screenshots/android/hero-cassette-race-0410a.mp4),
[the test](docs/android-0410a-test.md#4-the-cassette-test-on-a-galaxy-tab)). The app also ran, as on
any Android device, on HP and Dell XPS Googlebooks.*

**This is SolidCraft for Android and Googlebook OS.** It is upstream
[tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft), kept up to date with every
upstream release (now **0.64.0**), as an app for Android phones, tablets and foldables, Samsung DeX,
and Googlebooks, Google's laptops whose Googlebook OS is Android-based. Current release:
**0.64.0a** ([APKs](https://github.com/deveshrai/Solidcraft-Android-Port/releases/latest): arm64 for
phones, tablets and Snapdragon Googlebooks; x86_64 for Intel Googlebooks).

| Added in this port | What it gives you | Guide |
|---|---|---|
| **Touch** | One finger orbits (in a sketch it draws the selection box), two pan, a pinch zooms, a **two-finger tap** right-clicks and a **three-finger tap** undoes, and a **crosshair** picks small edges and faces by finger; dialog arrows and long menus follow a finger; a pen hovers as a mouse does, and its barrel button right-clicks | [Using it](docs/android-touch.md) |
| **Desktop windows** | In Samsung DeX and on Googlebook OS the app runs in a window, with a mouse, trackpad and keyboard as on a computer | [Using it](docs/android-touch.md#mouse-and-keyboard) |
| **Files** | Open, save, import and export through Android's picker: device, SD card, Google Drive | [Files](docs/android-touch.md#files) |
| **MCP server on the network** | One switch in Settings: Claude Code in Termux on the device, or on a computer on the same Wi-Fi, models in the app while you watch | [MCP server](docs/android-mcp.md) |

Everything else is upstream's, unchanged: the sketcher and solver, every feature and workspace,
exact modelled threads, and since 0.41 **plugins**, the first of them
[SolidCraft Gears](https://github.com/bherbruck/solidcraft-gears), an involute gear generator.

**New in 0.77.0a:** upstream's 0.77.0: measure in a section, Rib and Web in a direction, Form Revolve, and many modelling fixes; and a pen's button can be learned. **Some saved sketches move when you open them, so keep a copy of a design first**, and see [what's new](docs/android-whats-new.md#0770a).

**New in 0.76.0a:** upstream's 0.76.0: large designs show at once, Thicken with a changing wall, a 3D printing allowance for Hole, and many modelling fixes. **Keep a copy of a design before you save it in this version**, and see [what's new](docs/android-whats-new.md#0760a).

**New in 0.75.0a:** upstream's 0.75.0: Press Pull moves a whole face, centre lines in drawings, packed STEP files, faster STEP import, and many modelling fixes. **Keep a copy of a design before you save it in this version**, and see [what's new](docs/android-whats-new.md#0750a).

**New in 0.74.0a:** upstream's 0.73.0 and 0.74.0: Inset Surface, Section Analysis that follows a face, many modelling fixes, and large designs open and save faster. **Keep a copy of a design before you save it in this version**, and see [what's new](docs/android-whats-new.md#0740a).

**New in 0.72.1a:** upstream's 0.72.0 and 0.72.1 (3D Blend Curve, tangent Draft, many modelling fixes); letting go of a dragged part no longer freezes the app while a big design computes ([#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26)). **Keep a copy of a design before you save it in this version**, and see [what's new](docs/android-whats-new.md#0721a).

**New in 0.71.0a:** upstream's 0.70.0 and 0.71.0: a new look for the 3D view (the old one is Classic, under Settings › Graphics), T-spline surfaces, Full Round fillets and more. **Keep a copy of a design before you save it in this version**, and see [what's new](docs/android-whats-new.md#0710a).

**New in 0.69.2b:** without Android's file picker, saving asks for a file name first ([#25](https://github.com/deveshrai/Solidcraft-Android-Port/issues/25)).

**New in 0.69.2a:** upstream's 0.69.2 (the 3D view opens faster); a quick finger drag takes the Move arrows, and the part stays where you left it ([#23](https://github.com/deveshrai/Solidcraft-Android-Port/issues/23)); saving works without Android's file picker ([#24](https://github.com/deveshrai/Solidcraft-Android-Port/issues/24)).

**New in 0.69.0a:** upstream's 0.69.0 (every weld type as a solid bead, Edit Face, faster threads); in a sketch tool a lens above your finger shows where a point lands ([#3](https://github.com/deveshrai/Solidcraft-Android-Port/issues/3)); a finger's long press can open Search Commands or the wheel ([#19](https://github.com/deveshrai/Solidcraft-Android-Port/issues/19)); a STEP file too big for the phone's memory is refused instead of closing the app ([#21](https://github.com/deveshrai/Solidcraft-Android-Port/issues/21)).

**New in 0.68.0b:** a quick finger tap on a ribbon group's name opens its list again ([#20](https://github.com/deveshrai/Solidcraft-Android-Port/issues/20)).

**New in 0.68.0a:** upstream's 0.68.0, with Forms (freeform modelling as its own mode), Parting
Draft, reference images moved and calibrated in the view, and many fillet and speed fixes; with a
finger, Enter on the number pad moves to the next empty value box ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)).

**New in 0.67.1c:** a finger can tap a sketch tool's value box (a rectangle's width), which brings
up the number pad ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)).

**New in 0.67.1b:** a two-finger tap no longer leaves a stray rectangle or corner in a tool when
the fingers land a moment apart ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)).

**New in 0.67.1a:** upstream's 0.65.0 to 0.67.1, with Living Hinge, section views in drawings,
kernel work on every core and Split Body keeping one piece; a two-finger tap opens the menu of
what is between the fingers (so a finger can delete) and ends a tool's chain, and a three-finger
tap undoes ([#13](https://github.com/deveshrai/Solidcraft-Android-Port/issues/13),
[#14](https://github.com/deveshrai/Solidcraft-Android-Port/issues/14),
[#18](https://github.com/deveshrai/Solidcraft-Android-Port/issues/18)); tested on a Galaxy Z Fold
with a virtual touchscreen, not yet with real fingers ([the test](docs/android-0671a-test.md)).
Agents' code mode (upstream 0.67) isn't on Android yet.
**In 0.64.0a:** upstream's 0.64.0, with center lines in drawings, welds over gaps and holes,
and Onshape assemblies placed from STEP; a pen above the screen highlights and shows tooltips, and
its button clicks there without touching, also for the OPPO pen, which sends its button as a key
([#12](https://github.com/deveshrai/Solidcraft-Android-Port/issues/12)); tested on a Galaxy Z Fold
([the test](docs/android-0640a-test.md)).
**In 0.63.0a:** upstream's 0.60.1 to 0.63.0, with parts lists in drawings, fast big
assemblies and fillets that keep the edge; a pen is a pen, and its barrel button opens the view's
menu or the pen wheel, so a pen alone can delete ([#12](https://github.com/deveshrai/Solidcraft-Android-Port/issues/12));
tested with a Galaxy Tab's S Pen and a virtual pen on a Pixel 9 ([the test](docs/android-0630a-test.md)).
**In 0.60.0a:** upstream's 0.60.0, with joints that capture a part's position, Assemble mode,
faster fillets and shells, and Extrude To Next; tested on the Android 16 emulator
([the test](docs/android-0600a-test.md)).
**In 0.59.0a:** upstream's 0.58.3 and 0.59.0, with a sketch line's, arc's or circle's size
typed after a tap, Break View in drawings and lofts to a point; Back works on Android 17 and closes
every window, one per press; tested on a Pixel 9 ([the test](docs/android-0590a-test.md)).
**In 0.58.2a:** upstream's 0.58.0 to 0.58.2, with annotations on the 3D model, and designs
saved by another version opening at once; the window no longer stays black at a cold start while the
3D view's shaders compile ([the test](docs/android-0582a-test.md)).
**In 0.57.0c:** swiping the app away or Android closing it is no longer reported as a crash,
a real crash says its cause, and Back works again before Android 16 ([#11](https://github.com/deveshrai/Solidcraft-Android-Port/issues/11),
[the test](docs/android-0570c-test.md)).
**In 0.57.0a:** upstream's 0.54.0 to 0.57.0, with part and assembly files and upstream's own pen and
touch input; touchscreen navigation is still on by default, now on the Pen & Touch page, and an agent works
on a design you opened again. Tested on a Galaxy Z Fold in DeX with a USB-C charger built over MCP
([the test](docs/android-0570a-test.md)).
**In 0.53.0a:** upstream's 0.51.1 to 0.53.0; a finger still scrolls a long drop-down, and a
crash report's **Save a copy** is inside the opened report ([the test](docs/android-0530a-test.md)).
**In 0.51.0a:** upstream's 0.49.0 to 0.51.0; in a sketch, one finger dragged from empty space
draws the selection box instead of turning the view, and two fingers still pan and zoom
([#8](https://github.com/deveshrai/Solidcraft-Android-Port/issues/8), [the test](docs/android-0510a-test.md)).
**In 0.48.1a:** upstream's 0.46.0 to 0.48.1, with a Privacy page in Settings; plugins
build a 650 mm linear stage over MCP ([below](#plugins-on-android)). **In 0.45.0b:** the app no longer closes on a chamfer preview, or after a while, on Adreno
phones such as the Galaxy Z Fold. **In 0.45.0a:** upstream's 0.43.0 to 0.45.0, with drawings; touch navigation is upstream's,
and a finger still drags sketch geometry and turns the view with a dialog open. **In 0.42.0a:** the on-screen
keyboard waits for a tap on a field instead of coming up whenever a window opens
([#6](https://github.com/deveshrai/Solidcraft-Android-Port/issues/6)). **In 0.41.0b:** plugins install and run on Android and Googlebook OS
([below](#plugins-on-android)). **In 0.41.0a:** upstream's 0.41.0 with plugins, a Constrain dialog for assemblies and sturdier
fillets and STEP imports; the new name and an x86_64 APK for Intel Googlebooks. The port's own gears
and helical threads are retired in favour of upstream's plugins and modelled threads: designs saved
by earlier port releases still open, their helical threads as upstream's modelled threads with the
old values kept in the design, and designs are now upstream's own format
([what changed](docs/android-whats-new.md#0410a)).

## Plugins on Android

Plugins work on Android and Googlebook OS since port 0.41.0b, as on the desktop: Install plugin… on
Preferences › Plugins takes the `.zip` through Android's file picker, and the plugin's entries run
from the Plugins menu. (0.41.0a can't install them: [known issues](docs/android-known-issues.md).)
Upstream's first plugin, [SolidCraft Gears](https://github.com/bherbruck/solidcraft-gears), made
every gear of this differential, built by an agent over MCP on a Galaxy Z Fold
([MP4](docs/screenshots/android/lsd-gears-plugin-fold-frame-0410b.mp4),
[the test](docs/android-0410a-test.md#5-plugins-on-a-galaxy-z-fold)):

![A limited-slip differential on a Galaxy Z Fold, its sun and planet gears made by the SolidCraft Gears plugin](docs/screenshots/android/lsd-gears-plugin-fold-frame-0410b.gif)

In 0.48.1a two plugins from the [plugin index](https://tharje.github.io/solidcraft-plugins/) made a
650 mm linear stage over MCP: [Extrusions](https://github.com/TechSquidTV/SolidCraft-Plugins) the
2060 T-slot profile, [Gears](https://github.com/bbonsen/solidcraftGearsPlugin) the rack and its
meshed pinion; an MGN12 rail, carriage and NEMA 17 motor were added around them, 60 calls in all,
no parts overlapping: 12.3 s on a Galaxy Z Fold. The recording is the emulator's slower run
([the test](docs/android-0481a-test.md)); 0.51.0a builds it too ([its test](docs/android-0510a-test.md#3-the-linear-stage-over-mcp)):

![A 650 mm linear stage built over MCP on the emulator from the Extrusions and Gears plugins](docs/screenshots/android/linear-stage-emu-0481a.gif)

[What's new](docs/android-whats-new.md) ·
[port vs upstream](docs/android-vs-upstream.md) ·
[known issues](docs/android-known-issues.md) ·
[building it](docs/android.md) ·
[following upstream](docs/android-sync.md)

---

> Everything below is upstream's README.

<p align="center">
  <img src="assets/icons/app/linux/exports/hicolor/256x256/apps/io.tangencylabs.solidcraft.png" width="96" height="96" alt="SolidCraft" />
</p>

<h1 align="center">SolidCraft</h1>

<p align="center">
  <strong>Open-source parametric 3D CAD for Windows, macOS, Linux and the web.</strong>
</p>

<p align="center">
  <a href="https://solidcraft.io">Website</a> ·
  <a href="https://solidcraft.io/download">Download</a> ·
  <a href="https://solidcraft.io/app">Try it in the browser</a> ·
  <a href="https://docs.solidcraft.io/">Documentation</a> ·
  <a href="https://discord.gg/FtU4NQNVDH">Discord</a>
</p>

<p align="center">
  <a href="https://github.com/tangency-labs/solidcraft/actions/workflows/ci.yml?query=branch%3Amain"><img src="https://github.com/tangency-labs/solidcraft/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI" /></a>
  <a href="https://solidcraft.io/download"><img src="https://img.shields.io/endpoint?url=https://solidcraft.io/badges/downloads.json" alt="Downloads" /></a>
  <a href="#licence"><img src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-67ac09" alt="Licence: MIT OR Apache-2.0" /></a>
  <a href="https://discord.gg/FtU4NQNVDH"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord" /></a>
</p>

![SolidCraft modelling a Raspberry Pi 4 case from an empty design, then one height change in Parameters that rebuilds everything](docs/screenshots/demo.gif)

## Download

- **Windows:** the [installer](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-windows-x64.msi).
- **macOS:** [Apple silicon](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-macos-aarch64.dmg) or [Intel](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-macos-x86_64.dmg).
- **Linux:** the [AppImage](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-x86_64.AppImage), or the [apt repository](https://docs.solidcraft.io/guide/getting-started.html#linux-apt-repository) on Debian and Ubuntu.
- **Web:** [try it in your browser](https://solidcraft.io/app), no install.

Every other package (ARM64, Snap, Flatpak, .deb, .rpm, portable) is on the [downloads page](docs/downloads.md).

## Features

- **Part modelling:** constrained sketches, extrude, revolve, sweep, loft, fillet, shell, holes, threads and patterns on an editable timeline, driven by parameters.
- **Surfaces:** lofts, boundaries, patches, blends, trim, stitch and thicken, plus freeform Forms.
- **Sheet metal:** flanges, hems, tabs, unfold and refold, flat patterns to DXF.
- **Plastic parts:** bosses, lips and snap fits.
- **Weldments:** frame members from a profile library, gussets, end caps, copes and welds.
- **Assemblies:** joints, gears and cams, motion studies, interference checks, exploded views and a bill of materials.
- **Drawings:** views, sections, dimensions, balloons and title blocks, out to PDF, SVG, PNG or DXF.
- **Files:** STEP, IGES, 3MF, STL, OBJ, SprutCAM OSD, glTF and OpenUSD in and out; FreeCAD and Rhino files in; URDF out for robotics.
- **3D printing:** Send to Slicer in one click.
- **Rendering:** product images with materials, studio lights and HDR environments.
- **AI agents:** a built-in MCP server and an Agent chat panel for the agent or model you choose.
- **Plugins:** add commands, importers and themes, sandboxed in WebAssembly.
- **Scripting:** every action is a command you can script from the CLI or Python.

## For developers

- **Build:** install Rust and run `cargo run --release -p solidcraft`. More in [docs/building.md](docs/building.md).
- **Docs:** the user and developer guide is at [docs.solidcraft.io](https://docs.solidcraft.io/); every command is listed in [docs/features.md](docs/features.md).
- **Agents and MCP:** [docs/mcp.md](docs/mcp.md). Plugins: [docs/plugin-runtime.md](docs/plugin-runtime.md).
- **Contributing:** see [CONTRIBUTING.md](CONTRIBUTING.md); open work is in [GitHub issues](https://github.com/tangency-labs/solidcraft/issues).

## Sponsors

[![CI powered by Blacksmith](docs/sponsors/blacksmith-ci-powered.png)](https://www.blacksmith.sh)

SolidCraft's CI runs on [Blacksmith](https://www.blacksmith.sh), which sponsors its CI minutes.

## Disclaimer

Provided as is, without warranty, liability or indemnity: read [DISCLAIMER.md](DISCLAIMER.md).

## Licence

MIT OR Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
The SolidCraft name, logo and icon artwork are licensed separately under [LICENSE-BRAND](LICENSE-BRAND);
[ATTRIBUTION.md](ATTRIBUTION.md) lists the licence of every asset file.

SolidCraft is independent and not affiliated with, sponsored by or endorsed by any other CAD vendor.
Other product names are trademarks of their respective owners, named only to describe compatibility
(see [NOTICE](NOTICE)).
