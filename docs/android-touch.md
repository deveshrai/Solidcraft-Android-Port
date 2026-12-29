# Using SolidCraft on Android and Googlebook OS

A guide to the Android app with touch, a mouse and keyboard, and files. The app is the full
desktop SolidCraft; this covers what is different on a phone or tablet. Building and how the port
works: [android.md](android.md).

Screenshots are from a Galaxy Z Fold (inner screen, landscape, unless noted) running
SolidCraft 0.21.0a; the Render screenshots are from 0.22.0a. Everything here applies to a
Googlebook too (Googlebook OS is Android-based): there the app runs in a desktop window, with a
trackpad, mouse and keyboard as on a computer.

- [Touch](#touch)
- [Modelling by touch](#modelling-by-touch)
- [Threads](#threads)
- [Plugins (gears)](#plugins-gears)
- [Rendering](#rendering)
- [Claude Code (MCP server)](#claude-code-mcp-server)
- [Mouse and keyboard](#mouse-and-keyboard)
- [Typing values](#typing-values)
- [Files](#files)
- [Back, Home and rotation](#back-home-and-rotation)
- [Phones and foldables](#phones-and-foldables)
- [Limits](#limits)

## Touch

| Gesture | Does |
|---------|------|
| Tap | Select what is under the finger (a face, an edge, a body, a profile); press any button or menu |
| One-finger drag on the model | Orbit the view (over bodies too; a tap still selects) |
| Crosshair button (end of the view bar) | Turns crosshair picking on: one finger on the model then aims a crosshair above it, and lifting selects what it is on ([below](#picking-with-a-crosshair)) |
| One finger in a sketch tool | A lens above the finger shows the spot under it magnified; slide to aim and lift to place the point there ([below](#placing-points-with-the-lens)) |
| Long press on the model (no tool running) | Select Other, the list of everything under the finger; Preferences › Pen & Touch › A finger's long press can make it Search Commands or the wheel |
| Two-finger drag | Pan the view with the fingers |
| Pinch | Zoom about the point between the fingers |
| Two-finger tap | The right-click, between the fingers: the menu of what is there (a face, an edge, a sketch line, a dimension, with Delete), or empty space's menu; in a tool, its right-click (the Line tool ends the chain, then the tool) |
| Three-finger tap | Undo (as Ctrl+Z); in a text field, the field's own undo |
| Drag a dialog's arrow | Change its value (Extrude distance, Fillet radius…) |
| Drag a menu or dialog up or down | Scroll it: a ribbon menu taller than the screen (Model › Create runs past the bottom on a foldable) or a tall dialog. A mouse drags a menu row onto the ribbon to pin it instead |
| Home button by the axis triad | Return to the home view |

Orbit, pan and pinch are upstream's touchscreen navigation (Preferences › Navigation), on by
default on Android since 0.45.0a; turned off, a one-finger drag box-selects as a mouse does. Once
two fingers are down the touch stays a pan or pinch until every finger lifts, so lifting one
finger first does not start an orbit. A finger that lands on a point, curve or dimension of the
sketch being edited, or on a dialog's arrow, drags it as the mouse does instead of orbiting, and
with a dialog open a finger on empty space still turns the view. While a sketch is edited (since
0.51.0a, [#8](https://github.com/deveshrai/Solidcraft-Android-Port/issues/8)), one finger dragged
from empty space draws the selection box instead of turning the view, and lifting it selects what
the box spans; two fingers still pan and pinch, and with the view bar's orbit button on, one
finger turns the view again. While a sketch tool is on, a one-finger drag draws; the view bar at the bottom
(orbit, pan, zoom buttons) still moves the view then.

| One finger: orbit | Pinch: zoom | Two fingers: pan |
|---|---|---|
| ![One finger orbiting the view](screenshots/android/05-touch-orbit.jpg) | ![A pinch zooming in](screenshots/android/06-touch-pinch.jpg) | ![Two fingers panning](screenshots/android/07-touch-pan.jpg) |

### Tapping with two or three fingers

A finger has no right button, and holding it still is Select Other's (the list of what lies under
it). So two gestures stand in for the mouse:

- **Tap two fingers together** for the right-click, between the fingers. On a face, an edge or a
  sketch line it opens that item's menu, selecting it first as a right-click does; on empty space,
  the view's menu. In a tool it is the tool's right-click: in the Line tool the first two-finger
  tap ends the open chain and the second ends the tool.
- **Tap three fingers together** to undo, as Ctrl+Z does: a step of the design, or in a tool or a
  text field that tool's or field's own step.

A tap counts when every finger lifts within 0.4 s of the first landing and none slides more than
16 points; a slide is a pan or a pinch, as before. Fingers land a moment apart, so a lone finger's
press waits 0.1 s for a second one: the first finger of a two-finger tap never reaches a tool,
which gets no stray point or shape. A one-finger tap is as quick as before.

| Two fingers on a face: its menu | In the Line tool: the chain ends |
|---|---|
| ![A two-finger tap on a box's top face, its menu open](screenshots/android/two-finger-menu-fold-0671a.jpg) | ![The Line tool after a two-finger tap: one line, the chain ended](screenshots/android/two-finger-line-fold-0671a.jpg) |

Asked for in [port issues #13 and #14](https://github.com/deveshrai/Solidcraft-Android-Port/issues/13)
by [OrangeP1rate](https://github.com/OrangeP1rate), and in
[#18](https://github.com/deveshrai/Solidcraft-Android-Port/issues/18). Added in port 0.67.1a.

### Placing points with the lens

In a sketch tool (Line, Rectangle, Circle, Arc, Point…), a fingertip covers the point it places.
While one finger is down on the view, a **lens** above it shows the spot under the fingertip 2.5
times larger: the sketch, the model, the snap marker (a point, an end, the grid), and a cross
where the finger is.

1. **Put a finger down** near where the point goes. The lens appears above it (beside it near the
   top of the view).
2. **Slide** until the lens shows the point where you want it, snapped as you like.
3. **Lift.** The point goes where the lens showed. A quick tap still places a point at once.

![The lens above a finger drawing a line](screenshots/android/finger-lens-line-0690a.jpg)

The lens only shows: snapping, typed values and the number pad work as before. A mouse and a pen
don't get it. Preferences › Pen & Touch › Magnifier under a finger turns it off. Asked for in
[#3](https://github.com/deveshrai/Solidcraft-Android-Port/issues/3) by a2nr. Added in port 0.69.0a.

### Picking with a crosshair

A fingertip covers whatever it is on, so a small edge, a vertex or a thin face is hard to tap.
The **crosshair button**, at the right-hand end of the view bar (or the left-hand end when the
bar has no room on its right), turns on picking with a crosshair:

1. **Tap the button.** It lights up.
2. **Put a finger on the model.** A crosshair appears 60 points above it at once, with a faint
   line down to the finger. The view doesn't orbit.
3. **Move the finger.** The crosshair follows, and whatever is under it lights up, as under a
   mouse pointer.
4. **Lift the finger.** What the crosshair is on is selected, or picked into the open dialog
   (Fillet's edges, Extrude's profile). Over nothing, it clears the selection.

Tap the button again to turn it off; one finger orbits again. Two fingers pan and pinch either
way. The button answers only a finger, and only a finger brings up the crosshair: a mouse
clicks, drags and box-selects as it always does, with the button on or off. While a sketch is
being edited or a sketch tool is on, a finger draws and drags as before.

| Aiming | Lifted: the face is selected |
|---|---|
| ![The crosshair above a finger, its face lit](screenshots/android/crosshair-aim-tab-0280a.jpg) | ![The face the crosshair was on, selected](screenshots/android/crosshair-picked-tab-0280a.jpg) |

![Turning the crosshair on and picking a face, on a Galaxy Tab](screenshots/android/crosshair-tab-0280a.gif)

Asked for by [a2nr](https://github.com/a2nr) in
[port issue #2](https://github.com/deveshrai/Solidcraft-Android-Port/issues/2). Added in port 0.28.0a.

### A pen

A pen draws, taps and turns the view as a finger does, and its button opens menus:

- **Hold the pen just above the screen** and it is the pointer, as a mouse is: rows light up
  and tooltips show.
- **Click the barrel button** (the button on the pen's side) with the pen above the screen, or
  tap with it held: it is the right-click. With nothing open, on the model the **pen wheel**
  opens there, with what fits what is selected; **More** has the whole menu, Delete among it. On
  a Browser row, or anywhere else, that row's menu opens. With a tool open it is the tool's
  right-click, as with a mouse: in the Line tool the first click ends the open chain, the next
  ends the tool. Above the screen a tool never takes the click as a touch.
- **Hold the barrel button and move** the pen above the screen to turn the view.
- **In the Line tool**, two taps draw a line; a tap on an existing point carries the chain on
  from it, and a tap on empty space ends the chain (upstream's pen drawing).
- A pen that sends its button as a keyboard key (the OPPO AI Pen sends F21) works the same while
  the pen is above the screen, or up to 5 seconds after.
- If the button does nothing, **Settings › Input › Pen & Touch › Learn pen button** listens for the key
  it sends, and takes that key as the pen's button from then on, under the same rule.
- A pen's second button middle-clicks.
- With a tool open the pen draws and picks without turning the view; fingers still turn it.

Settings › Pen's button jobs don't apply on Android yet: the first button always right-clicks.

## Modelling by touch

A block with a rounded edge, by finger only:

1. **New Sketch**, then tap a plane (here XY at the origin). The view turns to look straight at it.

   ![A new sketch on the XY plane](screenshots/android/01-sketch-on-plane.jpg)

2. **Rectangle**, then tap two opposite corners. Horizontal and vertical constraints are added
   as you go. **Finish Sketch** (bottom right) when done.

   ![A rectangle drawn with two taps](screenshots/android/02-rectangle-two-taps.jpg)

3. **Extrude**. The profile you just drew is already picked ("1 selected"); tapping it again would
   unpick it. Drag the arrow, or type a distance, and **OK**.

   ![The Extrude dialog](screenshots/android/03-extrude-dialog.jpg)

   ![The extruded block](screenshots/android/04-extruded-block.jpg)

4. **Fillet**, tap an edge, and drag the radius arrow with your finger (anywhere along it, not
   just the tip). **OK**.

   ![A fillet radius dragged by finger](screenshots/android/08-fillet-finger-drag.jpg)

   ![The filleted block](screenshots/android/09-filleted.jpg)

Commands not on the ribbon are a search away: tap **Search commands** (top right) and type.

## Threads

**Create ▾ › Thread**, then tap the cylindrical face (a shaft, or the inside of a hole). The size
that fits is filled in (M20 on a 20 mm shaft). Off **Modeled** it is a cosmetic thread, drawn
but not cut; with **Modeled** on it is upstream's exact helical thread: ISO metric, trapezoidal,
Acme, buttress or pipe forms, any `M<diameter>x<pitch>` designation, several starts, either hand,
a runout and a chamfered tip. To change a thread later, double-tap it in the **History** bar.

The port's own helical B-rep threads (a custom pitch on any diameter, print clearance, a start
angle) were retired in 0.41.0a for upstream's modelled threads; designs that have them open with
upstream's thread on the same face, the old values kept in the design's metadata
([android-whats-new.md](android-whats-new.md#0410a)).

## Plugins (gears)

Upstream SolidCraft runs plugins since 0.41.0 (an experimental first version), and the port
builds them in. The first is [SolidCraft Gears](https://github.com/bherbruck/solidcraft-gears),
an involute spur gear generator: download its `.zip` from its releases page, then **Settings ›
Plugins › Install plugin…** and pick the file in Android's file picker. Installed plugins run from
the **Plugins** menu (**Plugins › Plugins…**), each with a dialog built from its parameters. This
works from 0.41.0b; 0.41.0a can't install plugins ([known issues](android-known-issues.md)). Tested
on a Galaxy Z Fold ([the test](android-0410a-test.md#5-plugins-on-a-galaxy-z-fold)). An agent over
MCP can't install a plugin, but it can run a package unpacked in its own folder. The port's own Gear command was
retired in 0.41.0a; gears made with it stay in their designs as ordinary sketches and features.

## Rendering

**Workspace ▾ › Render** (top left) opens SolidCraft's Render workspace: studio lighting,
materials and image export, with a live preview. **Start Render** makes the image and **Export
completed image** saves it through the file picker. **Return to Design** goes back.

![The Render workspace](screenshots/android/22-render-workspace.jpg)

## Claude Code (MCP server)

**Settings** (the gear, top right) › **MCP server** lets Claude Code drive the app, from Termux on
this device or from a computer on the same Wi-Fi. Tick **Turn on the MCP server**, choose **This
device** or **Another computer**, tap **Copy** under **Start Claude Code with it** and paste the
command into the terminal. On one device, keep SolidCraft on screen next to Termux (split screen or
a pop-up window): Android pauses it in the background.

![Settings › MCP server](screenshots/android/mcp-01-settings-this-device.jpg)

Everything about it (the settings, files, security, troubleshooting): [android-mcp.md](android-mcp.md).

## Mouse and keyboard

A USB or Bluetooth mouse and keyboard work as on the desktop: hover highlights what a click will
pick, the navigation preset's buttons move the view (default: right drag orbits, middle drag pans,
Shift+middle orbits), the wheel zooms to the cursor, right-click opens the context menu, and
keyboard shortcuts work as on the desktop (tested: Ctrl+Z, Ctrl+Y, Ctrl+S, Ctrl+O, E for Extrude,
S for search, Esc).

| Mouse: an edge selected | Keyboard: command search |
|---|---|
| ![An edge selected with a mouse](screenshots/android/10-mouse-select-edge.jpg) | ![Command search typed on a keyboard](screenshots/android/11-command-search.jpg) |

## Typing values

Tap a field (a dialog's value, command search, a rename) and Android's on-screen keyboard comes
up; type, and tap outside or press Back to put it away. It covers the lower part of the screen,
so a dialog low on the screen may sit under it; a hardware keyboard avoids that.

A field the app focuses for you (a new parameter's name, a rectangle's dimension boxes as you
place its first corner) takes a hardware keyboard's typing at once, but the on-screen keyboard
waits until you tap the field (since 0.42.0a, [#6](https://github.com/deveshrai/Solidcraft-Android-Port/issues/6)).
Once it is up it stays up as Tab moves to the next box; if you hid it with its ⌄ key, tap the
field again to bring it back.

A value box tapped with a finger (a dialog's distance, a rectangle's width as you draw it) gets
the number pad under it instead: digits, brackets, + − × ÷, mm, in and deg, Clear, Enter, and
Keyboard for the on-screen keyboard. A sketch tool's boxes stay put under a finger, so you can tap them while drawing (since
0.67.1c, [#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)).

![Typing on the on-screen keyboard](screenshots/android/12-on-screen-keyboard.jpg)

## Files

**File** opens the menu: Open, Insert (STEP, mesh, design), Save, Save As, and Export (STL, 3MF,
STEP, OBJ, DXF of the view, URDF, JSON). Each opens Android's file picker, so files can come from
and go to the device, an SD card, Google Drive or any storage app.

![The File menu](screenshots/android/13-file-menu.jpg)

- **Save** (the disk icon, or Ctrl+S) on a design opened from a file writes back to that file,
  wherever it is. The app remembers this across restarts.
- **No file picker** (the Files app missing or turned off, as in some work profiles): saves and
  exports ask for a file name and go to **Download/SolidCraft**. Open and Insert need the Files app.
- **Export STL / 3MF** asks which bodies first (tap them in the view or the Browser).
- **Insert STEP / Insert Mesh** brings a part in as a component next to what is there.

![A STEP part and an STL mesh inserted](screenshots/android/14-step-and-stl-inserted.jpg)

- **Open** names the tab after the design's own name, the one it was saved under. A design saved by
  0.22.0a may carry "Untitled (n)" from that release's Save As; **Save As** it once to rename it.
- On Samsung devices the window handle sits at the top centre, over the tab strip, and a tap there
  can open Samsung's window menu instead of the **+** tab button. **Ctrl+N** or **File › New
  Design** always opens a new tab.

![A STEP bracket inserted next to a helical M20, on a Galaxy Z Fold](screenshots/android/fold-10-step-inserted.jpg)

## Back, Home and rotation

- **Back** (the gesture or button) closes what is open: Settings, a dialog, a menu, a sketch tool,
  command search, the on-screen keyboard. With nothing open it leaves the app as Home does; your designs
  stay open.
- **Home** and coming back: the app is as you left it.
- **Rotation**: the layout follows; portrait works, with a narrower ribbon.

![The app in portrait](screenshots/android/15-portrait.jpg)

## Phones and foldables

On a narrow screen (a phone, a foldable's cover screen) the ribbon folds its panels into menus:
**Create ▾**, **Modify ▾**, **Arrange ▾**, with the full list of commands in each. Folding or
unfolding keeps the app and the design.

| Cover screen | Create menu |
|---|---|
| ![The app on a cover screen](screenshots/android/16-cover-screen.jpg) | ![The Create menu on the cover screen](screenshots/android/17-cover-create-menu.jpg) |

## Limits

- Autosave recovery is not available on Android yet: save your work.
- Ribbon labels are shortened at high screen densities ("Cham…" for Chamfer); the tooltip and
  command search have the full names.
- Other apps can't open files in SolidCraft ("Open with") yet: use File › Open.
