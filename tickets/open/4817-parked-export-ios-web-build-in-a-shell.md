---
id: "4817"
title: "Parked: Shuyi export ios puts the web build in a native iPhone app: a web view of our own, the game's files inside it, its icons, launch screen and privacy manifest"
type: feature
milestone: "Parked: export targets"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: blocked
blocked_by: ["3332"]
nick_input: none
completed:
---

# 4817 — Shuyi export ios puts the web build in a native iPhone app: a web view of our own, the game's files inside it, its icons, launch screen and privacy manifest

> **Parked**: phones are parked (`docs/decisions.md`, D-2026-11-08.8 and
> D-2026-11-28.29). Nick asked for this ticket to be written, not started.
> Whoever unparks it, on his word, sets `status: todo` and drops `Parked:`
> from the title. Nothing in the release under way waits for it.

> **For 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.7): phones are in this release.

It waits for 3332, after which the new renderer's web build is the default one, so that the shell wraps that build and phones are tested once (D-2026-12-30.8).

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), played with the pointer
   alone on the desktop and the web, which wants to ship on iPhone first
   and Android second. The request is this engine ticket, one of the seven
   that split 3015 (parked): 4817, 4818, 4819, 4820, 4821, 4822 and 4823.
2. **The job:** `shuyi export ios` turns a game that already runs on the
   web into an iPhone app that starts with no network.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** an exporter that wraps `WebExporter`'s package
   in a small native shell. Any game with a web build can use it.
5. **An example from another genre:** a card game or a puzzle game that
   ships on the web and wants the same build on a phone.

**Why a web view and not a native backend.** Read in the code on 2026-12-30:

- miniquad 0.4.11 opens a window on iOS, but its `Pause` and `Resume`
  only set a flag and never reach the event handler
  (`src/native/ios.rs`), so the game would never hear `Suspend` and
  never save. It uses the app delegate alone, with no scene life cycle.
- `crates/sound-out` has no output on phones, and
  `crates/app/src/storage/native.rs` has no folder of theirs.
- ADR-0136's winit backend leaves phones to 3015, and its tickets
  (3325 to 3333) are parked.
- The web build has a window, a renderer, sound, storage and touch today.

A native backend stays possible later, and 4819 and 4820 would serve it too.

Apple's rules this rests on (check them again on the day):

- uploads need Xcode 26 or later and the iOS 26 SDK
  (<https://developer.apple.com/news/upcoming-requirements/>);
- an app built with the SDK after that one must use the scene life cycle,
  or it doesn't launch (Apple's technote TN3187);
- guideline 4.2 refuses a repackaged website
  (<https://developer.apple.com/app-store/review/guidelines/>). So the
  files are inside the app, and 4818, 4819 and 4823 give it a phone's
  saves, layout and notifications. That is a case to make, not a promise
  that Apple accepts it.

## Nick input

None.

## Scope

**In:**
- **An ADR** (the `write-adr` skill): phones run the web build in a shell
  of our own; why not a native backend now; why not a ready-made wrapper
  (an npm toolchain and a dependency for each game); what would change our
  mind (measured speed or battery, or a store's refusal).
- **The shell**, in Swift, in `crates/cli/ios/`: one app, one scene, one
  `WKWebView`, with the scene life cycle and its manifest from the first
  version. No third-party code.
- **Local files only.** A `WKURLSchemeHandler` serves the package from the
  app's bundle, with the right content types. Any other address is
  refused, so the app opens no site.
- **The first step is a proof:** `crates/cli/web/sound.js` needs an
  `AudioWorklet`, which needs a secure context. Check that
  `isSecureContext` is true on the shell's scheme and that sound plays. If
  not, find a local origin where it is, and write which in the ADR, before
  anything else.
- **`IosExporter`** in `crates/cli/src/export/ios.rs`, an `Exporter`
  (`crates/cli/src/export.rs`) with the id `ios`. It builds the web
  package as `WebExporter` does, writes an Xcode project beside it, and on
  macOS runs `xcodebuild` for the simulator or for an unsigned archive.
  On another system it writes the project and says that the build needs
  macOS. It refuses an Xcode older than 26.
- **Identity** from `shuyi.ron`'s `app` part: name, id, version, build
  number, and every icon size from `icon`. A launch screen in one color
  with the icon.
- **The privacy manifest** (`PrivacyInfo.xcprivacy`) declares what the
  shell uses and no more: file timestamps and the system's boot clock,
  each with Apple's reason, if the shell reads them. It says no tracking
  and no data collected. A test compares it with the calls that
  `crates/cli/ios/` makes.
- **Notices:** `NOTICES.txt` ships in the bundle, where the page can read
  it, so a game can show it.
- **Facts:** the build runs with `targets/ios.ron` (`SHUYI_TARGET`, and
  `PROFILES` in `crates/app/src/facts.rs`): touch, a pointer, no keyboard,
  no Quit. The profile's `status` stays `Planned` until 4821.
- **CI:** the engine's example is built and started in a simulator on a
  macOS runner, by hand and on a push to `main` that touches the shell or
  the exporter, never on a pull request.

**Out (do not do):**
- saves outside the web view, suspend, safe areas: 4818;
- signing and uploading: 4821; Android: 4822;
- purchases, ads and accounts;
- a native backend (3015, parked).

**Estimated size:** about 1,500 lines (code 900, tests 350, docs 250).

**Split:** past 1,200 lines, split off the icons, the launch screen and the
privacy manifest into a new ticket.

## Implementation steps

1. Prove the secure context and the sound in a simulator on a macOS runner.
2. Write the ADR.
3. Write the shell, then the exporter around `WebExporter`'s package.
4. Add identity, icons, launch screen, privacy manifest and notices.
5. Add the CI job and `docs/targets/ios.md`.

## Acceptance criteria

- [ ] On a macOS runner, `shuyi export ios` builds the engine's example, and it starts in a simulator with no network.
- [ ] A picture from the simulator matches the web build's frame, by the comparison the `web-render` job uses.
- [ ] In the simulator the page's `isSecureContext` is true, and its audio context runs after the first tap.
- [ ] The built app has a scene manifest and a privacy manifest, and starts when built with the newest SDK on the runner.
- [ ] On Windows and Linux the command writes the project and says what is left.
- [ ] A request for an address outside the bundle is refused.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the project's files from an `app` part; the icon sizes; the Xcode version's check; the scheme's paths and types; the manifest against the calls.
- Integration: the simulator job above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
