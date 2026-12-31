---
id: "4822"
title: "Parked: Shuyi export android puts the web build in a native Android app, signed and ready for Google Play"
type: feature
milestone: "Parked: export targets"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: blocked
blocked_by: ["4817", "4818"]
nick_input: setup
completed:
---

# 4822 — Shuyi export android puts the web build in a native Android app, signed and ready for Google Play

> **Parked**: phones are parked (`docs/decisions.md`, D-2026-11-08.8 and
> D-2026-11-28.29). Nick asked for this ticket to be written, not started.
> Whoever unparks it, on his word, sets `status: todo` and drops `Parked:`
> from the title. Nothing in the release under way waits for it.

> **For 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.7): phones are in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), played with the pointer
   alone on the desktop and the web, which wants to ship on iPhone first
   and Android second. The request is this engine ticket, one of the seven
   that split 3015 (parked): 4817, 4818, 4819, 4820, 4821, 4822 and 4823.
2. **The job:** the game that ships on iPhone ships on Android from the same
   web build, with the same saves and life cycle.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 4817's exporter and 4818's messages, with an
   Android `WebView` on the other side.
5. **An example from another genre:** any game with a web build.

What Google Play asks, read on 2026-12-30 (check it again on the day):

- a new app targets Android 16, API level 36, or later
  (<https://developer.android.com/google/play/requirements/target-sdk>);
- native libraries work with memory pages of 16 KB
  (<https://developer.android.com/guide/practices/page-sizes>) and have a
  64-bit version;
- a personal developer account made after 2023-11-13 runs a closed test with
  12 testers for 14 days before its app may go public
  (<https://support.google.com/googleplay/android-developer/answer/14151465>).

Unlike the iPhone's, this package builds on Windows and Linux.

## Nick input

**Setup** (Nick, or any game's developer, each on their own account):

1. Open a Google Play developer account (a fee paid once; read the price that
   day), and make the app's record.
2. Make an upload key with the command the docs page gives, and keep a copy
   outside the repository.
3. Put the key and its passwords in the game repository's secrets, under the
   names the docs page gives.
4. With a personal account: find 12 testers, and allow for the 14 days.

## Scope

**In:**
- **The shell** in `crates/cli/android/`: one activity, one `WebView`. It
  serves the package from the app's assets on a local, secure origin, and
  refuses any other address. It has no native library of its own.
- **`AndroidExporter`** in `crates/cli/src/export/android.rs`, an `Exporter`
  with the id `android`: an APK to try, and an AAB for the store with
  `--sign`. The Android tools' versions are pinned, and a missing tool is
  named with how to get it. Every library used has its license checked and
  its notices shipped.
- **What Google asks:** API level 36 as the target. The export reads its
  package back, and refuses a library with no 64-bit version or not aligned
  for 16 KB pages, wherever it came from.
- **The id:** Android allows no `-` in an id. The exporter writes `_`, and
  `check --target android` warns that it did.
- **4818's messages on Android:** saves in the app's files, `Suspend` before
  the activity stops, the page loaded again after its process ends, a save as
  a file through the system's picker, the safe area, the keyboard.
- **The back button and gesture** are the engine's back action, so a screen
  closes as it does with a keyboard. On the first screen it leaves the app,
  after the save. It uses the system's current way to hear Back.
- **Turning the phone, folding it and split screen** resize the page and don't
  restart the game.
- **CI:** the APK is built on Linux and started in an emulator, by hand and on
  a push to `main` that touches the shell or the exporter.

**Out (do not do):**
- a public release, the store's text and pictures;
- other Android stores, televisions, watches and cars;
- notifications and haptics: 4823.

**Estimated size:** about 1,400 lines (code 850, tests 350, docs 200).

**Split:** past 1,100 lines, split off the signed AAB and the package's checks
into a new ticket.

## Implementation steps

1. Prove the secure origin and the sound in an emulator.
2. The shell and 4818's messages; then Back.
3. The exporter, its checks and the signature.
4. The CI job and `docs/targets/android.md`.

## Acceptance criteria

- [ ] `shuyi export android` builds the example on Windows and on Linux, and it starts in an emulator with no network, with sound.
- [ ] A save is there after the app is ended by force, and after its web storage is cleared.
- [ ] Back closes the top screen, and on the first one leaves the app with the game saved.
- [ ] The package targets API level 36. A library with a 32-bit version alone, or aligned for 4 KB pages, is refused by name.
- [ ] Turning the emulator keeps the game's state.
- [ ] No secret's value is in the log of a signed build.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the id's mapping; a library's alignment and architecture from its header; the credentials.
- Integration: the emulator job above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
