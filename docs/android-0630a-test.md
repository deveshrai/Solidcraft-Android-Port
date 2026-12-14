# Testing the Android port 0.63.0a

0.63.0a is upstream SolidCraft 0.63.0 (from 0.60.0, through 0.60.1, 0.60.2, 0.61.0 and 0.62.0) with
the port's changes, and a pen that is reported as a pen (#5, #12). It was tested on a Pixel 9
(Android 17, Mali-G715), with a pen made by Android's `uinput` tool, and on a Galaxy Tab (SM-X840,
Android 17) with its S Pen.

- [1. The merge](#1-the-merge)
- [2. A pen is a pen](#2-a-pen-is-a-pen)
- [3. The checks](#3-the-checks)
- [4. The pen on the Pixel 9](#4-the-pen-on-the-pixel-9)
- [4b. A real S Pen on a Galaxy Tab](#4b-a-real-s-pen-on-a-galaxy-tab)
- [5. The cassette and the linear stage over MCP](#5-the-cassette-and-the-linear-stage-over-mcp)
- [6. Threads one after another](#6-threads-one-after-another)
- [7. Not tested](#7-not-tested)

## 1. The merge

4017 upstream commits past 0.60.0's release branch (0.60.1 was merged for a 0.60.1a that was
never released; its Back fix for Select Other is in this release). Two files conflicted, both
where upstream rewrote code beside the port's crosshair; both keep both sides:

- `crates/ui-egui/src/navigation_bar_view.rs`: upstream's new way of showing the view bar and
  acting on it, with the port's crosshair button past the bar's end.
- `crates/ui-egui/src/viewport.rs`: upstream's record of the overlay's drawing, after the port's
  crosshair.

No port string collides with upstream's, and the agent instructions stay under their size limit.

## 2. A pen is a pen

winit 0.30, which eframe gets its input from, reports a stylus on Android as a finger: its barrel
button was dropped, so a pen alone had no way to the view's menu (Delete, #12) and upstream's pen
handling never saw a pen. Upstream keeps a raw pointer stream beside egui's events with each
pointer's source, and reads the pen there; the web app fills it from the browser. Now the Android
app fills it too ([android.md, "Pens"](android.md#pens-upstreams-input-stream)):

- the patched winit tells, for each touch, which tool it is (finger, stylus, eraser, mouse), the
  barrel buttons, the pressure and the tilt, and reports a pen that touches down with a barrel
  button held as that button's click (the first right, the second middle), as a browser does;
- `src/pointers.rs` makes upstream's pointer events from them, and names the pen's touches a
  pen's, so with a tool or a dialog open a pen draws and doesn't turn the view.

A pen still turns the view as a finger does with nothing open. Upstream's web input hook would
have made it box-select there instead (it takes the pen's touches out, since a browser also sends
the pen as a mouse), so the app uses the desktop's hook; Settings › Pen's button jobs, applied by
the web's hook, don't apply on Android.

## 3. The checks

`scripts/android-sync.sh --check-only` on the release's last commit: fmt, clippy for Android and
the desktop, the browser build, layers, assets, touchpoints, markers and every area's tests, and a
debug APK. The pen reader's own tests (`solidcraft-android --lib pointers::`) feed it a pen, its
barrel click, its eraser, a mouse, a finger and unusable values.

## 4. The pen on the Pixel 9

A Pixel 9 has no pen, but Android's `uinput` shell tool makes one: a virtual tablet pen on the
screen (tip, eraser, two barrel buttons, pressure, tilt), which Android lists as a touchscreen
stylus. Every step with the pen alone, unless it says a finger:

| Step | Result |
|---|---|
| Barrel button held, tap on the empty view | the pen wheel opens at the tip (Create Sketch, Pan, Zoom, Orbit, Fit, Home View, Extrude, More); upstream's "Using a pen?" offer of Pencil mode shows |
| Back | the wheel closes |
| Tap Create, then Box, then OK | the menu opens, the dialog opens, the box is made |
| Drag on the empty view | the view turns, as with a finger |
| Tap a face | it is selected |
| Barrel tap on it | the wheel with the face's actions |
| More, then Delete | the full menu, then Delete Face runs (upstream refuses this one: a box's face leaves a gap nothing closes) |
| Barrel tap on Body1 in the Browser, then Delete | the row's menu, then the body is deleted |
| A finger: Undo, a tap on a face, a drag | the body is back, the face is selected, the view turns |
| `input mouse tap` on Create | the button lights and shows its tooltip (the tool sends no button, so no click) |

After a cold start (the release build, after a force stop) the app draws a new design in seconds,
with no black window. Back closes the Create menu, the Box dialog and, with a finger held on the box,
Select Other's list; the app stays in front each time.

## 4b. A real S Pen on a Galaxy Tab

The release build on a Galaxy Tab (SM-X840, Android 17), landscape, with its S Pen in a person's
hand. The pen (`sec_e-pen`) reports the side button as `BTN_STYLUS`, as the virtual pen did, and
Samsung passed it to the app while the pen touched the screen (its recorded input showed the button
held through each tap):

| Step | Result |
|---|---|
| Side button held, tap on the box | the pen wheel opens at the tip; upstream's "Using a pen?" offer of Pencil mode shows |
| More | the full menu |
| Side button held, tap on Body1 in the Browser | the row's menu, with Delete |
| Delete | the body is deleted |
| Undo, then a pen drag on the empty view | the body is back; the view turns |
| Side button clicked with the pen hovering, not touching | nothing (Samsung's Air Command didn't open either) |

The button counts only while the pen touches, as on the Pixel: a click while hovering reaches
Android but isn't a right-click in the app.

![The pen wheel, opened by an S Pen's side button on the box](screenshots/android/spen-wheel-tab-0630a.jpg)

![Body1's menu in the Browser, opened by the side button, with Delete](screenshots/android/spen-browser-delete-tab-0630a.jpg)

![The wheel's More: the full menu](screenshots/android/spen-more-menu-tab-0630a.jpg)

## 5. The cassette and the linear stage over MCP

The release build, driven from the Mac through `adb forward` by
[`cassette.py`](../tools/mcp-cassette-test/cassette.py) and
[`stage.py`](../tools/mcp-cassette-test/stage.py); the stage's two plugins (bbonsen's Gears 0.10.0
and TechSquidTV's Extrusions 0.3.0) were copied to the agent folder for the run and removed after.

| | Pixel 9, 0.63.0a | 0.60.1a (not released), the same phone | 0.59.0a |
|---|---|---|---|
| Cassette housing | 121 calls, all succeeded, 163.4 s | 175.4 s | 107.6 s |
| Its volumes | side B 9563.73 mm³, side A 8729.41 mm³, each screw 26.17 mm³, all closed | the same | the same |
| The mesh fit, each screw in its thread | −0.0026 mm (the meshes' faceting) | the same | the same |
| Linear stage (two plugins) | 60 calls, all succeeded, 18.6 s; 7 bodies, all closed; no interference | 18.7 s | 18.9 s |

## 6. Threads one after another

Since upstream 0.60.1, each modelled thread in a part adds more time over the one before than it
did: the cassette's five tapped holes take 5.8, 10.6, 15.3, 19.6 and 23.3 s on the Pixel 9
(0.60.1a: 3.8, 8.3, 13.0, 17.4, 21.6 s; 0.59.0a: 4 to 4.8 s each).

Five modelled M2 threads in a plate, each in seconds, over MCP, once warm (the second and third of
three runs, each in a new design):

| Build | Threads 1–5 | All five |
|---|---|---|
| Port 0.58.2a, Galaxy Z Fold (Snapdragon) | 0.68, 1.00, 1.20, 1.40, 1.58 | 5.9 s |
| Port 0.59.0a, the same | 0.64, 0.91, 1.11, 1.36, 1.59 | 5.6 s |
| Port 0.60.0a, the same | 0.75, 1.02, 1.27, 1.47, 1.68 | 6.2 s |
| Port 0.63.0a, the same | 0.63, 1.28, 2.02, 2.92, 4.01 | 10.9 s |
| Upstream's Mac app 0.60.0 (downloaded, an M2) | 0.40, 0.55, 0.67, 0.79, 0.93 | 3.3 s |
| Upstream's Mac app 0.60.1 | 0.41, 0.80, 1.14, 1.49, 1.84 | 5.7 s |
| Upstream's Mac app 0.61.0, 0.62.0, 0.63.0, 0.64.0 | 0.41, 0.79, 1.12, 1.47, 1.80 | 5.6 s |

Upstream's own app has it from 0.60.1, by the same ratio as the phone, so it's upstream's, not the
port's. Upstream's command-line tool shows less of it (five threads: 0.60.0 6.7 s, 0.60.1 8.2 s,
0.63.0 6.9 s). Among 0.60.1's changes is
[#29739](https://github.com/tangency-labs/solidcraft/pull/29739) ("shell and offset edge mates
intersect their surfaces on the kept workers"), and the cassette's profile has most of its time in
solidcore's face offsetting (`smlib_offset_faces`). Upstream tracks modelled threads that slow
each other in [#27064](https://github.com/tangency-labs/solidcraft/issues/27064). In
[known issues](android-known-issues.md).

## 7. Not tested

- A pen with two buttons other than the virtual one, a Bluetooth pen, an eraser end, and other
  makers' pens (OPPO's, #12).
- A real mouse's click (adb's mouse sends no button), DeX, and an Adreno GPU.
- Two-finger pan and pinch: adb sends one finger.
- Back through every window: only a menu, a dialog and Select Other's list were tried.
