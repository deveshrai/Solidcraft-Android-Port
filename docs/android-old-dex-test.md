# Old DeX testing (branch `old-dex-testing`)

This branch is for finding the mouse offset in Samsung DeX windows on older devices
([#9](https://github.com/deveshrai/Solidcraft-Android-Port/issues/9),
[#10](https://github.com/deveshrai/Solidcraft-Android-Port/issues/10)). It is never merged into
`main` or released; a fix that comes out of it goes to `main` as its own change.

- [What the test build does](#what-the-test-build-does)
- [Building it](#building-it)
- [An Android 14 emulator with desktop windows](#an-android-14-emulator-with-desktop-windows)
- [Testing on a device](#testing-on-a-device)
- [What we know](#what-we-know)

## What the test build does

The pointer was reported off in a DeX window on a Galaxy Tab S7+ (Android 14 at most), and lined
up maximized, where there is no title bar. So the test build (`apps/solidcraft-android/src/dex_test.rs`):

- moves the pointer's input (mouse and touch positions) down by the title bar's height in Samsung
  DeX on Android 14 (API 34) and earlier, with a title bar; elsewhere it doesn't move;
- shows a panel in any window with a title bar: the API level, whether it is DeX, the title bar's
  height, and **Down**, **Not** and **Up** to move the input by the title bar;
- draws a red cross where the app thinks the pointer is;
- writes each choice to the log (`adb logcat -s SolidCraft | grep "dex test"`).

DeX is told by Samsung's own setting (`semDesktopModeEnabled`), which One UI 8 and later leave
off because their DeX runs on Android's own desktop windows; there, a window of its own on a
Samsung device counts. The panel says which it was.

## Building it

```sh
git checkout old-dex-testing
scripts/android-release.sh --revision b --dry-run      # builds, publishes nothing
cp target/android-release/SolidCraft-0.57.0b-android-arm64.apk SolidCraft-0.57.0b-test-android-arm64.apk
```

Its version code is the next release's (0.57.0b), so the real 0.57.0b installs over it, and
going back to 0.57.0a needs an uninstall.

## An Android 14 emulator with desktop windows

An AVD with Android 14's freeform windows, whose title bar is drawn inside the app's window as
old DeX's is:

```sh
SDK=~/Library/Android/sdk
$SDK/cmdline-tools/latest/bin/sdkmanager "system-images;android-34;google_apis;arm64-v8a"
echo no | $SDK/cmdline-tools/latest/bin/avdmanager create avd -n solidcraft_api34_desktop \
    -k "system-images;android-34;google_apis;arm64-v8a" -d pixel_tablet
$SDK/emulator/emulator -avd solidcraft_api34_desktop -gpu host -no-snapshot-save -no-audio &
adb shell settings put global enable_freeform_support 1
adb shell settings put global force_resizable_activities 1
adb reboot
adb install -r SolidCraft-0.57.0b-test-android-arm64.apk
adb shell am start --windowingMode 5 -n io.solidcraft.android/.SolidCraftActivity
```

`-gpu host` matters: without it the app falls back to OpenGL ES, which fails to make its window
surface there. `adb shell input mouse tap` only hovers; for a click, use the emulator console:
`adb emu event mouse X Y 0 1` then `adb emu event mouse X Y 0 0`.

## Testing on a device

On a Samsung device in DeX, with a mouse, in a window that isn't maximized:

1. Move the pointer over the view. If the red cross isn't on the pointer's tip, choose **Down**,
   **Not** or **Up** on the panel until it is (a click lands where the cross is).
2. Report the device, its One UI version, what the panel's second line says, and which choice put
   the cross on the tip.

## What we know

No emulator runs Samsung DeX: Samsung's own testing guide uses a stock emulator with freeform
windows at 160 dpi, as here. Real older DeX means a tester's device, or a device in Samsung's
Remote Test Lab (a Samsung account; whether it has older tablets with DeX isn't known).

| Device | Android | Window | Offset | Choice that lines up |
|---|---|---|---|---|
| Galaxy Tab S12, DeX on its screen | 17 | DeX | none (0.53.0a) | Not |
| Galaxy Z Fold, DeX on a TV | 17 | DeX | none (0.53.0a, 0.57.0a; cross within 0.7 px) | Not |
| Pixel Tablet emulator | 14 | freeform, 84 px title bar | none (0.57.0a, button edges within egui's hit margin) | Not |
| Pixel Tablet emulator at DeX's desktop size (`wm size 1920x1080`, `wm density 160`) | 14 | freeform, about 42 px title bar | none (0.57.0b-test without DeX: File lights 2 to 3 px past each drawn edge, evenly) | Not |
| Pixel Tablet emulator, 0.57.0b-test choices | 14 | freeform, 84 px title bar | Down, Not and Up each move clicks by 84 px (Down: Close answered a click 84 px above it) | (test of the shift) |
| Galaxy Tab S7+ (#10) | 14 at most | DeX | reported | not yet tested |
