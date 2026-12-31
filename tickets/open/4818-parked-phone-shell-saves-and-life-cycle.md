---
id: "4818"
title: "Parked: A phone's shell keeps saves in the app's own files, saves when the player leaves, moves a save in and out as a file, and tells the game its safe area"
type: feature
milestone: "Parked: export targets"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: blocked
blocked_by: ["2794", "3043", "3229", "3231", "3386", "4160", "4817"]
nick_input: none
completed:
---

# 4818 — A phone's shell keeps saves in the app's own files, saves when the player leaves, moves a save in and out as a file, and tells the game its safe area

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
2. **The job:** a player who leaves the app at any moment finds their
   progress when they come back, and can bring a save from a computer.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a bridge between the web build's plugins and the
   shell, for what a web view does badly on a phone: lasting storage, the
   app's life cycle, and the screen's safe area.
5. **An example from another genre:** a farming game played in short
   sittings and closed by a phone call.

What exists (read 2026-12-30): the web build saves in `localStorage`
through `crates/cli/web/storage.js`, whose writes are synchronous. A web
view's storage belongs to the system, and developers report it lost
(<https://developer.apple.com/forums/thread/742037>). The platform has
`offer_file` and `ask_for_file` (`crates/platform/src/platform.rs`), which
the web build answers with a download and a file input
(`crates/cli/web/player-files.js`). A web view needs the shell's help for a
download.

What the blockers give: 3043 the web build's `Suspend` when hidden, 4160
the save on every screen when the game stops, 3386 the time missed while
suspended, 2794 the time away when a save loads, 3231 `WindowFacts::safe`,
3229 the textures back after the graphics context is lost.

## Nick input

None.

## Scope

**In:**
- **`crates/cli/web/host.js`**, a plugin of our own, idle in a browser. In
  a shell it talks to the native side in one small, versioned set of
  messages, the same for iOS and Android (4822), written down in
  `docs/platform-backends.md`.
- **Saves in the app's files.** The shell reads every stored key and hands
  them over before the page starts, so `storage.js`'s calls stay
  synchronous. A write goes to memory and to the shell, which writes a
  temporary file, flushes and renames it, and keeps the last good copy, as
  3045 (done) does on the desktop. A write that fails later is logged and
  tried again at the next save. In a shell `localStorage` holds no save.
- **Leaving.** When the app stops being active, the shell sends the page's
  suspend before the system freezes it, asks the system for time to
  finish, and waits until the writes are on the disk.
- **Coming back.** The game gets `Resume` and the time missed. If the system
  ended the page's process, the shell loads the page again, the save loads,
  and the time away is computed from it. A clock set back gives 0.
- **A save as a file.** `offer_file` opens the system's share sheet, and
  `ask_for_file` its file picker, so a save bundle (2138, done) goes out,
  and one from the desktop build comes in, checked as on the desktop.
- **Safe area.** The shell sends its insets at the start and at each change,
  and the web backend fills `WindowFacts::safe` from them.
- **The system's keyboard** opens while the frame says that a text box takes
  typing (`Frame::typing`).
- **Sound** stops when the app leaves or a call takes the audio, and comes
  back after.

**Out (do not do):**
- keeping saves in step between devices (2607, parked);
- notifications and haptics: 4823;
- on-screen pads and sticks (2407, parked).

**Estimated size:** about 1,400 lines (code 800, tests 450, docs 150).

**Split:** past 1,100 lines, split off the save as a file and the system's
keyboard into a new ticket.

## Implementation steps

1. Write the messages and `host.js`, with a fake shell in the browser tests.
2. Saves: the first load, writes, errors, the kept copy.
3. Leaving, coming back, and a page whose process ended.
4. The share sheet and the picker; the safe area; the keyboard; the sound.

## Acceptance criteria

- [ ] In a simulator, a value saved on leaving is there after the app is ended by force and started again.
- [ ] The same holds after the web view's own storage is cleared.
- [ ] After the page's process is ended, the game is back at its last save, with the time away counted once.
- [ ] A save bundle from a desktop build loads in the app, and one from the app loads on the desktop.
- [ ] A write cut short leaves the last good save readable.
- [ ] In a browser the web build behaves as before, and `host.js` sends nothing.
- [ ] With insets given, `WindowFacts::safe` is the window less the insets.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: reading and writing the messages, an unknown version, insets to a rectangle.
- Browser: `host.js` against a fake shell: the first load, a write, a failed write, suspend, a file out and in.
- Integration: the simulator cases above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
