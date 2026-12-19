# SolidCraft on Android and Googlebook OS

SolidCraft for Android and Googlebook OS: the same application as the desktop and browser builds
(`SolveApp` in `crates/ui-egui`), on Android phones, tablets and foldables, in Samsung DeX, and on
Googlebooks (Google's laptops, whose Googlebook OS is Android-based), with mouse and keyboard,
touch, and opening, saving, importing and exporting through Android's document pickers. Two APKs:
arm64 (phones, tablets, Snapdragon Googlebooks) and x86_64 (Intel Googlebooks).

**Using the app** (touch, mouse and keyboard, files, foldables): [android-touch.md](android-touch.md).

**Claude Code and other AI agents** (Settings › MCP server, from Termux or a computer):
[android-mcp.md](android-mcp.md), and a live test on a Galaxy Z Fold: [android-mcp-live-test.md](android-mcp-live-test.md).

**What's new in each release:** [android-whats-new.md](android-whats-new.md).

This port lives in [deveshrai/Solidcraft-Android-Port](https://github.com/deveshrai/Solidcraft-Android-Port)
and follows upstream [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft);
[android-sync.md](android-sync.md) is how it is kept up to date.

- [Status](#status)
- [Building and installing](#building-and-installing)
- [How it works](#how-it-works)
- [Changes to upstream code](#changes-to-upstream-code)
- [Testing](#testing)
- [Not there yet](#not-there-yet)

## Status

How the port differs from upstream, feature by feature: [android-vs-upstream.md](android-vs-upstream.md).
What is wrong or missing, with work-arounds and what the next release fixes: [android-known-issues.md](android-known-issues.md).

Tested on an Android 16 tablet emulator (Pixel Tablet, arm64, Vulkan through MoltenVK):

| Area | What works |
|------|------------|
| Rendering | The full UI and the viewport on Vulkan (GLES 3 where a device has no Vulkan), fullscreen; the scene draws offscreen with 4x MSAA (1x on GLES) and the UI pass at 1x, as on the desktop |
| Modelling | The kernel runs on the device: sketches, features, the timeline, every workspace |
| Mouse | Hover highlighting, click to select, the navigation preset's buttons (default Fusion: middle drag pans, Shift+middle and right drag orbit), the wheel zooms to the cursor, the right-click menu |
| Keyboard | Shortcuts with and without modifiers (tested: Ctrl+Z, Ctrl+S, Ctrl+O, E, Esc, S to search), typing into fields |
| Touch | One finger orbits, a tap selects, two fingers pan, a pinch zooms about the fingers; a finger drags a dialog's arrows (Extrude distance, Fillet radius…) |
| Rendering (0.22) | The Render workspace's live preview and CPU render work on the Fold (the GPU path tracer finds the Adreno 840) |
| Back | Closes the open dialog, menu, tool, sketch or keyboard, as Escape; with nothing open, the app goes to the background as Home does, designs kept |
| Tested devices | Pixel Tablet emulator (Android 16); Galaxy Z Fold (SM-F971B, Android 17, Adreno 840): inner screen, landscape and portrait; 0.23.0b gears, helical threads, STEP and STL; 0.24.0a the MCP server over Wi-Fi ([a cassette housing built through it](android-mcp-live-test.md)); Galaxy Tab (SM-X840, Android 17, Mali-G1-Ultra): gears; 0.24.0b a worm gearbox built over MCP ([android-speed.md](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-speed.md)); Pixel 9 (Android 17, portrait): 0.23.0a gears, helical threads, Save As and Open; 0.41.0a the cassette test over MCP on the Galaxy Tab, the Fold and the Pixel 9 ([android-0410a-test.md](android-0410a-test.md#4-the-cassette-test-on-a-galaxy-tab)); HP and Dell XPS Googlebooks, 0.41.0a |
| AI agents | Port-only: Settings › MCP server lets Claude Code in Termux on the device, or on a computer on the same Wi-Fi, drive the app through upstream's MCP tools ([android-mcp.md](android-mcp.md)); tested on the emulator with Claude Code from a Mac (0.24.0a) |
| Files | Open, Open Recent, Save, Save As, Insert STEP/Mesh/Design, Save as mesh (STL, 3MF…), Export STEP/OBJ/DXF/URDF/JSON, from and to any documents provider (device, SD card, Drive…) |

## Building and installing

### Requirements

- Rust (stable) with the Android targets, and cargo-ndk:

  ```sh
  rustup target add aarch64-linux-android x86_64-linux-android
  cargo install cargo-ndk
  ```

- The Android SDK with platform 36 and an NDK (Android Studio's SDK manager, or
  `sdkmanager "platforms;android-36" "ndk;29.0.14206865" "platform-tools"`).
- A JDK 17 or newer for Gradle; Android Studio's bundled JDK works
  (`export JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home"` on macOS).
- `ANDROID_HOME` pointing at the SDK (or `sdk.dir` in `apps/solidcraft-android/android/local.properties`)
  and `ANDROID_NDK_HOME` at the NDK.

### Build

```sh
cd apps/solidcraft-android/android
./gradlew assembleDebug                                   # arm64-v8a and x86_64
./gradlew assembleDebug -Psolidcraft.abis=arm64-v8a       # phones and tablets only (smaller, faster)
```

Gradle's `preBuild` runs `cargo ndk` (task `cargoNdk`), which builds `libsolidcraft_android.so`
into `app/src/main/jniLibs`; the APK is `app/build/outputs/apk/debug/SolidCraft-<version>-debug.apk`. The Rust
library is always an optimised build (the kernel is far too slow without);
`-Psolidcraft.cargoProfile=<profile>` picks another Cargo profile. The first build compiles the
whole CAD stack and takes 15–25 minutes; later builds only what changed.

Its version is SolidCraft's (from `Cargo.toml`): `SolidCraft-<version>-debug.apk` /
`-release.apk`, `versionName` the same, `versionCode` derived from it
([android-sync.md, "Releasing"](android-sync.md#releasing)). Published APKs are on the
[releases page](https://github.com/deveshrai/Solidcraft-Android-Port/releases);
`scripts/android-release.sh` makes them.

An APK with both ABIs is about 170 MB, with arm64 alone about 80 MB: Gradle strips the
library's debug information (the release profile keeps line tables for desktop crash reports).
If an incremental build reports a much larger APK, `./gradlew clean assembleDebug` (Gradle's
incremental packager reuses the old file and leaves its space unclaimed).

### Install and run

```sh
adb install -r app/build/outputs/apk/debug/SolidCraft-*-debug.apk
adb shell am start -n io.solidcraft.android/.SolidCraftActivity
adb logcat -s SolidCraft               # the app's log
```

Or copy the APK to the device and open it (allow installs from that source). The debug build is
signed with the debug key, which sideloading accepts and app stores don't.

## How it works

```text
┌──────────────────────────── io.solidcraft.android ────────────────────────────┐
│ SolidCraftActivity (Java)            extends android.app.NativeActivity       │
│   document pickers, copies between content:// documents and local files      │
│        ▲ JNI (pickOpen, pickSave, copy, takeResult)                            │
│ libsolidcraft_android.so (Rust, apps/solidcraft-android)                      │
│   android_main → eframe (winit + wgpu)  →  SolveApp  (crates/ui-egui)          │
│   documents.rs: local copies of documents, mirrored back after each write     │
│   vendor/winit: Android input as mouse, keyboard and touch                    │
└───────────────────────────────────────────────────────────────────────────────┘
```

### The host crate: `apps/solidcraft-android`

A `cdylib` the activity loads as `libsolidcraft_android.so`. All of its code is
`cfg(target_os = "android")`, so it compiles (to nothing) on the desktop and doesn't disturb the
workspace's other builds. It does what `apps/solidcraft` does for the desktop, without the
desktop-only parts (updates, the agent chat's local servers, the space mouse, the custom title
bar):

- `android_main`, the entry point the activity glue calls by name, sets up logging to logcat,
  the crash journal in the app's private folder, and starts eframe with the `AndroidApp`.
- The `Shell` (`eframe::App`) runs `SolveApp` the way the desktop app does: logic, raw input,
  preferences saved through eframe's storage (`app.ron` in the private folder), a clean exit.
- `Services` gives the app the document pickers (`documents.rs`) for open, save and attach.

Its `unsafe_code` lint is `deny` rather than the workspace's `forbid`, like the desktop app's,
for the two places with no safe API (listed in AGENTS.md): `android_main`'s `no_mangle` and
the raw JNI reference to the activity in `documents::activity`.

### The activity: `SolidCraftActivity.java`

The one Java class. It extends `NativeActivity` (which loads the library and runs it on its own
thread) only to use what needs Java:

- `pickOpen()` / `pickSave(name, mime)` start `ACTION_OPEN_DOCUMENT` / `ACTION_CREATE_DOCUMENT`;
  `onActivityResult` takes a persistable permission for the document, so it can be read and
  written after a restart.
- `copy(uri, path, toDocument)` copies a document into a local file or a local file out to a
  document, on a single background thread (in order, off the UI thread).
- `takeResult()` hands Rust the next result (`picked`, `cancelled`, `opened`, `copied`, `error`):
  Rust polls it each frame, so there are no native callbacks to register.
- When a provider resolves a name clash by numbering after the extension (`part.step (1)`, which
  no other app would know as STEP), the new document is renamed `part (1).step` where the
  provider supports renaming.
- Before the library loads, `onCreate` sets `TMPDIR` (the app's cache) and
  `SOLIDCRAFT_CONTROL_DIR` (a private `files/control` folder), which Android doesn't provide, for
  the MCP server's screenshots and the control channel's token file.
- `isOnScreen()` (started, which includes split screen and pop-up windows), so the MCP server can
  tell a client the app is paused in the background instead of letting the call hang.
- `copyText(text)` puts egui's Copy on the system clipboard (egui has no Android clipboard).

The manifest names this activity, keeps `android.app.lib_name = solidcraft_android`, uses a
fullscreen theme (Android 15+ lays apps out edge to edge, and the status bar covered the title
bar), and handles configuration changes itself, so rotating the device or attaching a keyboard
resizes the app instead of restarting it.

### Files: `documents.rs`

The engine reads and writes paths; Android hands out `content://` documents. Each document the
app opens or saves has a **local copy** in the app's private `files/documents` folder, linked to
its document:

1. **Open**: the picker returns a document; it is copied in (`copy`, to the local file) and the
   app opens the local path.
2. **Save, Save As, export**: the picker names the document; the app writes the local path,
   named as typed in the picker with the extension the app asked for (the engine knows formats
   by extension; `names::save_name`), so the tab shows that name. A name another document's copy
   already has goes in a numbered folder (`files/documents/2/…`) rather than being renamed.
3. **After every write**: each frame (every 250 ms while there was input or file activity in
   the last five seconds) the local copies are checked; a copy whose modified time and length
   changed, and held still for one more check (the write is done), is copied out to its
   document. So Ctrl+S on a design opened from Drive saves to Drive.

The links (local path, document URI, the state last copied) are kept in
`files/documents/documents.json`. A design reopened from the recent list still saves to where
it came from, and a write the app had no time to copy out (it was stopped) is copied out at the
next start. Only files inside the folder are ever linked; names from providers are cleaned
(`names.rs`) so they can't leave it.

### Input: the vendored winit

eframe gets its window and input from winit. winit 0.30's Android backend reported every motion
event as a touch and never reported modifier keys, so a mouse acted as a finger (no hover, no
right or middle button, no wheel) and Ctrl/Shift/Alt shortcuts never matched.
`vendor/winit` is winit 0.30.13 with a patch to its Android files only,
`src/platform_impl/android/mod.rs` and `src/platform/android.rs` (the other platforms are
untouched); the same patch is kept on its own in
`apps/solidcraft-android/patches/winit-android-input.patch` to re-apply to a newer winit:

- A motion event whose pointer is a mouse (tool type mouse, which includes a touchpad driving
  the pointer) becomes `CursorEntered`/`CursorMoved`/`CursorLeft`, `MouseInput` for each button
  whose state changed (left, right, middle, back, forward, from the event's button state) and
  `MouseWheel` for the scroll axes. The mouse events are marked handled, so Android doesn't turn
  the right button into Back.
- Key and motion events report `ModifiersChanged` from their meta state when Shift, Ctrl, Alt
  or Meta changed, before the event they modify.

- While it delivers a motion event's window events, winit tells which pointer is behind them
  (`winit::platform::android::pointer_details`): the tool (finger, stylus, eraser, mouse), the
  pointer's id, the stylus's barrel buttons, whether it touches, its pressure and its tilt. winit's
  own `Touch` has none of that.
- A lone stylus that touches down with a barrel button held is reported until it lifts as that
  button's click where the pen is (the first button the right one, the second the middle one),
  then `CursorLeft`, as a browser reports one, not as a touch.
- A lone stylus hovering is the cursor (`CursorEntered`, `CursorMoved`, `CursorLeft` when it goes
  out of range), and a barrel button pressed while it hovers is that button's click there.
- A pen button that comes as a key (`KEYCODE_F21` from the OPPO AI Pen's Bluetooth device, and
  Android's `STYLUS_BUTTON_*` keys) is the first or second barrel button at the pen's last place,
  while the key is held, if the pen was seen in the last 5 s and isn't touching; otherwise it
  stays a key.

With that, a mouse and keyboard reach egui exactly as on the desktop, and everything else (the
navigation presets, selection, menus, shortcuts) is the shared code, unchanged.

### Pens: upstream's input stream

Upstream keeps a raw pointer stream beside egui's events, with each pointer's source (mouse, pen,
eraser, touch; `docs/input-sources.md`), and its pen handling reads it: the pen wheel a pen's
right-click opens, and a pen's taps and strokes. The web app fills it from the browser's pointer
events. The Android app fills it in `src/pointers.rs` from every window event
(`App::repaint_on_window_event`) and winit's `pointer_details`, as the desktop's
`winit_pointers.rs` does, and hands it over before each frame with the desktop's hook
(`raw_input_hook_with_pointers`):

- a stylus is a pen, its eraser end the eraser, with the tip's contact, the barrel buttons (the
  web's right and middle bits), the pressure while it touches, and its angle where the pen
  reports one (altitude from Android's tilt, azimuth from its orientation);
- the pen's touches are named a pen's, so with a tool or a dialog open the pen draws and picks
  and doesn't turn the view; with nothing open it still orbits as a finger does;
- fingers and the mouse are what they were.

Not the web's hook (`raw_input_hook_with_input`, the desktop app's too since upstream 0.68, which
dropped the one Android uses; the port keeps that one): it takes a pen's touches out of egui's input,
since a browser sends the pen as a mouse too, and on Android those touches are all egui has of
the pen, so a pen would box-select where it turns the view now. The web's hook is also where
Settings › Pen's button jobs apply, so on Android a pen's buttons do what winit makes of them:
the first barrel button right-clicks, the second middle-clicks.

The app takes two of the web hook's pen steps itself:

- **A pen tap's room.** A bare tip's press gets 12 points to slide and still click
  (`SolveApp::pen_tap_room`, which both hooks call), as on the web. A real pen's tap slides a few
  points (an S Pen's up to 27 px on a Galaxy Tab); with egui's 6 most taps in the Line tool were drags.
- **A steady hover.** While a pen is above the screen, its button held or not, egui's pointer
  follows it only once it has gone 4 points (`AndroidPointers::steady_hover`): a hand's tremble
  would keep egui's tooltips from opening and turn a barrel click into a short right-drag. The raw
  stream keeps every move.

### Touch: `navigation::handle`

Every page with a camera goes through `crates/ui-egui/src/navigation.rs`, so touch is handled
there, for every workspace:

- **One finger** dragged on the model orbits (over bodies too), in place of the box selection a
  mouse drag makes. It defers to what a finger must be able to drag as a mouse does: while a
  sketch is edited or a tool is on, over a dialog's manipulator, a dimension or a constraint
  glyph.
- **A tap** selects. egui-winit ends a touch with `PointerGone` in the frame of the release, so
  the click had no hover position and picked nothing; the click now uses where the finger was
  (`interact_pos`), and the view counts as under it when it took the click.
- **Two fingers** pan with the fingers and **a pinch** zooms about the point between them (to
  the model under it, with Zoom to the cursor on). From the second finger on, the touch is that
  gesture until every finger lifts, so the finger left behind neither orbits nor selects.

A mouse is never a touch (egui counts touches from touch events only), so desktop mouse
behaviour is unchanged. On a desktop touch screen the same touch gestures apply.

## Changes to upstream code

Everything Android-only is new (`apps/solidcraft-android`, `vendor/winit`, `scripts/android-sync.sh`,
`scripts/android-port.py`, these docs). Upstream files changed, and why. The machine-checked list,
with the tests that prove each, is [`scripts/android-port-areas.json`](../scripts/android-port-areas.json)
([how it is used](android-sync.md#how-the-port-stays-mergeable)):

| File | Change |
|------|--------|
| `Cargo.toml` | `[patch.crates-io] winit = { path = "vendor/winit" }` |
| `Cargo.lock` | The Android crate's dependencies (`jni`, `android_logger`) and the patched winit |
| `crates/ui-egui/Cargo.toml` | `arboard` (clipboard pictures and file lists) only off Android: it has no Android backend |
| `crates/ui-egui/src/agent_chat/paste.rs`, `mod.rs` | On Android a paste in the agent chat is text only (no picture or file list) |
| `crates/ui-egui/src/fonts.rs` | Android's system fonts as fallbacks: the CJK search also looks in `/system/fonts`, and Noto Sans CJK and Noto Sans Thai are candidates for the Chinese, Hangul and Thai fallbacks |
| `crates/ui-egui/src/navigation.rs` | Touch: one finger orbits, two pan, pinch zooms; a lifted finger's click picks where it was |
| `crates/ui-egui/src/viewport.rs` | `touch_gesture` state; tests for the touch gestures and the tap |
| `crates/ui-egui/src/control_job.rs`, `control.rs`, `lib.rs` | A timed agent batch (`"timings": true`) computes off the window thread and times each step there |
| `apps/solidcraft-android/src/lib.rs` (0.24.0b) | Agents' commands compute off the window thread (`agent_off_thread`), so a long one never trips Android's not-responding dialog |
| `apps/solidcraft-android/android/app/src/main/java/io/solidcraft/android/SolidCraftActivity.java` | `hideSystemBars`: the navigation bar and a tablet's taskbar hidden immersively (a swipe shows them), so they don't cover the History bar or a tall dialog's OK |
| `apps/solidcraft-android/src/lib.rs` | OK evaluates off the window thread (`apply_off_thread`, as the desktop app does), so a long feature doesn't trip Android's not-responding dialog |
| `assets/locales/pending/android-port.json` (new) | The port's labels (the MCP server page, crash reports) in upstream's folder for unfolded strings |
| `crates/doc/src/format.rs`, `port_retired.rs` (new) | Designs saved by port releases up to 0.40.0-rc.3b open: their retired helical-thread changes are known, and the threads become upstream's modelled threads, their values kept in the design's metadata |
| `crates/ui-kit/src/menu_popup.rs` | A finger's drag scrolls a tall drop-down instead of picking a row up to pin |
| `crates/ui-egui/src/navigation_bar_view.rs`, `touch_pick.rs` (new) | The view bar's crosshair button: a finger picks small edges and faces |
| `crates/ui-egui/src/toolbar.rs` | The title bar shows the port's version with its letter |
| `crates/viewport-gpu/src/view.rs`, `Cargo.toml`, `lib.rs`, `tess_guard.rs` (new) | The viewport shader without `@invariant` on OpenGL ES; bodies built on the CPU where the driver dies compiling the evaluation shader (Adreno) |
| `attribution/pending/android-port.md` (new) | Attribution rows for the port's screenshots and icon, kept out of `ATTRIBUTION.md`'s table so it merges cleanly |
| `xtask/src/layers.rs` | `solidcraft-android` registered as an app (exempt from layering, like the web app) |
| `xtask/src/assets.rs` | The asset check skips Gradle's `build/` output |
| `apps/solidcraft-android/src/mcp_http.rs`, `mcp_host.rs` (new) | Port-only feature: the MCP server on the network and the host that runs it ([android-mcp.md](android-mcp.md)) |
| `crates/ui-egui/src/prefs/mcp_server.rs` (new), `prefs.rs`, `lib.rs` | Settings › MCP server, shown only where the host sets `SolveApp::mcp_server` |
| `apps/solidcraft-android/android/app/src/main/AndroidManifest.xml` | `INTERNET`, for the MCP server |
| `skills/solidcraft-crash-safety/SKILL.md` | The Android crate's two `unsafe` exceptions added to the list (upstream moved it there from `AGENTS.md` in 0.24.0) |
| `ATTRIBUTION.md`, `vendor/README.md` | The vendored winit and its patch |
| `docs/building.md` | How to build the APK |
| `.gitignore` | Local `continue-*.sh` session scripts |
| `.agents/skills/solidcraft-android-port/SKILL.md` (new), `.agents/skills/README.md` | A skill and its row: the port's rules and merge routine for agents |
| `apps/solidcraft-cli/tests/corpus/port-*.solidcraft` (new), `corpus/README.md` | Designs saved by port releases, so every merge proves they still open (0.24.0b: a gear and a helical thread) |
| `apps/solidcraft-android/Cargo.toml` | `serde`, for the desktop app's control server it builds from (0.25.1) |

The Android changes keep the desktop and browser builds as they were: the Android code paths are
behind `cfg(target_os = "android")`, and the touch changes act only on touch input.
Everything else in the shared crates is upstream's, command for command, and so are threads
(exact modelled threads) and gears (upstream's plugins, such as SolidCraft Gears).

**Design files.** Since 0.41.0a the port writes upstream's own design format, with no pending
changes of its own: a design saved on Android opens in upstream SolidCraft of the same version,
and the reverse. Port releases up to 0.40.0-rc.3b saved their helical B-rep threads as pending
format changes (`helical-thread-handedness`, `helical-thread-start-angle`, `helical-threads`);
those names are known to `crates/doc/src/port_retired.rs`, so such designs still open, each
helical thread becoming upstream's modelled thread on the same face (an ISO designation keeps its
size and pitch; a custom pitch gives way to the size the face takes) and its own values (pitch,
clearance, offsets, start angle) kept in the design's metadata under
`io.github.deveshrai.solidcraft-android`. Upstream's own releases still read those older port
designs as a newer build's and ask to be updated: open them in the port and save again.

## Testing

Automated (all run by `scripts/android-sync.sh`):

- `cargo test -p solidcraft-ui-egui --lib -- one_finger_drag_orbits two_fingers_pan_and_pinch a_tap_selects`:
  a finger's drag orbits and a mouse drag still box-selects; two fingers pan and zoom without
  orbiting or selecting, also after one lifts; a tap selects the face under it, with the events
  in the frames egui-winit sends them in.
- `cargo test -p solidcraft-android`: names for local copies and MIME types of saved documents.
- `cargo ndk -t arm64-v8a clippy -p solidcraft-android -- -D warnings`, desktop clippy of the
  changed crates, the wasm build of the UI crate, `cargo xtask layers` and `cargo xtask assets`.

On a device or emulator: create an AVD (`avdmanager create avd -n solidcraft -k
"system-images;android-36;google_apis;arm64-v8a" -d pixel_tablet`), start it with
`emulator -avd solidcraft -gpu host`, install, and drive it. The emulator's window only sends
touches and `adb shell input` has no right or middle button, wheel or second finger;
`apps/solidcraft-android/tools/virtual-input.py` creates a real virtual USB mouse, keyboard and
multi-touch screen through Android's `uinput` tool (usage in the file). `adb exec-out screencap -p
> shot.png` takes a screenshot (the mouse pointer included).

## Not there yet

- **On-screen keyboard**: it shows when a text field takes focus and typing works, but it covers
  the lower half of the screen instead of the app moving above it.
- **Phone layout**: the layout is the desktop one; it fits a tablet, a phone is cramped.
- **Recovery autosaves** and other per-user folders are found from `HOME`/`XDG_*`, which Android
  doesn't set; crash reports and settings are kept (in the app's folder), autosaves are not.
- **Opening from other apps** ("Open with" in a file manager): no file types are registered yet.
- **glTF with separate buffers**: only the picked `.gltf` is copied in, not its `.bin` (GLB works).
- **Accessibility**: accesskit needs GameActivity.
- **Release signing**: builds use the debug key.
