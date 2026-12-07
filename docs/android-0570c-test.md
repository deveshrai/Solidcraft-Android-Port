# Testing the Android port 0.57.0c

0.57.0c is 0.57.0a (upstream SolidCraft 0.57.0) with two fixes for
[#11](https://github.com/deveshrai/Solidcraft-Android-Port/issues/11), reported on a Galaxy Tab A7
(SM-T505, Android 12, Adreno 610). 0.57.0b is the DeX test build for #9 and #10 only, so this is c.

- [1. The checks](#1-the-checks)
- [2. Crash reports](#2-crash-reports)
- [3. Back](#3-back)
- [4. Found](#4-found)
- [5. Not tested](#5-not-tested)

## 1. The checks

`scripts/android-sync.sh --check-only`: fmt, clippy for Android and the desktop, the browser build,
layers, assets, touchpoints, markers and every area's tests, including the four new tests in
`exit_reasons.rs`. Both APKs built with `scripts/android-release.sh --revision c` (version code
570003).

## 2. Crash reports

A run that left its crash journal behind was reported at the next start as "ended without a clean
exit between commands", even when Android had closed it on purpose. Before reading the journals,
the app now asks Android why each earlier run ended (`ApplicationExitInfo`, Android 11 and later) and
matches it to the journal by process id.

On the Android 14 emulator, each case started the app, ended it, and started it again:

| How the run ended | Android's reason | The next start |
|---|---|---|
| `am force-stop` | user requested | no report; the log says "closed by the user (swiped away or from Settings); not a crash" |
| Killed in the background (`am kill`) | user requested | no report |
| A Java exception (`am crash`) | crash | reported as "Java exception" |
| `kill -SEGV` | native crash, signal 11 | reported as "SIGSEGV" |

A run Android has no record of (Android 10 and older, or a record it has dropped) is reported as
before.

## 3. Back

In #11's first screenshot the File page couldn't be closed with Back. Back did nothing at all:
before Android 16, Back is a key, and the app's window takes keys before the activity's Back
handling sees them. The window then dropped it as an unknown key. The port now takes that key as
Back.

On the Android 14 emulator, with `adb shell input keyevent 4` (Back):

| On screen | Before | 0.57.0c |
|---|---|---|
| The start page (the house icon) | stays | closes |
| The File menu | stays | closes |
| Nothing open | the app stays | the app goes to the background, as Home does |

Android 16 and later take Back through the activity's back callback; that path is
unchanged.

## 4. Found

- The emulator's window is black for about 10 s at a cold start while the GPU tessellation shaders
  compile ([android-known-issues.md](android-known-issues.md)). The port doesn't use GPU
  tessellation on Adreno, and the reporter says 0.57.0a fixed the black screen they saw on return
  from another app.

## 5. Not tested

- An Android 12 device: the emulator runs Android 14, which takes Back the same way (as a key,
  without the predictive-back opt-in).
- An Adreno GPU, or a run Android closed for low memory (the same path as a force-stop, with a
  different reason).
