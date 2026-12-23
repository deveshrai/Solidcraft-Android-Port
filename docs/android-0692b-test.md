# 0.69.2b on the Android emulator

What 0.69.2b changes and how it was tested: a name box for saving where Android's file picker is
missing or turned off ([#25](https://github.com/deveshrai/Solidcraft-Android-Port/issues/25)).
Upstream is 0.69.2, as in [0.69.2a](android-0692a-test.md).

## What changed

In 0.69.2a a save without the picker went straight to `Download/SolidCraft` under the design's own
name. Now the activity answers the app's request with "ask for a name", and the app shows its own
box (`crates/ui-egui/src/save_name.rs`). While a picker is awaited the app takes no input, so the box
is drawn after the app's UI, where input works again. It sits at the top of the screen: the first
build had it in the middle, where the on-screen keyboard covered its buttons.

The messages come from the app's catalog instead of the activity, so they are translated, and the
one that says where the file went is no longer marked as an error.

## Tests

`cargo test -p solidcraft-ui-egui --lib save_name::`: Enter saves under the offered name; a typed name
is the file's name and keeps the extension; an empty name saves nothing; Escape cancels; the box
stays in the top 200 points; the message is translated and not an error.

## On the emulator

The Android emulator (the `solidcraft` AVD, API 36, 2560×1600); no real device, and no work profile:
the missing picker was made by turning the Files app off.

- **First save** of a new design: the name typed is the file's name. With the on-screen keyboard up,
  its Enter key saved (tried on the first build), and so did the Save button.
- **Save As** under a new name; under a name already there, Android numbered the new file.
- **Save** afterwards wrote to the same file without asking (first build).
- **STEP export**: the box offers the design's name and keeps `.step`.
- **An empty name**: Save is greyed out and Enter does nothing.
- **Cancel and Back** close only the box and write nothing; a tool open behind it stays open.
- **Open** says the picker is missing.
- **After a restart** the saved design is in Open Recent, when the app was left with Home first. A
  design saved seconds before the app was killed in the foreground wasn't in the list; its file was
  there.
- **In Russian, and on a phone-sized screen held sideways** (2400×1080 at 420 dpi): the box, the
  keyboard and both messages.
- **Files app on**: Save As opens Android's picker and saves, as before.

![The name box with the on-screen keyboard up](screenshots/android/name-box-0692b.jpg)

The same in Russian on a phone-sized screen:
![The name box in Russian on a phone-sized screen](screenshots/android/name-box-phone-ru-0692b.jpg)
