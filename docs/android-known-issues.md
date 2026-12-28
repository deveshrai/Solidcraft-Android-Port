# Known issues in the Android port

What is wrong or missing in the current port release, and what is planned for the next one. Each
entry says how to work around it today. Fixed entries move to [Fixed](#fixed) with the release that
fixed them.

Current: **port 0.76.0a** (upstream's 0.76.0). Next:
**0.76.0b**, or the next upstream release's **a**, if upstream releases
first. See also [android-vs-upstream.md](android-vs-upstream.md) for what upstream has that the port
doesn't, and the reverse.

- [For the next release](#for-the-next-release)
- [Planned, larger](#planned-larger)
- [Upstream's, not the port's](#upstreams-not-the-ports)
- [By design](#by-design)
- [Fixed](#fixed)
- [Keeping this page current](#keeping-this-page-current)

## For the next release

| Issue | Seen on | Work-around today | Plan |
|---|---|---|---|
| **Two- and three-finger taps are little tried with real fingers.** A tap counts when every finger lifts within 0.4 s of the first landing and none slides more than 16 points; a lone finger's press waits 0.1 s for a second finger. Real fingers on a Galaxy Z Fold landed 0 to 66 ms apart and lifted together, within these limits, and on 0.67.1b their two-finger taps drew nothing stray ([the test](android-0671b-test.md)). | Galaxy Z Fold, 0.67.1b | Tap firmly, fingers together | #13, #14, #17 and #18 try 0.67.1b; tune the limits to what they report |
| **A new display size doesn't reach the running app.** Change Android's display size while SolidCraft runs, and its text and buttons keep the size they started with, also after leaving the app and coming back. Taps still land where they should. | Android emulator, 0.76.0a (the code is the same in 0.75.0a) | Close SolidCraft and start it again | Read the display's scale again when Android reports a change |
| **Near the ribbon the finger lens is partly hidden.** In a sketch tool, with the finger less than about a lens's height below the ribbon, the lens's top edge is behind the ribbon. Its middle, where the point lands, still shows. | Android emulator, 0.74.0a (the lens is unchanged since 0.72.1a) | Pan the sketch down a little | Keep the lens below the ribbon |
| **A rectangle dragged out by a finger isn't finished when the finger lifts.** The Rectangle, Circle and Polygon tools also draw by press and drag; with a finger the shape stays a preview with its value boxes: upstream finishes it at the pointer's latest position, which a finger's lift clears ([the test](android-0671b-test.md#5-on-the-galaxy-z-fold)). | Galaxy Z Fold, virtual touchscreen, 0.67.1b | Tap the two corners | Finish a finger's drag where the finger lifted |
| **No add-to-selection by finger.** A tap replaces the selection; picking two separate lines for an angle dimension needs Shift or Ctrl on a keyboard. In a sketch a one-finger drag from empty space draws a selection box (#8). | 0.67.1a ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)) | A selection box, or a keyboard | A sticky multi-select switch on the view bar |
| **In a Samsung DeX window the mouse pointer can be off from what it points at** ([#9](https://github.com/deveshrai/Solidcraft-Android-Port/issues/9), [#10](https://github.com/deveshrai/Solidcraft-Android-Port/issues/10)); maximized, it lines up. Not reproduced yet: on a Galaxy Tab S12 in DeX (0.53.0a) and a Galaxy Z Fold with DeX on a TV (0.53.0a and 0.57.0a), a mouse swept over a button lands within about 1.5 px as the window opens, moves, resizes and is maximized and restored, and on 0.53.0a points clicked in a sketch land within 1 px ([the test](android-0570a-test.md#3-on-a-galaxy-z-fold-in-dex)). | Samsung DeX, 0.51.0a (reported; a Galaxy Tab S7+ in #10) | Maximize the window | Find the device, One UI version or display scaling it needs: the questions in #10 |
| **The OPPO AI Pen's button is untried with the pen.** It comes as a keyboard key (F21), which 0.64.0a takes as the pen's button for 5 s after the pen was last above the screen; tested with a virtual key on a Galaxy Z Fold ([the test](android-0640a-test.md#4-the-pen-on-the-galaxy-z-fold)). | OPPO Find N6 (#12's log), 0.63.0a | On a Browser row, touch it with the pen and press the button: its menu opens (#12) | #12 tries 0.64.0a |
| **A press that closes the pen wheel can start a selection box.** With the wheel open, a pen pressed outside it and dragged closes the wheel and draws the selection box, as a mouse's click and drag outside a menu does; the view's touch navigation is off while a menu is open. | Galaxy Tab with the S Pen, 0.64.0a | Lift the pen after the tap that closes the wheel, or close it with a finger | Upstream's menu behaviour: ask upstream whether the press that closes a menu should start anything |
| **Settings › Pen's button jobs don't apply.** On Android a pen's first barrel button right-clicks (the view's menu, or the pen wheel) and the second middle-clicks, whatever job is set: the jobs are applied by upstream's web input hook, which would make a pen box-select where it turns the view now ([why](android.md#pens-upstreams-input-stream)). Likewise Pencil mode's palm rejection, which upstream offers when a pen first touches. | 0.63.0a | Barrel button: right-click | Apply the jobs and Pencil mode without taking the pen's touches away |
| **A linked design opens without its linked files.** Upstream 0.57's assemblies (`.scasm`) link part files (`.scprt`) beside them; Android's picker gives the app the one file picked, not its folder, so the assembly's components show a missing link (they keep the model saved with the assembly). | Galaxy Z Fold, 0.57.0a | Before moving a linked design to the device, **File › Package** it on the computer (upstream 0.54: the design and everything it links in one `.sc`), and open that | Ask Android for the folder's files (a folder picker) when a design links others |
| **A mouse double-click on a file in Android's picker doesn't open it** in DeX on a TV; a double-click on a folder does, and a tap on the file does. | Galaxy Z Fold with DeX on a TV, 0.57.0a | Tap the file | See whether it is the picker's (Android's) or the mouse's timing |
| **On a slow device a drag that starts slowly counts as a long press.** With the emulator drawing in software, a finger that stayed still a moment before moving showed "Nothing to select here" (the long-press pick) instead of drawing the selection box. | Android emulator (software Vulkan), 0.51.0a | Start moving at once | Find whether the long press is timed by frames, and time it by the touch instead |
| **A plugin runs only from a folder named after its id.** Gears 0.10.0's zip unpacks to `gears-0.10.0`; an agent that runs it from there (`plugin.inspect`) is refused until it is renamed `gears`. Installing through Settings › Plugins isn't affected. | Android emulator, 0.48.1a | Rename the folder to the plugin's id | Upstream's rule: suggest the plugin ship its folder under its id |
| **On Adreno GPUs bodies are built on the CPU.** Upstream 0.40's GPU tessellation shader crashes Qualcomm's compiler, so the port skips it there. Showing a large design can take longer than it would on the GPU. | Galaxy Z Fold (Adreno 840), 0.40.0-rc.2a | None needed | Report the crash upstream with the shader; turn the GPU back on for Adreno once a driver or shader change avoids it |
| **Googlebook screens differ.** The app runs on Googlebooks exactly as on other Android devices, since the Android underneath is the same; it was fine on an HP and a Dell XPS Googlebook (0.41.0a). Other models have other resolutions and scaling, which haven't been tried. | HP and Dell XPS Googlebooks, 0.41.0a | If the layout looks wrong, resize the app's window | Report screenshots from other models: [issues](https://github.com/deveshrai/Solidcraft-Android-Port/issues) |
| **On a phone held upright the isometric view doesn't fit a wide part.** View › Isometric (and an agent's `view.isometric`) leaves a part wider than tall running off both sides of the view; the fit seems to go by the view's height only. | Pixel 9 in portrait, 0.41.0a; the emulator, 0.71.0a | The Home button (since 0.71.0a it fits), turn the phone sideways, or zoom out with a pinch | Fit by width too, in the port or upstream (check upstream first) |
| **A launch that dies in the GPU's driver moves the app to OpenGL ES for good.** The startup guard from 0.30.1a can't tell a crash while compiling a shader from graphics that don't start, so after the Adreno crash above the next launch used OpenGL ES (MSAA 1x) and kept it. | Galaxy Z Fold, the first 0.40.0-rc.2a build | Stop the app in its first quarter-second once (it then goes back to Vulkan), or reinstall | Keep OpenGL ES only when Vulkan failed before the window drew |
| **Going back to an earlier release needs an uninstall.** Android refuses a lower version code; uninstalling deletes the app's settings and crash reports. Designs saved by 0.41.0a (format 55) don't open in earlier port releases. | Any | Save designs to a device folder first, and keep 0.30.1a copies of anything important | By design for a pre-release |
| **A tap on a dialog's OK can also select in the view.** With the crosshair button on, tapping **OK** in the Extrude window (opened by Press Pull on a screw head) closed it and then selected the face of the body behind it, as if the tap went through. Enter in the value field instead did not. | Galaxy Tab, 0.28.0a | Confirm with Enter, or tap empty space after | Find whether the closing tap reaches the view, and stop it there |
| **Preferences' page list once ignored taps.** Right after the first start on OpenGL ES, three taps (finger and mouse) on page names didn't change the page; after a minute and from then on, every tap did. | Pixel Tablet emulator, 0.30.1a | Tap again | Reproduce it; if it is the first seconds after start, find what the window is still busy with |
| **The first crash report's title is cut short** ("Closed …") when it carries a count (×2): the row has one more button (Save a copy) than upstream's. | Pixel Tablet emulator, 0.30.1a | The message below the title says it in full | Wrap the buttons under the title on narrow rows |
| **A file saved to a device folder can lose its extension.** Save As writes the name typed in Android's picker; type *gear* and the file is `gear`, not `gear.sc`. The app itself names the tab and its copy correctly and opens the file again, but file managers and other apps don't know what it is. | Pixel 9 and Galaxy Z Fold, 0.23.0a and b | Type the extension: *gear.sc*, *part.stl* | Ask the picker for the name with its extension kept, or rename the saved document through the provider |
| **Reopen designs doesn't reopen them.** Upstream 0.24.1's Settings › General › *Reopen the designs that were open* records them when the app quits; Android never quits an app that way (it stops it in the background), so nothing is recorded. | Galaxy Tab, 0.25.1a | **File › Open Recent** | Record the open designs when the app goes to the background |
| **Samsung's window handle covers the new-tab button.** On Samsung devices the handle at the top centre sits over the tab strip; a tap there can open Samsung's window menu instead of **+**. | Galaxy Z Fold | **Ctrl+N** or **File › New Design** | Keep the tab strip's buttons out of the handle's area on Samsung devices |
| **Designs saved by 0.22.0a open as "Untitled (n)".** That release's Save As didn't store the typed name in the design (fixed in 0.23.0a), and Open names the tab from the design. | Any, files from 0.22.0a | **Save As** once to rename it | Fall back to the file's name when a design's name is a default "Untitled" one |

## Planned, larger

The kernel rows below (bores, drafted joins) were found on truck. Since 0.40 the port runs on
solidcore, and they haven't been checked there yet.

| Issue | Work-around today | Plan |
|---|---|---|
| **A theme that blurs what is behind the panels shows no blur.** Upstream 0.72 moved the blur to a new window layer that the Android app doesn't use yet. From reading the code; not tried. None of the built-in themes blur, so only a theme of your own can be affected. | A theme without blur | Move the app to upstream's new window layer (`crates/window-gpu`), which also ends the port's own copy of the old one ([android-sync.md](android-sync.md)) |
| **The on-screen keyboard covers the lower half of the screen**; the app doesn't move above it, so a field low in a dialog is typed into blind. | Hide the keyboard with its ⌄ key to see the result; a hardware keyboard avoids it | Resize the window above the keyboard |
| **No autosave recovery.** If Android ends the app in the background, unsaved work is lost. | Save often (Ctrl+S on a design opened from a file writes back to it) | Upstream's recovery folder on Android, offered at the next start |
| **No code mode for agents.** Upstream 0.67's `run_script` (an agent's TypeScript program, run on QuickJS) isn't in the Android app: QuickJS's Rust bindings (`rquickjs-sys`) have no Android build, so a call answers that it isn't available. | Send the commands one at a time, or as one batch (`batch`), as before 0.67 | Generate `rquickjs-sys` bindings for Android's targets, or build them in the port, and turn code mode on |
| **No "Open with".** Opening a `.solidcraft`, STEP or STL from a file manager or a mail doesn't offer SolidCraft. | **File › Open** inside the app | Register the file types and take the shared file as an Open |
| **A cylinder exactly on an existing bore, or a cut starting exactly on a gear's end face, is slow or fails.** A second Ø8 bore on the axis of an existing one fails ("no result"); upstream's kernel retries such contacts many times. (Joins that touch a gear's flat end face are quick since 0.24.0b.) | Start cuts outside the body, bore once after joining ([android-mcp.md](android-mcp.md#long-operations)) | Upstream's kernel: a cheaper path for coincident faces |
| **A join into a drafted face can fail first, or stall.** A feature that joins into a boss extruded with a taper (a cone), while sitting flush on another face, can need the kernel's retry ("Boolean retry: tool displacement…", seconds) or run for minutes: a 4 mm step clipping a 2° boss took 95 s on a Mac, 0.2 s with the step moved clear. Upstream builds measure the same. Details: [android-devterm-test.md](android-devterm-test.md#3-joins-that-fail-first-or-stall). | Build in separate bodies (side view cut by plan view, bosses on their own) and combine last, a piece at a time, flat pieces first: a2nr's fixture 17 s → 4 s on the tablet ([how](android-devterm-test.md#5-built-as-separate-bodies-instead)) | Upstream's kernel: join into a cone without a retry; give up a slow first attempt sooner |
| **A thread's face can't name its body.** `solid.thread` picks the face by a point; with a screw already in its tapped hole the point is on both, and the wrong one is threaded ("something else of the body meets the thread"). | Thread the part before putting it in place | A `body` parameter, as other commands have |
| **MCP: nothing on the device says Claude Code is waiting.** With SolidCraft in the background, an agent's call waits 15 s and then tells the agent to ask you to bring SolidCraft back; nothing on the phone itself says so. | Keep SolidCraft on screen next to Termux: split screen or a pop-up window ([android-mcp.md](android-mcp.md#keep-solidcraft-on-screen)) | A notification while a call waits, tapping it brings SolidCraft back |
| **The phone layout is cramped.** It works in portrait and landscape, but the ribbon and dialogs are tight. | A tablet, or a foldable's inner screen | Larger touch targets and a compact ribbon on narrow screens |

## Upstream's, not the port's

These come with upstream's code and fail the same way on a clean upstream checkout. They are
reported or left to upstream, not patched in the port, so merges stay clean.

- **Seen from below, a part is almost black** in the 3D view's new look (upstream 0.71,
  [#36733](https://github.com/tangency-labs/solidcraft/issues/36733)). Work-around:
  Settings › Graphics › 3D look › **Classic**.
- **Each modelled thread in a part takes longer than the one before**, since upstream 0.60.1: the
  cassette's five tapped holes take 5.8, 10.6, 15.3, 19.6 and 23.3 s on a Pixel 9 (0.59.0a: 4 to
  4.8 s each), and the whole cassette 163 s against 108 s
  ([the test](android-0630a-test.md#6-threads-one-after-another)). Upstream's own Mac app has it from
  0.60.1 to 0.64.0; reported in upstream
  [#27064](https://github.com/tangency-labs/solidcraft/issues/27064#issuecomment-7691606216). The
  threads still build.

- On this port's build Mac, 15 tests fail on a clean upstream 0.24.0 checkout exactly as on the port,
  so they are left to upstream. The app is unaffected.
  - Engine (3): `prism_local_tests::a_ring_cut_round_a_counterbored_hole_in_a_chamfered_disc`,
    `robustness_goldens::seed_36` and `seed_71`.
  - UI (12), mostly egui's texture check in the test harness: `dialogs_hole::…recessed_drill_point_total_depth_dimension_is_outside_partial_tapping`,
    the two `dialogs_thread::contribution_tests`, the three `edit_clipboard` middle-button tests,
    `render_workspace::…product_preview_error_uses_shared_wrapped_surface_and_explicit_retry_target`,
    `select_other::…long_names_stay_inside_the_popup_and_remain_available_on_hover`,
    `toolbar::dropdown_tests::sketch_create_family_rows_paint_the_first_variants_icons`, and
    `ui_kit`'s `positioned_shared_buttons_center_text_…`, `sample_grid_stretches_each_row_…` and
    `square_theme_search_and_focus_ring_…`.
  Everything else passes: 2532 engine tests and 2746 UI tests among them.
- Two more fail on a clean upstream 0.30.1 checkout exactly as on the port, both egui's checks in the
  test harness: `prefs::tests::origin_plane_names_change_only_the_names_shown` ("time shouldn't move
  backwards") and `prefs::tests::the_system_theme_leaves_the_window_to_follow_the_system` (unapplied
  texture deltas). The other 188 Preferences tests pass.
- **Crash reports show their time in UTC**, not the device's time: upstream's crash list reads the
  report's UTC stamp (`crash_ui.rs`), on the desktop too. A report from 03:22 in India lists as 21:52
  the day before (Pixel 9, 0.59.0a).

## By design

- **An agent can't install a plugin.** Over MCP, `plugin.install` refuses the plugins folder, which is
  outside the folders an agent may use. Upstream's rule on every platform: Install plugin… on
  Preferences › Plugins stays with the person at the device.

- **The first open after an update rebuilds the design.** A design keeps its computed model only for
  the build that computed it, so the first time a newer SolidCraft opens it, every feature is
  computed again (the worm gearbox from [android-speed.md](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-speed.md): 2 minutes on a Galaxy
  Tab); saved again, it opens at once (0.4 s). Upstream does the same on every platform.
- **Upstream's releases don't open designs saved by port releases up to 0.40.0-rc.3b** (they read
  the port's helical-thread format changes as a newer build's). Open them in 0.41.0a and save:
  their helical threads become upstream's modelled threads, the old values kept in the design's
  metadata, and the design opens in upstream too
  ([android-vs-upstream.md](android-vs-upstream.md#design-files-and-compatibility)). Designs
  0.41.0a saves are upstream's own format.
- **Split Body nudges its plane** (by micrometres) when the exact split fails, and later cuts across that
  seam can fail. Upstream's kernel; build the two sides as separate solids instead.
- **The MCP server runs the agent's calls only while SolidCraft is on screen.** Android pauses an
  app in the background, so no app can run them then; the call says so rather than hang
  ([android-mcp.md](android-mcp.md#keep-solidcraft-on-screen)).
- **The MCP server is plain HTTP.** As any local development server, it relies on the token and on
  the network: use **Another computer** on networks you trust, or **This device**, which nothing
  else can reach ([android-mcp.md](android-mcp.md#security)).
- **Typing with no field selected runs shortcuts**, as on the desktop: with a hardware keyboard,
  *E* starts Extrude and so on.

## Fixed

| Issue | Fixed in |
|---|---|
| An Undo pressed while a dragged part's move computed took back the edit before it when the move failed or was cancelled | 0.74.0a; seen on the emulator ([android-0740a-test.md](android-0740a-test.md)) |
| Letting go of a dragged part froze the app for seconds in an assembly with many cuts ([#26](https://github.com/deveshrai/Solidcraft-Android-Port/issues/26)) | 0.72.1a: computed in the background, with a progress bar; seen on the emulator ([android-0721a-test.md](android-0721a-test.md)), and on a Samsung foldable with 0.75.0a ([android-0750a-test.md](android-0750a-test.md)) |
| On a phone held upright the crosshair button was half off the screen; sideways, in a sketch, it covered a button of the Sketch panel | 0.71.0a: it takes the first free place around the view bar; seen on the emulator at a phone's size ([android-0710a-test.md](android-0710a-test.md)) |
| On a phone held upright the Sketch panel ran off the screen, with its Finish button | 0.71.0a: upstream's new layout for small windows; seen on the emulator at a phone's size ([android-0710a-test.md](android-0710a-test.md)) |
| A quick tap (under about 0.12 s) on the crosshair button did nothing | 0.71.0a ([android-0710a-test.md](android-0710a-test.md)) |
| Without Android's file picker, Save As couldn't give a file another name ([#25](https://github.com/deveshrai/Solidcraft-Android-Port/issues/25)), and the message saying where the file went looked like an error, in English only | 0.69.2b: a name box, and an ordinary, translated message ([android-0692b-test.md](android-0692b-test.md)) |
| A quick finger drag on a Move arrow turned the view instead of moving the part ([#23](https://github.com/deveshrai/Solidcraft-Android-Port/issues/23)): the arrow only takes a press once the pointer is known to be over it, and a finger's press and first moves came in one frame | 0.69.2a: the press gets a frame of its own ([android-0692a-test.md](android-0692a-test.md)) |
| After a finger's drag on a Move arrow, the next tap made the part jump: the drag wasn't ended when the finger lifted (upstream's code, on a touchscreen) | 0.69.2a |
| Saving failed where Android's file picker (the Files app) is missing or turned off, as in some work profiles ([#24](https://github.com/deveshrai/Solidcraft-Android-Port/issues/24)) | 0.69.2a: saved to Download/SolidCraft, with a message; Open and Import say the picker is missing |
| With a pen in use, a finger's drag during a sketch tool did nothing instead of turning the view | 0.69.2a |
| A STEP file too big for the phone's memory closed the app partway through the import (a 476 MB file on a Honor Magic V5, [#21](https://github.com/deveshrai/Solidcraft-Android-Port/issues/21)); upstream only warns, since a computer can fall back on swap | 0.69.0a: refused before it is read, naming the memory it needs and what the device can spare |
| A finger covered the point it was placing in a sketch tool ([#3](https://github.com/deveshrai/Solidcraft-Android-Port/issues/3)) | 0.69.0a: a lens above the finger shows the spot magnified; slide to aim, lift to place |
| A finger's long press could only open Select Other ([#19](https://github.com/deveshrai/Solidcraft-Android-Port/issues/19)) | 0.69.0a: Preferences › Pen & Touch › A finger's long press: Select Other, Search Commands or the wheel |
| A quick finger tap on a ribbon group's name (Create, Modify…) sometimes didn't open its list, often noticed after the two-finger menu: a tap shorter than the 0.1 s wait of 0.67.1b came as press and release at once, and the name missed the click ([#20](https://github.com/deveshrai/Solidcraft-Android-Port/issues/20)) | 0.68.0b |
| With a finger, Enter on the number pad in a rectangle's width box tried to place the rectangle with no height (a lifted finger leaves no pointer for it) and was refused ("the corners must differ in x and y"); now it moves to the height box, as Tab does ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)) | 0.68.0a |
| A sketch tool's value boxes ran from a finger: a finger going to tap a rectangle's width moved the corner the box rides beside, and the box with it, and the number pad never came up ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)) | 0.67.1c: the boxes stay put under a finger, and a tapped box gets the number pad |
| A two-finger tap in the Rectangle, Circle or Polygon tool could draw a stray shape or corner: real fingers land a moment apart, and the first one's press reached the tool as a press-and-drag ([#17](https://github.com/deveshrai/Solidcraft-Android-Port/issues/17)) | 0.67.1b: a lone finger's press waits 0.1 s for a second finger. Tested on a Galaxy Z Fold |
| A pen's button counted only while the pen touched: a click with the pen above the screen did nothing, a hovering pen highlighted nothing, and the OPPO AI Pen's button, sent as a key, was never seen ([#12](https://github.com/deveshrai/Solidcraft-Android-Port/issues/12)) | 0.64.0a: a hovering pen is the pointer, its button there is the right-click, and F21 and Android's stylus button keys are the pen's button |
| A pen alone couldn't delete: its barrel button never reached the app, so neither the view's menu nor the pen wheel opened ([#12](https://github.com/deveshrai/Solidcraft-Android-Port/issues/12), [#5](https://github.com/deveshrai/Solidcraft-Android-Port/issues/5)) | 0.63.0a: a pen is reported as a pen, and its barrel button right-clicks |
| Back sent the app to the background with Select Other's list still showing (a Galaxy Z Fold, 0.60.0a) | 0.63.0a: Back closes the list |
| Back did nothing on Android 17 until the next touch (a Pixel 9): Android hands Back to the app's back callback there, and the app, idle, saw it only at its next frame | 0.59.0a: Back wakes the app ([android-0590a-test.md](android-0590a-test.md)) |
| Back left the app with About or Messages still open; on Android 16 one press could count twice | 0.59.0a: Back closes any of the app's windows, one per press, and counts a press sent twice once |
| A launch with the screen off could be stopped as not responding on a slow GPU (the emulator's software Vulkan, 0.51.0a), which moved the next launch to OpenGL ES | 0.58.2a compiles the view's shaders beside the window; on 0.59.0a a screen-off launch on software Vulkan drew with no ANR |
| The window stayed black for up to about 15 s at a cold start while the 3D view's shaders compiled (on the Android 14 emulator; slow shader compiles on some GPUs) | 0.58.2a: the shaders compile beside the window, which draws the app at once and the 3D view when they are ready, as upstream's desktop app does ([android-0582a-test.md](android-0582a-test.md)) |
| Swiping the app away, Android closing it in the background or a force-stop was reported at the next start as a crash ("ended without a clean exit between commands", [#11](https://github.com/deveshrai/Solidcraft-Android-Port/issues/11)), and a real crash didn't say its cause | 0.57.0c: Android's record of why the run ended decides ([android-0570c-test.md](android-0570c-test.md)) |
| Back did nothing on Android 12 to 15 (the key never reached the app), so the File page couldn't be closed with it (#11) | 0.57.0c |
| In a sketch, one finger on empty space turned the view, so several lines and points couldn't be box-selected by finger ([#8](https://github.com/deveshrai/Solidcraft-Android-Port/issues/8)) | 0.51.0a: in a sketch one finger draws the selection box; two fingers still pan and pinch, and the view bar's orbit button still turns the view by finger. Tested on the emulator |
| The app closed when a chamfer was previewed (a cone's or a cylinder's edge picked), or now and then elsewhere after using it a while: Rust's std on Android takes a system thread-local key for each of the app's ~150 thread-locals and Android gives a process about 128, shared with the graphics driver, so std aborted ("out of TLS keys"). Adreno phones ran out first | 0.45.0b: the app's thread-locals share one system key (`apps/solidcraft-android/src/tls_keys.rs`). On the Galaxy Z Fold the same taps that crashed 0.45.0a every time (cone, Chamfer, base edge) previewed and applied, and so did a cylinder's top edge, through three folds and unfolds |
| With upstream's touch navigation, a finger on sketch geometry orbited instead of dragging it, and with a dialog open a finger couldn't turn the view | 0.45.0a, the release that adopted it: a finger on what the view drags is the view's, and touch navigation stays on with a dialog open. Tested on a Galaxy Tab |
| The on-screen keyboard came up whenever a window or tool focused a field by itself (Add parameter, a rectangle's dimension boxes), covering the dialog or the sketch: a rectangle's second corner landed on the keyboard ([#6](https://github.com/deveshrai/Solidcraft-Android-Port/issues/6)) | 0.42.0a: the keyboard comes up when you tap a field; a hardware keyboard still types into the focused field at once. Tested on a Galaxy Z Fold |
| Plugins couldn't be installed: Preferences › Plugins said they were for the desktop app, because upstream keeps plugins under `$XDG_DATA_HOME` or `$HOME`, which Android doesn't have | 0.41.0b: the app's own folder; SolidCraft Gears installs and runs on a Galaxy Z Fold ([the test](android-0410a-test.md#5-plugins-on-a-galaxy-z-fold)) |
| Checks between large bodies were slow: interference and clearance between the cassette test's two halves took about 38 s and 35 s on a Galaxy Z Fold | 0.41.0a: about 0.5 s each, the whole checks stage 9 s on the Fold ([android-0410a-test.md](android-0410a-test.md#on-a-galaxy-z-fold)) |
| The port's own gears and helical threads, and their open issues (slow gear-against-gear checks, a sketch on a helical groove's end, threads not stopping at a shoulder, the hard-to-find Helical B-rep option) | Retired in 0.41.0a for upstream's plugins (SolidCraft Gears) and modelled threads |
| In a Samsung DeX window the window's title bar covered the app's own top bar: File, Settings, the tabs and Report a bug couldn't be reached (full screen was fine) | 0.40.0-rc.3b ([android-0400rc3a-test.md](android-0400rc3a-test.md#4-0400-rc3b-settings-in-a-dex-window)) |
| Every launch died 0.2 s in on a Galaxy Z Fold (Adreno 840): upstream 0.40's GPU tessellation shader crashed Qualcomm's compiler | 0.40.0-rc.2a, before release: bodies on the CPU on Adreno ([android-0400rc2a-test.md](android-0400rc2a-test.md#2-a-crash-at-every-launch-on-adreno)) |
| A phone whose graphics couldn't start (a Galaxy A04, [#4](https://github.com/deveshrai/Solidcraft-Android-Port/issues/4)) was aborted at every launch, with no message | 0.30.1a: leaves cleanly, the next launch starts on OpenGL ES, `startup-error.txt` says why ([android-0301a-test.md](android-0301a-test.md#1-a-launch-that-cant-start-its-graphics)) |
| On OpenGL ES the 3D view was empty: upstream 0.30.1's viewport shader doesn't compile there | 0.30.1a, in the port ([why](android-0301a-test.md#2-the-empty-3d-view-on-opengl-es)) |
| Crash reports were kept but never shown, couldn't leave the device, and Report… drafted the issue on upstream's tracker | 0.30.1a: announced, **Save a copy**, the port's tracker |
| The title bar showed upstream's version (v0.25.1), not the port's | 0.27.1a: *v0.27.1a* |
| A helical thread of more than about 85 turns (an M10 longer than about 128 mm) hung or failed ("volume −651"), and measuring a long threaded body gave a wrong volume | 0.27.1a: a 220 mm M10 thread in 0.8 s on a Mac, 1.2 s on a Galaxy Tab ([android-thread-mating.md](https://github.com/deveshrai/Solidcraft-Android-Port/blob/v0.40.0-rc.3b-android/docs/android-thread-mating.md#5-the-test-run)) |
| Clearance and interference between bodies a hair apart (a screw in its bearing bore) ran into minutes, and clearance could report 0 mm | 0.27.1a: such pairs are meshed finer first (551 s → 4 s) |
| A slow agent command (a boolean on a gear) froze the app until Android closed it as not responding; the MCP client saw calls time out and sent them again | 0.24.0b: agent commands compute off the window thread, long calls answer "still running" and wait through `pending`, sessions don't block each other |
| Booleans on gears and helical threads were 2–3× slower than needed (each B-spline surface point summed every control point) | 0.24.0b |
| A gear's flank was a spline through nine points, so a gear had a face for every span (326 faces for 18 teeth) and every boolean on it was slow; a hub joined on a worm wheel hung for over 25 minutes on a tablet | 0.24.0b: a flank is one to three exact Béziers (110 faces for 18 teeth); a join touching a gear's flat face skips the flanks that can't reach it (a gear with bore, keyway and hub: 161 s → 2.5 s) |
| Back with Settings open sent the app to the background instead of closing Settings | 0.24.0a |
| A helical thread tapped into a boss under a hollow shell was refused ("the groove removes … mm³") | 0.24.0a |
| An internal ISO thread with a clearance in too small a hole came out too shallow for its bolt, silently; it now names the drill | 0.24.0a |
| Ribbon menus taller than the screen couldn't be scrolled by touch, so on a foldable's inner screen **Model › Create** stopped at Web and **Gear**, Boss, Lip, Snap Fit, Rest and Frame Member couldn't be reached from it | 0.23.0b |
| Save As kept the tab named "Untitled" instead of the name typed in the picker | 0.23.0a |

## Keeping this page current

On every port release:

1. Set the versions in the opening lines.
2. Move what the release fixed to [Fixed](#fixed), with the release.
3. Add what testing on a device found, with the device and the release, and a work-around.
4. Check the upstream entries against the new upstream release; drop what upstream fixed.
