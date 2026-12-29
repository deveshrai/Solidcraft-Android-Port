# What's new in the Android port

Each port release is an upstream SolidCraft release plus the port's own changes, named with a letter
until the next upstream release (0.24.0a, then 0.24.0b…). APKs:
[releases](https://github.com/deveshrai/Solidcraft-Android-Port/releases). What is still wrong or
missing: [android-known-issues.md](android-known-issues.md).

- [0.77.0a](#0770a): upstream 0.77.0 (measure in a section, Rib and Web in a direction, Form Revolve, many modelling fixes); a pen's button can be learned ([#27](https://github.com/deveshrai/Solidcraft-Android-Port/issues/27)); the pointer in older desktop windows ([#9](https://github.com/deveshrai/Solidcraft-Android-Port/issues/9), [#10](https://github.com/deveshrai/Solidcraft-Android-Port/issues/10)); keep a copy of a design before you save it in this version
- [0.76.0a](#0760a): upstream 0.76.0 (large designs show at once, Thicken with a changing wall, a 3D printing allowance for Hole, many modelling fixes); keep a copy of a design before you save it in this version
- [0.75.0a](#0750a): upstream 0.75.0 (Press Pull moves a whole face, centre lines in drawings, packed STEP files, faster STEP import, many modelling fixes); keep a copy of a design before you save it in this version
- [0.74.0a](#0740a): upstream 0.73.0 and 0.74.0 (Inset Surface, Section Analysis that follows a face, large designs open and save faster, many modelling fixes); keep a copy of a design before you save it in this version
- [0.72.1a](#0721a): upstream 0.72.0 and 0.72.1 (3D Blend Curve, tangent Draft, many modelling fixes); letting go of a dragged part no longer freezes the app ([#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26)); keep a copy of a design before you save it in this version
- [0.71.0a](#0710a): upstream 0.70.0 and 0.71.0 (a new look for the 3D view, T-spline surfaces, Full Round fillets, custom thread sizes); keep a copy of a design before you save it in this version
- [0.69.2b](#0692b): without Android's file picker, saving asks for a file name first ([#25](https://github.com/deveshrai/Solidcraft-Android-Port/issues/25))
- [0.69.2a](#0692a): upstream 0.69.1 and 0.69.2 (the 3D view opens faster); a quick finger drag takes the Move arrows, and the part stays where you left it ([#23](https://github.com/deveshrai/Solidcraft-Android-Port/issues/23)); saving works on a device without Android's file picker ([#24](https://github.com/deveshrai/Solidcraft-Android-Port/issues/24))
- [0.69.0a](#0690a): upstream 0.69.0 (welds, Edit Face, faster threads); a lens above a finger in sketch tools ([#3](https://github.com/deveshrai/Solidcraft-Android-Port/issues/3)); a choice for a finger's long press ([#19](https://github.com/deveshrai/Solidcraft-Android-Port/issues/19)); STEP files too big for the phone are refused, not a crash ([#21](https://github.com/deveshrai/Solidcraft-Android-Port/issues/21))
- [0.68.0b](#0680b): a quick finger tap on a ribbon group's name opens its list again ([#20](https://github.com/deveshrai/Solidcraft-Android-Port/issues/20))
- [0.68.0a](#0680a): upstream 0.68.0 (Forms, Parting Draft, reference images in the view); with a finger, Enter on the number pad moves to the next empty value box ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17))
- [0.67.1c](#0671c): a finger can tap a sketch tool's value box, and it gets the number pad ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17))
- [0.67.1b](#0671b): a two-finger tap no longer draws a stray shape in a tool when the fingers land a moment apart ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17))
- [0.67.1a](#0671a): upstream 0.65.0 to 0.67.1 (Living Hinge, faster kernel work on every core, Split Body keeps one piece); a two-finger tap right-clicks and a three-finger tap undoes (#13, #14, #18)
- [0.64.0a](#0640a): upstream 0.64.0 (center lines in drawings, welds over gaps and holes, Onshape assemblies from STEP); a hovering pen highlights and its button works above the screen; the OPPO pen's button (#12)
- [0.63.0a](#0630a): upstream 0.60.1 to 0.63.0 (parts lists in drawings, fast big assemblies, fillets that keep the edge); a pen's barrel button opens the menu and the pen wheel (#5, #12)
- [0.60.0a](#0600a): upstream 0.60.0 (Assemble mode, joints that capture position, faster fillets and shells, Extrude To Next)
- [0.59.0a](#0590a): upstream 0.58.3 and 0.59.0 (tap a sketch line's size to type it, Break View, lofts to a point); Back works on Android 17; tested on a Pixel 9
- [0.58.2a](#0582a): upstream 0.58.0 to 0.58.2 (annotations on the model, designs from other versions open at once); no black window at a cold start
- [0.57.0c](#0570c): no crash report after Android closes the app; Back works before Android 16 (#11)
- [0.57.0a](#0570a): upstream 0.54.0 to 0.57.0 (part and assembly files, pen and touch); tested on a Galaxy Z Fold in DeX
- [0.53.0a](#0530a): upstream 0.51.1 to 0.53.0
- [0.51.0a](#0510a): upstream 0.49.0 to 0.51.0; in a sketch one finger draws the selection box (#8)
- [0.48.1a](#0481a): upstream 0.46.0 to 0.48.1; tested with a linear stage built from plugins
- [0.45.0b](#0450b): no more closing on a chamfer preview or after a while on Adreno phones
- [0.45.0a](#0450a): upstream 0.43.0 to 0.45.0 (drawings); upstream's touch navigation, and a finger drags sketch geometry
- [0.42.0a](#0420a): upstream 0.42.0; the on-screen keyboard waits for a tap (#6)
- [0.41.0b](#0410b): plugins install and run on Android; tested on a Galaxy Tab, a Galaxy Z Fold, a Pixel 9 and Googlebooks
- [0.41.0a](#0410a): upstream 0.41.0 with plugins; SolidCraft for Android and Googlebook OS; the port's gears and helical threads retired
- [0.40.0-rc.3b](#0400-rc3b): the app's top bar below a DeX window's title bar
- [0.40.0-rc.3a](#0400-rc3a): upstream's 0.40.0-rc.3 pre-release; a model locomotive built over MCP
- [0.40.0-rc.2a](#0400-rc2a): upstream's 0.40.0-rc.2 pre-release and its new kernel, solidcore
- [0.30.1a](#0301a): upstream 0.29.0 to 0.30.1, an OpenGL ES fallback, crash reports you can save
- [0.28.0a](#0280a): upstream 0.28.0, a crosshair for picking by finger
- [0.27.1a](#0271a): upstream 0.26 and 0.27, long threads, a thread start angle, faster checks
- [0.25.1a](#0251a): upstream 0.24.1, 0.25.0 and 0.25.1; a sturdier way to follow upstream
- [0.24.0b](#0240b): faster gears, a steadier MCP server
- [0.24.0a](#0240a): upstream 0.24.0, the MCP server, thread fixes
- [0.23.0b](#0230b): finger-scrolled menus
- [0.23.0a](#0230a): gears, upstream 0.23.0
- [0.22.0a](#0220a): helical B-rep threads, upstream 0.22.0
- [0.21.0a](#0210a): the first lettered release, upstream 0.21.0

## 0.77.0a

**Some saved sketches move when you open them.** A line, circle or arc that is tangent to a spline,
conic or ellipse now really touches it; before, it could be a little off (up to 0.77 mm in upstream's
tests). SolidCraft names the sketch and says how far it moved. A body made from it stays as you saved
it; Undo shows the rebuilt one ([#40107](https://github.com/tangency-labs/solidcraft/pull/40107)).

**Keep a copy of a design before you save it in 0.77.0a.** The design format is now 107 (0.76.0a
wrote 105): an earlier release warns when it opens the newer file, and something may be missing.

**If an AI assistant works in the app (the MCP server), save your own work first.** An assistant that
starts a new design can still replace the one in front, with its unsaved changes, when it is the only
one open ([#42238](https://github.com/tangency-labs/solidcraft/issues/42238)). Ask it to use a new tab.

Some tools can still give a wrong part without a warning: **check the volume, or look at a section,**
after

- a **Shell** of a body that holds several solids or a closed hollow, or to the outside with a rounded
  end opened;
- **Offset Face** or **Transform Face** beside a fillet or chamfer: move the face first, then make the
  fillet or chamfer;
- a **Fillet** at the foot of a low step, wall or rib, with a radius larger than the flat beside it, or
  at the foot of a boss close beside a slot ([#44060](https://github.com/tangency-labs/solidcraft/issues/44060));
- a **Chamfer** wider than a slanted face at the end of its edge ([#43998](https://github.com/tangency-labs/solidcraft/issues/43998)).

**Joints:** a joint moved after a **Capture Position** is back at the captured position when the design is
opened again. Capture the position once more before you save ([#44017](https://github.com/tangency-labs/solidcraft/issues/44017)).

The full list is upstream's **Known problems** for [0.77.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.77.0).

**On Android:**

- **Learn your pen's button** ([#27](https://github.com/deveshrai/Solidcraft-Android-Port/issues/27)). Some pens send their button as a key SolidCraft doesn't
  know. In **Settings › Input › Pen & Touch**, tap **Learn pen button** and press the button: from
  then on it opens what the pen's right-click opens. Pens that already work need nothing, and
  **Forget** undoes it. A pen whose button never reaches the app can't be learned; Learn then says that
  nothing arrived.
- **The pointer in a desktop window** ([#9](https://github.com/deveshrai/Solidcraft-Android-Port/issues/9), [#10](https://github.com/deveshrai/Solidcraft-Android-Port/issues/10)). Where older Android leaves a window's
  shadow to the app, the picture was drawn up and left of where the pointer worked, and its edges were
  cut off. That is fixed on an Android 14 emulator; whether it is what happens in Samsung DeX,
  only a device that shows it can tell.
- **A new display size** in Android's settings reaches SolidCraft while it runs.
- **The finger lens** is drawn over a sketch's value boxes, no longer under them.
- **Settings on a phone held upright:** a drop-down keeps its choice on one line instead of breaking it
  letter by letter, and the Pen & Touch page fits the screen. That page also no longer says that this
  build can't read pens.

How it was tested: [the test](android-0770a-test.md).

**Upstream 0.77.0**, the parts you will notice most:

- **Section Analysis:** measure between the edges and corners of a cut.
- **Rib and Web** can grow along a direction you choose.
- **Forms:** **Form Revolve** turns a profile into an editable Form; select, grow and shrink edge rings.
- **Pattern on Path:** **Even** spreads the copies evenly.
- **Press Pull** moves a flat face and a fillet's round face together when both are selected.
- **Large designs:** the window no longer freezes while features dragged in the History rebuild.
- **Fixed:** many wrong or refused parts in Shell, Fillet, Chamfer, Transform Face, sheet metal and
  other tools.

## 0.76.0a

**Before you update: keep a copy of a design before you save it in 0.76.0a.** The design format is
now 105 (0.75.0a wrote 104): an earlier release warns when it opens the newer file, and something
may be missing.

**If an AI assistant works in the app (the MCP server), save your own work first.** An assistant that
starts a new design can replace the one in front, with its unsaved changes
([#42238](https://github.com/tangency-labs/solidcraft/issues/42238)). Ask it to use a new tab. The
other two problems listed for 0.75.0a, a change that lands in the wrong design and a design that saves
over another one's file, are fixed.

Some tools can still give a wrong part without a warning: **check the volume, or look at a section,**
after

- a **Shell** of a body that holds several solids or a closed hollow, or with Outside or Both sides
  beside a round;
- **Offset Face** or **Transform Face** on a face beside a fillet or chamfer: move the face first, then
  make the fillet or chamfer;
- a **Fillet** at the foot of a low step or wall, with a radius larger than the flat beside it.

The full list is upstream's **Known problems** for
[0.76.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.76.0).

**Works differently now:**

- **Offset Face, Transform Face and Replace Face** refuse to move a face beside a fillet that rests on
  an edge. Before, the fillet could stay behind and the part was wrong. A few of these moves came out
  right in 0.75.0 and are refused too: move the face first, then make the fillet. Saved designs open as
  you saved them.
- **Fillet and Chamfer** at the foot of a step with a rounded top can be refused when they are larger
  than the flat part of the wall and a hole, slot, rib or pin is in the way.
- **Split Body**: the largest piece keeps the body's name.
- **Circular Pattern** refuses an angle that stacks every copy on the original.

**On Android:** nothing new of the port's own. It was tested on the emulator and, after the release, on a
Samsung foldable ([the test](android-0760a-test.md)).

**Upstream 0.76.0**, the parts you will notice most:

- **Large designs** show at once, as saved, while the rest is worked out, and dragging a part of a large
  assembly no longer freezes the window.
- **Thicken:** the wall of a flat sheet can get steadily thicker from one point to another.
- **Hole:** an allowance for 3D printing on top of a standard size.
- **Move/Copy:** turn about an axis until one edge points like another.
- **Drawings:** a section can show its cut face alone.
- **Interference** remembers what you decided about each clash.
- **Sketch:** groups can hold patterns.
- **Files:** STEP and IGES export can include the curves of sketches, and files with spline surfaces
  are read several times faster (upstream's figures).
- **Fixed:** many wrong or refused parts in Shell, Fillet, Chamfer, Combine and other tools.

## 0.75.0a

**Before you update: keep a copy of a design before you save it in 0.75.0a.** The design format is
now 104 (0.74.0a wrote 103): an earlier release warns when it opens the newer file, and something
may be missing.

**If an AI assistant works in the app (the MCP server), save your own work first.** These are
upstream's, and can lose unsaved changes:

- An assistant that starts a new design can replace the one in front, with its unsaved changes
  ([#42238](https://github.com/tangency-labs/solidcraft/issues/42238)). Ask it to use a new tab.
- Its change can land in the wrong design when you open a file or switch tabs meanwhile, with
  **Wait for files to open** or **Show the agent's pointer** on. Both are off by default: leave them
  off ([#42338](https://github.com/tangency-labs/solidcraft/issues/42338)).
- Don't let it revert a design while you work in another one: your unsaved changes there can be lost.
- After it goes back to a checkpoint, or its batch fails, your design can come back with another
  design's file, and Save then writes over that file. Check the file name, and use Save As
  ([#42257](https://github.com/tangency-labs/solidcraft/issues/42257)).

Some tools can still give a wrong part without a warning: **check the volume, or look at a section,**
after a Shell with Outside or Both sides (Inside is safer, but not when one body holds solids that
touch), a Fillet or Chamfer at the foot of a step or boss, and an Offset Face beside a rounded
corner. The full list is upstream's **Known problems** for
[0.75.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.75.0).

**Works differently now:**

- **Press Pull** on a flat face moves the whole face, starting at 2 mm, and the faces beside it
  follow. For straight walls on the outline, use Extrude.
- **Stitch** refuses two solids that overlap: use Combine with Join.
- **A new drawing** has a smaller title block; the old one is in Preferences.
- **Thicken in Forms** measures the wall on the surface, also on curved sheets.

**On Android:** nothing new to see. The app was tested again on the emulator and, after the release,
on a Samsung foldable ([the test](android-0750a-test.md)).

**Upstream 0.75.0.** The highlights:

- **New modelling tools:** Rib and Web round their roots; a loft along guide rails runs on smoothly
  from its ends; Weld in Forms joins rim points within a distance.
- **New in the view and the history:** Look At faces a section squarely; steps for dragging the
  Move/Copy handles; folders in the history from the right-click menu.
- **Sketches:** a new text starts with the last font and height, and Fix takes a selection box.
- **Drawings:** centre lines between edges and along a cylinder's axis, and dimensions to them.
- **Files:** packed STEP files (`.stpZ`, `.step.gz`) open.
- **Themes:** Cadmium Dark and Cadmium Light.
- **Faster:** a large solid from a STEP file comes in up to 4 times faster, and a design with large
  solids opens about 20% faster with a third less memory (upstream's figures).
- **Fixed:** many wrong or refused parts in Shell, Fillet, Thicken and other tools.

## 0.74.0a

**Before you update: keep a copy of a design before you save it in 0.74.0a.** The design format is
now 103 (0.72.1a wrote 101): an earlier release warns when it opens the newer file, and something
may be missing.

**If you saved a design with a converted mesh in 0.72.1a**, open the copy from before that save: its
sketches may have gone wrong ([#40036](https://github.com/tangency-labs/solidcraft/issues/40036)).
This version no longer does that, and the other two problems listed for 0.72.1a are fixed too.

A few tools can still give a wrong part without a warning: **check the volume** after a Shell on a
body whose solids touch, Thicken half to each side, Offset Face beside a boss with a rounded or
chamfered foot, and a two-distance Chamfer on several flats of a shaft. The full list is upstream's
**Known problems** for [0.74.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.74.0).

**On Android:**

- **Undo while a dragged part's move computes** is safer: if the move fails or you cancel it, the
  Undo that was waiting no longer takes back the edit before it
  ([the test](android-0740a-test.md)). Offered to upstream too
  ([#41770](https://github.com/tangency-labs/solidcraft/pull/41770)).
- The fix for the freeze when you let go of a dragged part ([#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26))
  is now in upstream itself, for every platform.

**Upstream 0.73.0 and 0.74.0.** The highlights:

- **New modelling tools:** Inset Surface, Split Body and Surface Trim with a solid, Unstitch along
  chosen edges, Parting Draft with an angle for each side, and Mirror and Pattern copy an Edge Flange.
- **New in the view:** Section Analysis follows a face, an axis or a plane; Move by right-clicking a
  face; Look At along an edge.
- **Sketches:** a corner handle for a fillet or chamfer, and more control over snapping.
- **Fixed:** many wrong or refused parts in Offset Face, Hole, Shell, Chamfer, Fillet, Mirror,
  Pattern and sheet metal.
- **Faster:** large designs save about 30% faster and are read in about half the time on ARM, which
  phones and tablets use (upstream's figures); STEP import uses every core.
- **Languages:** Greek, Persian (right to left) and Slovak.
- **Changed behaviour:** changing an angle dimension keeps its first line where it is; Repair Part
  closes flat; Shell refuses some shapes it used to get wrong.

## 0.72.1a

**Before you update: keep a copy of a design before you save it in 0.72.1a.** The design format is
now 101 (0.71.0a wrote 100): an earlier release warns when it opens the newer file, and something
may be missing. From upstream's **Known problems**
([0.72.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.72.1),
[0.72.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.72.0)), fixed in upstream's
0.73.0, which the next port release will bring:

- Sketches on a converted mesh in a design from 0.71 or older can go wrong
  ([#40036](https://github.com/tangency-labs/solidcraft/issues/40036)): don't save over the old file.
- Undo right after opening a design can bring back a second copy of a body
  ([#40040](https://github.com/tangency-labs/solidcraft/issues/40040)): Redo before you save.
- Splitting a bent sheet metal part can go wrong
  ([#37506](https://github.com/tangency-labs/solidcraft/issues/37506)).

**On Android:**

- **Letting go of a dragged part no longer freezes the app** ([#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26)). In an assembly
  with joints and many cuts, the app stood still for seconds each time a dragged part was let go. It
  now computes in the background: the part stays where you left it, a progress bar shows with a
  Cancel, and you can go on turning the view. On the reporter's gearbox, on the emulator, a tap
  right after letting go waited 4.6 s before and 0.4 s now
  ([the test](android-0721a-test.md)). The computing itself takes as long as it did.
- **Undo pressed while a move computes** waits, then takes back that move.
- The fix is offered to upstream too ([#40501](https://github.com/tangency-labs/solidcraft/pull/40501)).

**Upstream 0.72.0 and 0.72.1.** The highlights:

- **New:** 3D Blend Curve, a **Tangent** choice in Draft, loft sections from 3D sketches,
  expressions in Edit Face, text in sketch groups, and more control over a Form's Bridge.
- **Fixed:** a tapered Extrude could give a wrong part without a message in 0.70 and 0.71 (port
  0.71.0a too): **check designs made with one**. Also Offset Face, Thicken, sheet metal, Shell, STEP,
  Fillet, Chamfer and Patch.
- **Faster:** Delete Face, Surface Loft and Revolve.
- **Changed behaviour:** Split Body on sheet metal with an angled plane leaves two blanks with square
  edges and a gap.

## 0.71.0a

**Before you update: keep a copy of a design before you save it in 0.71.0a.** The design format is
now 100 (0.69.2b wrote 98): an earlier release warns when it opens the newer file, and something
may be missing. A few tools can give a wrong part without a warning: read upstream's **Known
problems** for [0.71.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.71.0) and
[0.70.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.70.0).

**Upstream 0.70.0 and 0.71.0.** The port waited for 0.71.0, as 0.70.0 didn't open very large designs
saved by earlier versions. The highlights:

- **A new look for the 3D view:** softer studio light, a satin metal finish, lighter edge lines and
  shading in corners. The look of before is **Classic**, under Settings › Graphics › 3D look. The
  corner shading (Ambient occlusion) is now on for everyone; on a design that draws slowly the view
  leaves it out while it moves.
- **Modelling:** T-spline surfaces that attach to a body's edges, a fillet between faces and a Full
  Round, patterns of picked faces, flat chamfer corners, thread sizes saved under a name, a pivot
  point for Move's Rotate, lofts whose sections can be reordered.
- **Files:** GD&T and dimensions in STEP files, and STEP parts stored as triangles.
- **Changed behaviour:** some sheet metal corners and cuts come out differently, and a Join that
  would lose part of a body is refused. Upstream's notes say which designs to check.

**On Android:**

- The view draws with the new shading on devices that use OpenGL ES; without a fix it stayed empty.
- On a phone the toolbar's tools fold behind their tabs, and a finger opens them.
- On a phone the crosshair button is no longer half off the screen or over the Sketch panel's
  buttons, and it takes a quick tap.
- The rest is as it was: a finger takes the Move arrows, the lens, saving without the Files app.

Tested on the Android emulator, at a tablet's and a phone's size, not yet on a real device
([the test](android-0710a-test.md)). If the view feels slow on yours, turn off **Ambient occlusion**
or choose **Classic** under Settings › Graphics, and please [tell us](https://github.com/deveshrai/Solidcraft-Android-Port/issues).

## 0.69.2b

**A name box where there is no file picker** ([#25](https://github.com/deveshrai/Solidcraft-Android-Port/issues/25)). On a device or in a work
profile without the Files app, 0.69.2a saved to **Download/SolidCraft** under the design's own name,
so Save As couldn't give a copy another name. Now Save As, a design's first save and every export
ask for the file name first and show where the file goes. Save still updates the same file without
asking. A name already in the folder is kept: Android numbers the new file.

The message that says where the file was saved looked like an error and was only in English. It is
now an ordinary message in the app's language, and so is the one that says the picker is missing
(in English, German, Japanese, Korean, Chinese and Russian).

With the file picker, nothing changes. Upstream and the design format are the same as in 0.69.2a.

## 0.69.2a

**Upstream 0.69.1 and 0.69.2**: the 3D view opens sooner after the weld textures of 0.69.0 slowed
it down, the textures are back as pictures over the beads, and a butt weld on the end of a bent
channel runs round its bends again. Upstream's notes:
[0.69.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.69.1),
[0.69.2](https://github.com/tangency-labs/solidcraft/releases/tag/v0.69.2).

**Dragging a part's arrows with a finger** ([#23](https://github.com/deveshrai/Solidcraft-Android-Port/issues/23)). In Move, a quick drag on an arrow often
turned the view instead of moving the part, and after a drag that did work, the next tap anywhere
could make the part jump. Now the arrow takes the finger however quick the drag is, and the part
stays where you let go. A tap on empty space then applies the Move, as OK does (upstream's own
behaviour for fingers and pens).

**Saving without Android's file picker** ([#24](https://github.com/deveshrai/Solidcraft-Android-Port/issues/24)). On a device or in a work profile where the
Files app is missing or turned off, saving failed. Now the design, or an export, is saved to
**Download/SolidCraft**, and a message says where. Save then keeps writing to the same file. Open
and Import still need the Files app, and say so.

**With a pen in use, a finger turns the view during a sketch tool**, as upstream has it; the port's
one-finger selection box in sketches got in the way.

The design format is unchanged: 0.69.2a and 0.69.0a open each other's designs.

## 0.69.0a

**Upstream 0.69.0**: everything in upstream's
[release notes](https://github.com/tangency-labs/solidcraft/releases/tag/v0.69.0). The big welds
release (every weld type built as a solid bead, with its ISO or AWS symbol in 3D), Edit Face for
freeform and analytic faces, faster threads, STEP import on more threads, and many shell, boolean
and import fixes.

**A lens above your finger in sketch tools** ([#3](https://github.com/deveshrai/Solidcraft-Android-Port/issues/3), asked for by a2nr). A fingertip covers the
point it places. Now, while one finger is down in a sketch tool, a lens above it shows the spot
under it 2.5 times larger: the model, the sketch, the snap marker, and a cross where the point
lands. Slide to aim, watching the lens, and lift: the point goes where the lens showed, snapped as
a tap would be. A tap still places a point at once. Near the top of the view the lens moves beside
the finger. Mouse and pen are unchanged. Preferences › Pen & Touch › Magnifier under a finger turns
it off.

**A choice for a finger's long press** ([#19](https://github.com/deveshrai/Solidcraft-Android-Port/issues/19)). Preferences › Pen & Touch › A finger's long press:
Select Other (the default, as before), Search Commands, or the wheel. Select Other is also in the
two-finger tap's menu. A mouse and a pen keep Select Other.

**A STEP file too big for the phone is refused, not a crash** ([#21](https://github.com/deveshrai/Solidcraft-Android-Port/issues/21)). Reading a STEP file takes
many times its size in memory, and Android closes an app whose memory runs out, losing the open
design. A file that upstream's own estimate says won't fit is now refused before it is read,
naming the memory it needs and what the device can spare. Upstream only warns about such a file,
since a computer can fall back on swap.

Designs saved by 0.69.0a are format 98, as upstream 0.69.0's, and don't open in earlier port
releases.

Tested: [android-0690a-test.md](android-0690a-test.md).

## 0.68.0b

**A quick finger tap on a ribbon group's name opens its list** ([#20](https://github.com/deveshrai/Solidcraft-Android-Port/issues/20)). Since 0.67.1b a lone
finger's press waits for the finger to lift (so a two-finger tap draws nothing stray), and a tap
shorter than that wait reached the app as a press, a release and the pointer's going all at once,
so the group's name (Create, Modify…) missed the click and its list didn't open. A slower tap and
the arrow above the name worked, which is why it happened only sometimes. Now the release comes a
moment after the press.

Designs are format 96, as in 0.68.0a.

Tested: [android-0680b-test.md](android-0680b-test.md), on a Pixel 9 with a virtual touchscreen.

## 0.68.0a

**Upstream 0.68.0**: everything in upstream's
[release notes](https://github.com/tangency-labs/solidcraft/releases/tag/v0.68.0). Forms, its
freeform modelling, is a mode of its own, like Sketch, with Insert Edge, frozen points, Smooth and
Even out; Parting Draft drafts every wall away from a parting plane in one step; a reference image
is moved, scaled and calibrated in the view; an earlier sketch is edited with later features shown;
many fillet and chamfer fixes, and faster shells, welds and cuts. Upstream's desktop app now takes
its pen input through the web's hook (Pencil mode, pen button jobs); the Android app keeps its own,
so pens behave as in 0.67.1c.

**With a finger, Enter on the number pad moves to the next empty value box**
([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)). Enter places a shape with
the pointer for the values not typed, and a lifted finger leaves none: a rectangle with only its
width typed came out flat and was refused ("the corners must differ in x and y"). Now, with a
finger, Enter in the width box moves to the height box, as Tab does on a keyboard, and the pad
follows; Enter there places the rectangle. A mouse, a pen and a keyboard's Enter are as before.

Designs saved by 0.68.0a are format 96, as upstream 0.68.0's, and don't open in earlier port
releases.

Tested: [android-0680a-test.md](android-0680a-test.md), on a Pixel 9 with real fingers: the Enter
fix, and three-finger undo.

## 0.67.1c

**A finger can tap a sketch tool's value box** ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)). While a rectangle, a line or another
shape is drawn, its value boxes (a rectangle's width and height) ride beside the corner being
placed, and keep clear of the pointer so they never cover what it points at. A finger has no
hover: it is the pointer only while it touches, so a finger landing on a box moved the box away,
and the tap moved the corner instead. Now the boxes stay put under a finger (a mouse and a pen are
kept clear of as before), the tapped box takes the value, and it brings up the number pad a
dialog's value field has, with Keyboard on it for the system keyboard.

Tested: [android-0671c-test.md](android-0671c-test.md).

## 0.67.1b

**A two-finger tap no longer draws in a tool** ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)). Real fingers land up to tens of
milliseconds apart (up to 66 ms on a Galaxy Z Fold), and in 0.67.1a the first finger's press
reached the tool before the second finger landed. Moving the pointer to the second finger then
made that press a press-and-drag, which the Rectangle, Circle and Polygon tools take as a shape, and
a two-finger tap could leave a stray rectangle or corner. Now a lone finger's press waits 0.1 s: a
second finger landing meanwhile drops it, and the tool sees only the right-click. A one-finger tap
is as quick as before (its press and release reach the app together when it lifts); a finger held
still, or a one-finger drag, has its press 0.1 s later, where it landed.

Tested: [android-0671b-test.md](android-0671b-test.md).

## 0.67.1a

**Upstream 0.65.0 to 0.67.1**: everything in upstream's release notes for
[0.65.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.65.0),
[0.66.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.66.0),
[0.67.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.67.0) and
[0.67.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.67.1). Among them: section
views in drawings, Living Hinge for laser-cut plates, fillets and other kernel work on every core
of the device, Split Body keeping one piece or splitting with several planes, an Insert Fastener
gallery, sketch Move and Copy with 3D arrows, and many fillet, shell and weld fixes. An agent's
long design changes no longer compare every pair of earlier mates, which made a long run slower
the longer it went ([upstream #27064](https://github.com/tangency-labs/solidcraft/issues/27064),
profiled for the port).

**A two-finger tap right-clicks; a three-finger tap undoes**
([#13](https://github.com/deveshrai/Solidcraft-Android-Port/issues/13),
[#14](https://github.com/deveshrai/Solidcraft-Android-Port/issues/14),
[#18](https://github.com/deveshrai/Solidcraft-Android-Port/issues/18)). Two fingers tapped together
open the menu of what is between them (a face, an edge, a sketch line, empty space), so deleting
by finger no longer needs a long press, which is Select Other's. In a tool the tap is its
right-click: in the Line tool it ends the chain, then the tool. Three fingers tapped together undo.
The first finger of a two-finger gesture no longer clicks where it lifts, so a tap or a pinch in
the Line tool leaves no stray point. [Guide](android-touch.md#tapping-with-two-or-three-fingers).

**Code mode isn't on Android.** Upstream 0.67's `run_script` runs an agent's TypeScript program on
QuickJS, which has no Android build yet, so the port leaves it out as upstream does on 32-bit
Windows and FreeBSD. A call says so, and commands and batches work as before.

Designs saved by 0.67.1a are format 95 and don't open in earlier port releases.

Tested: [android-0671a-test.md](android-0671a-test.md), on a Galaxy Z Fold with a virtual
touchscreen made by Android's `uinput` tool (taps of two and three still fingers, two-finger pans
and pinches). Real fingers are for #13, #14 and #18 to try.

## 0.64.0a

**Upstream 0.64.0**: everything in upstream's
[release notes](https://github.com/tangency-labs/solidcraft/releases/tag/v0.64.0). Drawings get a
Center Line tool and renamable views, and a detail of a section view keeps its cut; a weld bead
stops at a gap and a fillet weld builds over a hole; STEP import places Onshape assemblies as the
file does; Hindi; many fillet, shell, offset and boolean fixes.

**A pen hovers** ([#12](https://github.com/deveshrai/Solidcraft-Android-Port/issues/12)). A pen
above the screen is the pointer, as a mouse is: rows light up and tooltips show, and a click of its
barrel button there, without touching, is the right-click: the pen wheel on the model, a row's menu
in the Browser. With a tool open the click is the tool's right-click: in the Line tool it ends the
open chain, then the tool. Held and moved, the button turns the view. Before, only a tap with the
button held counted. A hand's tremble no longer moves the pointer, so tooltips open, and a click
stays a click.

**A pen's tap is a tap.** A real pen's tap slides a few points; in the Line tool most S Pen taps
drew a short segment, two points each. A pen tap now gets the 12 points of room upstream's web app
gives it.

**A pen button sent as a key works** (#12). The OPPO AI Pen sends its button as a keyboard key
(F21), not with the pen. Pressed while the pen is above the screen, or up to 5 seconds after, it is
the right-click where the pen was. Android's own stylus button keys are taken the same way.

Designs saved by 0.64.0a are format 91 and don't open in earlier port releases.

Tested: [android-0640a-test.md](android-0640a-test.md), on a Galaxy Tab with its S Pen, on a Galaxy
Z Fold and the emulator with a virtual pen, and with a virtual Bluetooth key sending F21. A real
OPPO pen is for #12 to try.

## 0.63.0a

**Upstream 0.60.1 to 0.63.0**: everything in upstream's release notes for
[0.60.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.60.1),
[0.60.2](https://github.com/tangency-labs/solidcraft/releases/tag/v0.60.2),
[0.61.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.61.0),
[0.62.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.62.0) and
[0.63.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.63.0). Drawings get parts
lists, templates and sheets exported as SVG or PNG; big assemblies change, explode and solve in
milliseconds; a fillet bigger than the face beside it keeps the edge; a design can save an STL, 3MF
or STEP beside itself at every save; STEP export is twice as fast; IGES export.

**A pen is a pen** ([#12](https://github.com/deveshrai/Solidcraft-Android-Port/issues/12),
[#5](https://github.com/deveshrai/Solidcraft-Android-Port/issues/5)). Android's pens reached the
app as fingers, so a pen's button did nothing and a pen alone had no way to Delete. Now a tap with
the barrel button held is a right-click: on the model it opens the pen wheel at the tip (More has
the whole menu, with Delete), and on a Browser row its menu. The pen's pressure and tilt reach the
app too, and with a tool open the pen draws without turning the view; with nothing open it still
turns the view as a finger does. Settings › Pen's button jobs don't apply yet: the first button
always right-clicks, the second middle-clicks.

**Back closes Select Other's list**, which a held finger opens; it sent the app to the background
with the list still showing.

Each modelled thread in a part takes longer than the one before since upstream 0.60.1: the
cassette's five tapped holes take 6 to 23 s each on a Pixel 9 (in
[known issues](android-known-issues.md#upstreams-not-the-ports)).

Designs saved by 0.63.0a are format 90 and don't open in earlier port releases.

Tested: [android-0630a-test.md](android-0630a-test.md), on a Pixel 9 with a virtual pen, a Galaxy Tab with its S Pen, and
the cassette and the linear stage built over MCP.

## 0.60.0a

**Upstream 0.60.0**: everything in upstream's
[release notes](https://github.com/tangency-labs/solidcraft/releases/tag/v0.60.0). Joints capture a
part's position where you make them, and Assemble mode drags parts; slow fillets are 37 to 48%
faster and hard shells up to 32%; Extrude has To Next, and To / From Object take a construction
plane or point; many booleans, fillets and shells that failed now build; cable routes build a cable
body; Break View works on round parts; DXF and SVG sketch import keep what was drawn.

**Upstream's new start-up step.** Upstream 0.60 moves Cam's commands into a crate of their own,
which each program installs first thing. The Android app does too: the port's checks found that
without it, the app would have closed at its first command.

**A timed MCP batch keeps each step's time with its step**, now that upstream computes a batch's
design changes ahead past the steps that leave the design as it is.

Designs saved by 0.60.0a are format 85 and don't open in earlier port releases. Designs from 0.59
rebuild their fillets, booleans, shells, lofts, splits and imports once, beside the window, when
first opened.

Tested: [android-0600a-test.md](android-0600a-test.md), on the Android 16 emulator, with the
cassette and the linear stage built over MCP; not yet on a real device.

## 0.59.0a

**Upstream 0.58.3 and 0.59.0**: everything in upstream's release notes for
[0.58.3](https://github.com/tangency-labs/solidcraft/releases/tag/v0.58.3) and
[0.59.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.59.0). In a sketch, tap a
selected line, arc or circle with a finger or pen to type its size; with a pen, each Line stroke
draws one segment. Pen & Touch has a reorderable pen wheel. Drawings have Break View; lofts can end
at a point, with up to 16 guide rails; construction axes and planes can be edited; STEP import and
repair are better, and Shell is up to 3.4× faster. There is a Basque translation.

**Back works on Android 17.** On a Pixel 9 with Android 17, Back did nothing until the next touch:
Android hands Back to the app's back callback there, and the app, which draws nothing while idle,
only saw it at its next frame. Back now wakes the app at once.

**Back closes every window.** Back closed the File page, menus, crash reports, Settings and tools,
but left the app with About or Messages still open. It now closes any of the app's windows, one per
press, and leaves the app only when nothing is open. On Android 16, where one
press can arrive twice, it counts once.

Designs saved by 0.59.0a are format 84 and don't open in earlier port releases. Designs from 0.58
rebuild their fillets and booleans once, beside the window, when first opened.

Tested: [android-0590a-test.md](android-0590a-test.md), on a Pixel 9 (Android 17) and the Android 16
emulator, with the cassette and the linear stage built over MCP on both.

## 0.58.2a

**Upstream 0.58.0 to 0.58.2**: everything in upstream's release notes for
[0.58.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.58.0),
[0.58.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.58.1) and
[0.58.2](https://github.com/tangency-labs/solidcraft/releases/tag/v0.58.2): annotations on the 3D
model (the Annotate tab), review markups, continuity you choose for lofts and fillets, a Wedge
primitive, and designs saved by another version open at once and rebuild beside the window.

**No black window at a cold start.** The first start after the app was closed showed a black window
until the 3D view's shaders had compiled, up to about 15 s on the emulator. They now compile beside
the window, as in upstream's desktop app: the app draws at once, and the 3D view joins it when they
are ready.

Designs saved by 0.58.2a are format 83 and don't open in earlier port releases.

Tested: [android-0582a-test.md](android-0582a-test.md), on the Android 14 and 16 emulators, with the
cassette and the linear stage built over MCP.

## 0.57.0c

**No crash report when Android closed the app** ([#11](https://github.com/deveshrai/Solidcraft-Android-Port/issues/11)).
A run not closed from inside the app was reported at the next start as an unclean exit, even
when it was swiped away from recent apps, closed for memory in the background or force-stopped. Since
Android 11 keeps why each run of an app ended, the next start now drops those reports, and a real
crash says its cause (a native signal such as SIGSEGV, a Java exception, or Android stopping it as not
responding) instead of "between commands".

**Back works before Android 16** (#11). Back did nothing on Android 12 to 15: the key went to the
app's window, which dropped it, before Android's Back handling could see it. Back now closes what is
on screen, as Escape does (the File page, the File menu, a crash report, a question, Settings, a
tool), and with nothing open leaves the app as Home does. On Android 16 and later Back goes
through Android's Back callback, as before.

0.57.0b is the test build for #9 and #10 only ([0.57.0b-test](https://github.com/deveshrai/Solidcraft-Android-Port/releases/tag/v0.57.0b-test-android)),
so this release is c. Its upstream is still 0.57.0, and designs are still format 81.

Tested: [android-0570c-test.md](android-0570c-test.md), on the Android 14 emulator.

## 0.57.0a

**Upstream 0.54.0 to 0.57.0**: everything in upstream's release notes for
[0.54.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.54.0),
[0.54.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.54.1),
[0.55.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.55.0),
[0.56.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.56.0) and
[0.57.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.57.0): parts, assemblies and
drawings as their own files, 3D notes, GD&T on drawings, much faster fillets, Insert Gear, and
upstream's own pen and touch input with a number pad for values.

The port's touch carries over: touchscreen navigation is still on by default, and its switch is now
on upstream's **Pen & Touch** page in Settings.

**An agent works on the design you opened again.** Since upstream 0.55, an agent connected to the
MCP server was refused on a design opened through File › Open; it is no longer.

Linked designs (a `.scasm` assembly with its `.scprt` parts) open from Android's picker without
their linked files: see [android-known-issues.md](android-known-issues.md).

Designs saved by 0.57.0a are format 81 and don't open in earlier port releases.

Tested: [android-0570a-test.md](android-0570a-test.md), on a Galaxy Z Fold with DeX on a TV: the
mouse lines up as the window moves and resizes (#9, #10), and a USB-C charger built over MCP.

## 0.53.0a

**Upstream 0.51.1 to 0.53.0**: everything in upstream's release notes for
[0.51.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.51.1),
[0.51.2](https://github.com/tangency-labs/solidcraft/releases/tag/v0.51.2),
[0.52.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.52.0) and
[0.53.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.53.0).

The port's own parts carry over: upstream redrew the drop-down menus, so a finger dragging a long
drop-down scrolls it again; upstream redrew the crash reports as cards, so **Save a copy** is now
inside an opened report.

Designs saved by 0.53.0a are format 76 and don't open in earlier port releases.

Tested: [android-0530a-test.md](android-0530a-test.md), on the emulator.

## 0.51.0a

**In a sketch, one finger draws the selection box**
([#8](https://github.com/deveshrai/Solidcraft-Android-Port/issues/8), asked for by Vealdvyn).
While a sketch is edited, one finger dragged from empty space no longer turns the view: it draws
the selection box, as a mouse drag does, and lifting it selects what the box spans. A finger on
the sketch's geometry still drags it, two fingers still pan and pinch-zoom, and with the view bar's
orbit button on one finger turns the view. Outside a sketch nothing changed.

**Upstream 0.49.0 to 0.51.0**: everything in upstream's release notes for
[0.49.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.49.0),
[0.49.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.49.1),
[0.50.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.50.0) and
[0.51.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.51.0).

Designs saved by 0.51.0a are format 72 and don't open in earlier port releases.

Tested: [android-0510a-test.md](android-0510a-test.md), on the emulator: box selection by finger,
the 650 mm linear stage over MCP from the Extrusions and Gears plugins, and an upgrade from 0.48.1a.

## 0.48.1a

**Upstream 0.46.0 to 0.48.1**: everything in upstream's release notes for
[0.46.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.46.0),
[0.47.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.47.0) and
[0.48.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.48.0), with their fixes up to
[0.48.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.48.1), including a Privacy page
in Preferences. The port's MCP server page now follows it.

Designs saved by 0.48.1a are format 66 and don't open in earlier port releases.

Tested: [android-0481a-test.md](android-0481a-test.md), on the emulator and a Galaxy Z Fold, with a
650 mm linear stage built over MCP from the Extrusions and Gears plugins (12.3 s on the Fold) and a
cone's base edge chamfered by finger.

## 0.45.0b

**The app no longer closes when a chamfer is previewed**, or now and then after using it a while.
On a Galaxy Z Fold, picking a cone's base edge in Chamfer closed 0.45.0a every time. The cause was
not the geometry: Rust's standard library on Android takes one of the system's thread keys for each
of the app's ~150 thread-locals, and Android gives an app about 128, shared with the graphics
driver. Adreno phones ran out first, and the app stopped itself. The app's thread-locals now share
one system key (`apps/solidcraft-android/src/tls_keys.rs`). On the Fold the same steps, a
cylinder's top edge and three folds and unfolds mid-design all went through.

## 0.45.0a

**Upstream 0.43.0, 0.44.0, 0.44.1 and 0.45.0**: drawings (sheets, views, dimensions, notes and
parts lists, exported as SVG or PNG), big assemblies drawn as instances, a document browser,
sheet metal from the part's surfaces, plugins that import files, and everything else in
upstream's release notes for [0.43.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.43.0),
[0.44.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.44.0),
[0.44.1](https://github.com/tangency-labs/solidcraft/releases/tag/v0.44.1) and
[0.45.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.45.0).

**Touch navigation is upstream's.** Upstream 0.45.0 has its own (one finger orbits, two pan, a
pinch zooms; Preferences › Navigation), and the port now uses it, on by default on Android, in
place of its own. Two things the port's code did and upstream's didn't are kept: a finger on a
point, curve or dimension of the sketch being edited drags it instead of orbiting, and a finger
turns the view with a dialog open, so what Extrude or Create Sketch picks can be reached. The
crosshair, finger-dragged arrows and finger-scrolled drop-downs are unchanged.

Designs saved by 0.45.0a are format 63 and don't open in earlier port releases.

Tested: [android-0450a-test.md](android-0450a-test.md), by finger on a Galaxy Tab.

## 0.42.0a

**Upstream 0.42.0**, with its new Preferences › Security page (signing and checking saved
designs) and everything else in [upstream's release notes](https://github.com/tangency-labs/solidcraft/releases/tag/v0.42.0).

**The on-screen keyboard waits for a tap** ([#6](https://github.com/deveshrai/Solidcraft-Android-Port/issues/6)).
A window or tool that focuses a field by itself (Add parameter, a rectangle's dimension boxes) no
longer brings the keyboard up over the dialog or the sketch: it comes up when you tap the field,
and a hardware keyboard still types into the focused field at once. Tapping a field after hiding
the keyboard with ⌄ brings it back.

Tested: [android-0420a-test.md](android-0420a-test.md), with a practice bracket built over MCP on a
Galaxy Tab in 8 s.

## 0.41.0b

**Plugins work on Android and Googlebook OS.** In 0.41.0a, Preferences › Plugins said plugins were
for the desktop app, and nothing could be installed: upstream keeps installed plugins in a per-user
folder under `$XDG_DATA_HOME` or `$HOME`, and an Android app has neither. The app now gives upstream's
plugin code its own private folder. **Install plugin…** takes a plugin's `.zip` through Android's file
picker, and its entries run from **Plugins › Plugins…**, as on the desktop.

Tested on a Galaxy Z Fold with [SolidCraft Gears](https://github.com/bherbruck/solidcraft-gears)
0.1.1: installed, run from the menu, and run by an agent over MCP to make every gear of a
limited-slip differential with mounting brackets and sleeved bushings (100 calls, 18.7 s, no
interference among its 30 bodies; [the test](android-0410a-test.md#5-plugins-on-a-galaxy-z-fold)).
Upstream's plugin runtime compiles each plugin to machine code at run time, and Android allows it.

Also since 0.41.0a, on the same build as 0.41.0a: the cassette test on a Galaxy Tab (41.8 s), a
Galaxy Z Fold (44.8 s) and a Pixel 9 (66.5 s), recorded; the app on HP and Dell XPS Googlebooks;
two layout problems on a phone held upright, now in [known issues](android-known-issues.md).

## 0.41.0a

**SolidCraft for Android and Googlebook OS.** The port is now named for both: Googlebook OS, on
Google's Googlebook laptops, is Android-based, and the app runs there in a desktop window as it
does in Samsung DeX. Two APKs: **arm64** for phones, tablets and Googlebooks with a Snapdragon
chip, and **x86_64** for Googlebooks with an Intel chip (which would otherwise translate the arm64
code). Neither has been tried on a Googlebook yet.

**Upstream 0.41.0** merged (a stable release, after the 0.40 pre-releases). Its headline:
**plugins**, sandboxed WebAssembly that works through SolidCraft's own commands, installed from a
`.zip` in Settings › Plugins; the first is [SolidCraft Gears](https://github.com/bherbruck/solidcraft-gears),
an involute spur gear generator. Also: a Constrain dialog for assemblies, fillets and chamfers that
hold up on real parts, STEP import that keeps faces it used to drop, sheet-metal folds that no
longer shatter into strips, snap points everywhere, and much more
([upstream's notes](https://github.com/tangency-labs/solidcraft/releases/tag/v0.41.0)).

**The port's gears and helical threads are retired.** With plugins upstream (gears among them)
and upstream's exact modelled threads, the port's own Gear command and helical B-rep threads were
taken out; they may come back as plugins. What it means for your designs:

- **Designs saved by earlier port releases open.** Each helical thread becomes upstream's modelled
  thread on the same face: an ISO designation (M10) keeps its size and pitch; a custom pitch gives
  way to the size the face takes. Clearance, offsets and the start angle are gone from the model,
  but every value is kept in the design's metadata (`io.github.deveshrai.solidcraft-android`), so
  nothing saved is lost. For the exact old geometry, export STEP from 0.40.0-rc.3b first.
- **Gears stay** as ordinary sketches and features; only Edit Gear is gone.
- **Designs are upstream's own format now** (55): what you save on Android opens in upstream
  SolidCraft 0.41.0 on a computer, and the reverse.

**Kept:** touch (orbit, pan, pinch, the crosshair picker, finger-scrolled menus), the MCP server on
the network, desktop windows in DeX, crash reports you can save, and the OpenGL ES and Adreno
fallbacks, all carried over to upstream's reorganised code (its new `ui-kit` and `viewport-gpu`
crates).

**Tested** on the Android emulator: the locomotive and track built over MCP, and designs from every
earlier port release opened ([the test](android-0410a-test.md)). After release, the cassette test
(121 MCP calls) on a Galaxy Tab (41.8 s), a Galaxy Z Fold (44.8 s), a Pixel 9 (66.5 s) and the
emulator in a laptop-sized window (39.8 s), all recorded; the app ran as on any Android device on HP
and Dell XPS Googlebooks. A phone held upright crops a wide part in the isometric view and puts the
crosshair button half off the screen. **Not tested yet:** plugins on a device
([known issues](android-known-issues.md)).

## 0.40.0-rc.3b

A pre-release, like 0.40.0-rc.3a, with one fix: **in a Samsung DeX window the app's top bar (File,
Settings, the design tabs, Report a bug) was hidden under the window's title bar**, so Settings
couldn't be reached without going full screen. The app now keeps below a desktop window's title
bar; full screen, phones and tablets out of DeX look as before
([before and after](android-0400rc3a-test.md#4-0400-rc3b-settings-in-a-dex-window)).

## 0.40.0-rc.3a

**A pre-release, like upstream's** [0.40.0-rc.3](https://github.com/tangency-labs/solidcraft/releases/tag/v0.40.0-rc.3).
Designs saved in it are format 52 (upstream's 51 plus the port's helical threads), which 0.30.1a and
0.40.0-rc.2a can't open. It installs over 0.40.0-rc.2a and 0.30.1a; for work, stay on
[0.30.1a](https://github.com/deveshrai/Solidcraft-Android-Port/releases/tag/v0.30.1a-android).

**Upstream 0.40.0-rc.3** merged (395 commits). For threads: an external modelled thread now runs
down to a shoulder and is trimmed at its face, so a nut seats on a bolt's head (it stopped up to a
turn short), and a modelled thread on one hole no longer stops the next one taking a thread. Also:
interference checks run in the background, Edit in Place for linked designs, an opt-in setting to
remember dialog values, faster mesh export, and many fixes and translations.

**The port's own changes:** none to its features. The merge keeps every port hook (touch, the
crosshair, gears, helical threads, crash reports, the MCP server) beside upstream's changes; port
strings upstream now has use upstream's text.

**Tested** on a Galaxy Tab (Android 17, Mali-G1-Ultra, in DeX): an agent built a 3D-printable
G-scale locomotive mechanism and 400 mm of track, 51 parts in 95 MCP calls, in 9.0 s, with no two
parts overlapping ([the test](android-0400rc3a-test.md)). GPU tessellation works on the Mali GPU.

## 0.40.0-rc.2a

**A pre-release, like upstream's.** Upstream's [0.40.0-rc.2](https://github.com/tangency-labs/solidcraft/releases/tag/v0.40.0-rc.2)
is for people who choose to test it, and so is this. Designs saved in it are format 51 (upstream's 50
plus the port's helical threads), which 0.30.1a can't open: keep a copy of anything you care about.
Stay on [0.30.1a](https://github.com/deveshrai/Solidcraft-Android-Port/releases/tag/v0.30.1a-android) for
work. Android installs it over 0.30.1a, and 0.40.0a will install over it; going back to 0.30.1a means
uninstalling first, which deletes the app's own settings and crash reports (save designs elsewhere first).

**Upstream 0.40.0-rc.2** merged (696 commits). Its headline: **solidcore**, a new pure-Rust geometry
kernel, replaces truck for every boolean, fillet, shell and thread. Modelled threads are exact
helical sweeps with many more forms (trapezoidal, Acme, buttress, pipe), several starts, both hands,
runouts and chamfered tips. Also new: Align follows frames, Find Limits on joints, new Preferences
layouts, and many fixes. Upstream lists its own known problems with solidcore (variable fillets,
some shells, planar faces with more triangles) in [its release notes](https://github.com/tangency-labs/solidcraft/releases/tag/v0.40.0-rc.2).

**The port's own changes:**

- **Helical threads on solidcore.** The port's thread (any pitch, depth, flank angle, clearance,
  offsets, start angle) is now an exact screw sweep cut by one boolean, as upstream's threads are; its
  old truck code is gone. In the Thread dialog, **Custom** ends upstream's **Form** list, and a
  modelled ISO metric thread has a **Helical B-rep** box. `hand: both` works for helical threads too.
- **Helical threads run off a free end** with a negative start or end offset (to one pitch), so a nut
  with countersinks fits its bolt; before, the partial turn where the groove began stood across the
  mating thread ([the bolt and nut](android-0400rc2a-test.md#4-a-bolt-and-its-nut)).
- **Gears** work on solidcore unchanged.
- **No more crash at every launch on Adreno GPUs.** Upstream 0.40's GPU tessellation shader crashes
  Qualcomm's compiler (Galaxy Z Fold, Adreno 840), and a driver crash can't be caught. Bodies are built
  on the CPU on Adreno under Android, and a launch that dies compiling that shader on any other GPU sends
  the next ones to the CPU.
- **Designs from every earlier port release still open**, threads included.
- **Tested on a Galaxy Z Fold** (Android 17) over MCP: five gear types and five threads, port and
  upstream, all built ([the test](android-0400rc2a-test.md)).

## 0.30.1a

**Upstream 0.29.0, 0.30.0 and 0.30.1** merged (442 commits). Among much else: Preferences in twelve
pages under four headings, saved as soon as they change; lasso selection; Measure starts with your
selection and takes construction geometry; Sketch Offset with several copies; Plane through an axis
and a point; keep and compare renders; a Render workspace with one editor per selection; inch
fasteners; security fixes for agent chat, lock files and API keys. Designs are now format 49 (upstream's
48 plus the port's helical threads).

**The port's own changes:**

- **A phone whose graphics can't start no longer just closes**
  ([port issue #4](https://github.com/deveshrai/Solidcraft-Android-Port/issues/4), a Galaxy A04): the app
  leaves cleanly instead of being aborted, and the next launch starts on OpenGL ES; a launch that can't
  start writes `startup-error.txt` where a computer can reach it over USB.
- **The 3D view draws on OpenGL ES.** Upstream 0.30.1's viewport shader doesn't compile there (an
  `invariant` OpenGL ES refuses), which left the view empty on any GPU without working Vulkan; the port
  compiles it without that on OpenGL.
- **Crash reports you can save:** they're announced at the next start, and Help › Crash Reports has
  **Save a copy** on each, through Android's picker. **Report…** and **Report a bug** draft the issue on
  this port's tracker.
- **Tested on a Pixel Tablet emulator** on both Vulkan and OpenGL ES, with the DevTerm enclosure, a
  helical gear and a helical thread over MCP: [android-0301a-test.md](android-0301a-test.md).

![The enclosure built over MCP on OpenGL ES](screenshots/android/opengl-es-enclosure-build-emu-0301a-6x.gif)

## 0.28.0a

**Upstream 0.28.0** merged (206 commits). Among much else: drag rows in History to reorder features;
nested Browser groups, and groups and components reordered by dragging; personal Sheet Metal Rules;
the Hole type list previews each hole; Parameters can apply several edits together and sort by name;
whole bodies light up for body inputs; the 3D mouse may orbit an open sketch; Finnish, and more of
German, Danish, Polish, Ukrainian and others; DXF export strict readers accept.

**The port's own changes:**

- **Pick with a crosshair** ([port issue #2](https://github.com/deveshrai/Solidcraft-Android-Port/issues/2),
  asked for by [a2nr](https://github.com/a2nr)): a button at the end of the view bar. While it is on,
  a finger on the model aims a crosshair above the fingertip instead of orbiting, and lifting it selects
  what the crosshair is on: a thin edge, a small face. Only a finger presses the button and brings up the
  crosshair; a mouse works as before. [How to use it](android-touch.md#picking-with-a-crosshair).

  ![Picking a bore's top edge with the crosshair](screenshots/android/crosshair-fixture-edge-tab-0280a.gif)

- **Tested on a Galaxy Tab** with a DevTerm-like handheld and its screwed enclosure, and a2nr's
  drafted fixture, both over MCP: [android-devterm-test.md](android-devterm-test.md). Joins into drafted
  faces can fail first and need a retry, or stall; that is upstream's kernel, measured the same on
  upstream builds.

  ![A screw head and an edge picked with the crosshair, then Press Pull and Fillet](screenshots/android/devterm-enclosure-pick-ops-tab-0280a.gif)

## 0.27.1a

**Upstream 0.26.0 to 0.27.1** merged (429 commits). Among much else:

- **Sketching:** an equation-driven curve (x(t), y(t)); a dimension can measure a model edge; snap where
  two guides meet; hold horizontal or vertical and line up with other points at once; press and drag
  draws one line; Sketch Intersect with faces and bodies; 3D sketch Line, Spline and Point.
- **Modelling and assemblies:** feature windows choose Join, New Body or Cut from what the material
  touches; Align places components; cut and paste features between components; Insert Design picks
  another open design; ISO 7380-1 button head cap screws in the parts library.
- **Working:** settings profiles (save, switch, export, import); a right-click menu in text fields;
  History playback on the Inspect ribbon; command search shows where a command lives in the ribbon;
  Perspective field of view and wheel zoom speed in Preferences.

**The port's own changes:**

- **Long threads.** A helical thread of more than about 85 turns (an M10 longer than about 128 mm)
  hung or failed. Threads now use 16 stations a turn (0.3 µm off the true helix on M10), and are checked
  without a second full mesh: every M10 from 15 to 220 mm builds in 0.03–0.8 s on a Mac, and a 220 mm
  lead screw in 1.2 s on a Galaxy Tab.
- **Measuring threaded parts** gives the right volume (a long screw used to measure larger than the
  bare rod) and takes seconds: Measure on the linear stage below went from 67 s to 2 s on a Mac.
- **Checks between parts a hair apart** (a screw in a bore 0.2 mm wider) mesh the two parts finer
  instead of intersecting them: clearance 551 s → 4 s, and the right distance (it said 0 mm).
- **Start angle** on a helical thread (Thread › Helical B-rep, or `start_angle`): turns the groove to
  phase it against a mating thread. A modelled screw through a modelled nut still meets it at the nut's
  ends; why, and what's next: [android-thread-mating.md](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-thread-mating.md). Saved as a pending
  design-format change (`helical-thread-start-angle`): the port now writes format 45.
- **The title bar shows the port's version**, with its letter: *v0.27.1a*.
- **Android:** upstream's new clipboard reads (theme paste, the text-field Paste) are left out on
  Android, like on the web; upstream now vendors winit 0.30.13 too, and the port's input patch is applied
  on top of it.

Tested on the emulator and a Galaxy Tab: a linear stage (guide rods, bearing blocks, lead screw, nut,
coupling, motor) built over MCP in 68 s on the tablet; a design saved by 0.24.0b opens with the same
volumes ([the run](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-thread-mating.md#5-the-test-run)).

## 0.25.1a

**Upstream 0.24.1, 0.25.0 and 0.25.1**, released in one night, merged. Among much else:

- **Modelling:** a Cone primitive; Cylinder and Box placed by reference edges, a corner or the centre;
  Sketch Transform (one box with handles to scale, move and turn a selection); add points to an existing
  spline; define a parameter as you go by typing `name = value` in a value box; better sketch dimensions
  (switch a circle between radius and diameter, delete from the right-click menu); Press Pull on a
  fillet's round face edits the fillet.
- **Working:** copy and paste bodies and components, also between designs; Send to Slicer; Canvas to
  Sketch; Insert SVG/DXF lets you place, size and turn the drawing first; reopen the designs open at the
  last quit; Repeat Last Command; dialogs open in the left column in place of the Browser and History,
  with OK and Cancel at the top.
- **Faster on big models**, new themes (CGA, 1-bit), Arabic, and Turkish and French complete.
- **Fixed in 0.25.1:** an Extrude to Object set to Join could merge bodies of different components.
- **New designs save as `.sc`**; `.solidcraft` files keep opening, and saving one keeps its name.

**Design files:** format 42 (upstream's 41 plus the helical threads). Designs saved by every earlier port
release open, gears and helical threads included; upstream's releases still ask to be updated rather
than open a port design (export STEP to share).

**Following upstream, made sturdier.** Upstream moves fast (three releases in one night), and the port now
follows it without holding it back ([android-sync.md](android-sync.md#how-the-port-stays-mergeable)):

- **Every upstream file the port changes is registered**, by area (touch input, helical threads, gears,
  design files, agents and the MCP server, kernel speed, the Android build), with the tests that prove
  each area still works; a merge that adds an unregistered change, drops a marked fix, or leaves a test
  filter matching nothing stops with the fix to make.
- **`scripts/android-sync.sh --preview`** tries the newest upstream release in a scratch worktree and
  says what it would conflict with and which port areas it touches, before anything changes; it
  predicted every conflict and fix this merge needed. `--latest` merges it.
- **Designs saved by the port are kept as tests**: a gear and a helical thread saved by 0.24.0b are now
  in upstream's design corpus, so each merge proves port designs still open and evaluate as saved.
- Port strings upstream adds with the same text are dropped automatically.

**Tested on a Galaxy Tab** ([the port report](android-port-report-0.25.1a.md), with every check and screenshot) (SM-X840): installs over 0.24.0b with settings kept; the MCP server, gears (an
18-tooth spur gear still 110 faces), helical threads and timed batches over MCP; the worm gearbox saved by
0.24.0b opens with its gears still editable; Save As offers `.sc`; touch navigation; Send to Slicer is
greyed out, as Android has no slicer to send to. Upstream's *Reopen designs* doesn't work on Android yet
([known issues](android-known-issues.md)).

## 0.24.0b

Still upstream 0.24.0. This release fixes a live session that went wrong: Claude Code in Termux on a
Galaxy Tab, designing a worm gearbox, saw its calls time out, a hub join run for over 25 minutes, and the
app closed as "not responding". The whole story, with before and after numbers:
[android-speed.md](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-speed.md).

![A worm gearbox built over MCP on a Galaxy Tab](screenshots/android/mcp-worm-gearbox-tab.gif)

- **The app stays responsive during an agent's long command.** Agent commands, timed batches included,
  compute off the window thread, with a chip saying what is computing and a **Stop** button; Android no
  longer closes the app.
- **Long MCP calls wait instead of timing out.** A call still running after a few minutes answers
  *"still running: call `pending`"*, and the agent waits for the result through `pending` instead of
  sending the command again. Each MCP session has its own thread, so one long call holds up no other.
- **Gears are simple B-rep.** A tooth flank is one to three exact Béziers (root fillet and involute)
  instead of a spline whose every span was a face: an 18-tooth spur gear has 110 faces instead of 326,
  the same shape to within 3.4 µm. Every boolean on a gear does less work.

  ![One tooth, before and after: each colour is one face](screenshots/android/gear-flank-faces.png)

- **Joins flat on a gear's face are quick.** The hub join that never finished on the tablet takes 5.7 s:
  the kernel no longer traces flank faces that can't reach the contact.
- **`gear.create` with bore, keyway and hub: 161 s → 2.5 s.** The hub is a disc and the bore is cut once
  through both, instead of two bores lying on each other.
- **Booleans on gears and helical threads 2–3× faster**: B-spline surfaces skip the basis functions
  that are zero, with the same results.
- **`scripts/android-sync.sh` keeps these fixes through upstream merges**: it stops when one of them goes
  missing ([android-sync.md](android-sync.md#the-ports-speed-fixes)).

Still slow, in upstream's kernel: interference and clearance between two gears (a minute or two), and a
few holes whose first boolean is retried ([known issues](android-known-issues.md)).

## 0.24.0a

**Upstream 0.24.0** (and 0.23.1), merged: among much else, a Weldments tab, the 3D sketch arc, personal Hole
presets, the navigation bar's view commands, the Clay themes, left- and right-handed threads and holes,
perspective while orbiting, and design format 39.

**New in the port:**

- **Settings › MCP server.** One switch, and Claude Code (or any MCP client) in Termux on the device, or on
  a computer on the same Wi-Fi, models in the app while you watch: the page shows the server's address and
  one command to paste, each with Copy; Advanced has the port, a `claude mcp add` command, the access
  token and starting with the app. Every request needs the token; **This device** can't be reached from
  the network. All of upstream's MCP tools work, the port's gears and helical threads too
  ([android-mcp.md](android-mcp.md)).

  ![Settings › MCP server on a Galaxy Z Fold](screenshots/android/mcp-settings-fold.gif)

- **Tested live on a Galaxy Z Fold over Wi-Fi**: a cassette housing with five threaded M2 screws, built and
  checked to fit through the server, 121 operations in 105 s, no failures
  ([android-mcp-live-test.md](android-mcp-live-test.md)).
- **Helical threads take upstream's Thread direction.** Upstream 0.24.0 added right- and left-handed
  threads; the port's helical B-rep threads now use that row instead of their own Left-handed box. Designs
  saved by earlier port releases with a left-handed helical thread open unchanged; `left_handed: true`
  in scripts still means left.
- **Copy reaches Android's clipboard**, everywhere in the app.

**Fixed:**

- A helical thread tapped into a boss under a hollow shell was refused ("the groove removes … mm³, not
  …"), although it was right.
- An internal ISO thread with a clearance in too small a hole was made too shallow for its bolt, silently;
  it now says which drill works ("drill 1.85 mm, or make the clearance smaller").
- Back with Settings open sent the app to the background instead of closing Settings.

**Design files:** format 40 (upstream's 39 plus the helical threads). Upstream releases still can't open
port designs; export STEP to share.

## 0.23.0b

- **Ribbon menus scroll with a finger.** Upstream 0.23.0 made menu rows draggable onto the ribbon, so a
  finger could no longer scroll a long menu, and on a foldable **Model › Create** stopped at Web: Gear and
  the rest were out of reach. A finger now scrolls; a mouse still pins.
- Tested on a Galaxy Z Fold: gears, helical threads, STEP and STL, Open and Save As; a known-issues page.

## 0.23.0a

- **Gears**: ten involute types with bore, DIN 6885 keyway and hub, previewed and editable after
  ([android-gears.md](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-gears.md)); smooth twisted and scaled sweeps.
- **Upstream 0.23.0**, merged.
- **Save As** names the tab after what was typed in the picker.

## 0.22.0a

- **Helical B-rep threads**: exact threads, custom pitch on any diameter, clearance, offsets
  ([android-threads.md](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-threads.md)).
- **Upstream 0.22.0**, merged, with its Render workspace working on the device.

## 0.21.0a

- **Upstream 0.21.0**, merged; the first release named with a letter.
- Back closes what is open; a user guide for touch, mouse and keyboard, files and foldables
  ([android-touch.md](android-touch.md)).
