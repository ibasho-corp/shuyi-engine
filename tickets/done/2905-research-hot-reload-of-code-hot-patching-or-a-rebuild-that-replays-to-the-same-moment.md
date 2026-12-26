---
id: "2905"
title: "Research: hot reload of a game's code: patching the running binary, or a rebuild that restarts and replays to the same moment"
type: research
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2220", "2518", "2519"]
nick_input: none
completed: 2026-11-30
---

# 2905 — Research: hot reload of code

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): "hot reload",
as on Bevy's homepage. Bevy's homepage promises it for assets, which
2220 does. Developers also want it for code: change a rule, see it in
the running game. Bevy now has experimental code hot patching through
`subsecond` (from Dioxus).

Shuyi has something most engines don't: the whole game is
deterministic (ADR-0002), and a session record (2518) holds every input
that reaches it at the platform boundary, which debug builds write
(2519). So a rebuild can restart the game and replay the session's
inputs to the moment the developer was at, with the new code. That may
be good enough, works on every platform the game builds for, and needs
no unsafe patching.

2357 builds the replay to a frame and the hand-over to the device that
this needs, for going back in the debug view.

This ticket compares the ways and writes the ADR and tickets.

## Nick input

None. This is technical.

## Scope

**In:**
- **The options**, each tried on Hello, Grid and the tutorial's game
  (2803, `site/tutorial/10-ship`):
  1. **Rebuild and replay:** `shuyi run --watch-code` rebuilds on a
     change to `src/`, starts the new binary, and replays the session
     record so far (2518's `SessionRecord`, which the debug build
     writes, 2519) through 2518's `session::Playback` from the game's
     real `Start`. The replay to a frame and the hand-over to the
     device are 2357's: `App`'s rewind, a headless replay checked by
     hash, then the swap with the clock restarted, sound restarted and
     held input forgotten. If 2357 is done, the prototype reuses them.
     If not, the ADR says to reuse them rather than build a second
     replay. Measure: time from save to the same frame; what happens
     when the new code makes the record diverge (`Playback` stops at
     the first frame whose hash differs: say so). **From 2009
     (done):** measure with the setup the template has from it (no
     debug info in `dev`, Rust's own linker; no `dynamic` feature, which
     made no rebuild faster, ADR-0049), and `cargo xtask compile-times`
     for the rebuild it waits on. **From 3414:** the MCP session
     records a fingerprint of the game's code at `start` and marks a
     later answer `stale: true` with a limit when it changes. Say
     whether option 1 also serves the MCP session (rebuild the host and
     replay the session's steps headless when an answer would be
     stale), and if kept, write that ticket.
  2. **Hot patching with `subsecond`:** license (check on the day),
     what it needs (its CLI, a nightly or stable toolchain), whether it
     works on Windows with the GNU toolchain (`AGENTS.md`,
     *Environment*), on the web build, and with our `no_std` crates.
  3. **A dylib of the game's rules** reloaded at run time (as
     `hot-lib-reloader` does): what state survives, and whether the
     GNU toolchain links it.
  4. **Scripts** (2101): rules in the script runtime could reload as
     assets with 2220 and need no rebuild at all. 2145 builds that: a
     script `AssetKind` and `Format` in `shuyi-script`, and a
     `HotScript` that recompiles after each reload. Say where it
     covers the need. **Either order with 2145:** if 2145 is done,
     option 4 measures its `HotScript` reload (time from save to the
     new rule, on Hello, Grid or 2102's example) and writes no new
     ticket for scripts; if not, option 4 answers from 2145's text,
     and the ADR names 2145 as the ticket for script reload instead of
     writing one.
- For each: what the developer does, the time to see a change, what
  breaks it, the platforms, and the cost in our code.
- **Either order with 2528:** `shuyi web --serve` rebuilds the web
  build on a change and reloads the page, and the game starts over
  (2528's Out leaves keeping its state to this ticket). Say whether
  option 1 works there: the page keeps no record between loads
  (2519's web records are a download), so what would hold the inputs
  across the reload, and the time to the same frame. If 2528 is done,
  prototype it on `--serve`. If not, answer it from 2528's text, and
  the ticket this research writes for the web is blocked by 2528.
- **Writes:** an ADR with the choice (more than one may be kept: replay
  as the default, patching as an option), `docs/research/2905-code-reload.md`
  with the numbers, and the tickets that build it.

- **From 2916 (done):** the code pad is a Codespace of the book's
  project (2837), where the reader rebuilds the step's web build
  ([ADR-0126](../../docs/adr/0126-the-code-pad-a-codespace-of-the-book-not-a-build-server.md),
  `docs/research/2916-code-pad.md`, *4. The reader's own machine*: a
  `dev` rebuild of step 2 takes 1.3 s). Say in this ticket's report
  whether the chosen reload changes that recommendation, and what a
  reader in that Codespace would see after a rebuild.
- **From 2269 (done):** a game on the short path under `run --watch`
  reloads its own part (a map, dialogue) by starting over at its first
  screen on the same context (`Ctx::restart`, `BasicReload`,
  [ADR-0164](../../docs/adr/0164-the-short-path-reloads-its-own-files-and-restarts-on-a-new-own-part.md)),
  so the player loses their place in the stage. Say in this ticket's
  report whether the rebuild-and-replay keeps that place for a data
  reload too (replay the session to the same moment on the new own
  part), and what it would take.

**Out (do not do):**
- building it beyond the prototypes the measurements need.

## Implementation steps

1. Read 2518's `SessionRecord` and `Playback`, 2519's debug-build
   records, and 2357's rewind if it is done. Prototype option 1 in a
   branch on them, measuring it.
2. Try options 2 and 3 on Hello, Grid on Windows GNU and Linux.
3. Write the notes, the ADR and the tickets.

## Acceptance criteria

- [x] Each option has its numbers and limits in
      `docs/research/2905-code-reload.md`.
- [x] The ADR names the choice, and its tickets are in `tickets/open/`.
- [x] All gates in the `run-gates` skill pass (locally `gates --fast`
      and the link, docs-map and ticket checks; CI runs the rest).

## Tests required

- None beyond the prototypes'; the tickets it writes carry the tests.

## Completion notes

**What was done.** The four ways were tried and measured on Nick's
machine (Windows GNU, 24 cores) and on Linux (Ubuntu 24.04 in WSL 2),
`docs/research/2905-code-reload.md`. The choice is
[ADR-0177](../../docs/adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md):
code reload is a rebuild that replays the session to the same moment,
on 2357's replay and hand-over, with a second way of playing a record
that plays on past the first difference; scripts reload as files
(2145); no hot patching and no reloaded dylib.

- **1. Rebuild and replay:** on a game from the template, a rebuild of
  about 4 s (`compile-times`: 4.01 s median), a start of 0.3–1 s, and a
  replay of 6.8 s for ten minutes of play in `dev` (37,802 frames; 1.9–
  2.2 s with the game's crates at `opt-level = 1`; 0.7–1.4 s in
  `release`). A code change keeps the record's stamp. A changed rule
  made the checked replay stop at frame 318 of 37,802: `Playback` stops
  at the first frame whose hash differs, so the reload needs the
  play-on way (ADR-0177 §2).
- **2. `subsecond`:** MIT OR Apache-2.0; needs `dx` (4–4.5 min to
  install) and `dioxus-devtools` (94 crates in a small program). On
  Windows GNU `dx` 0.7.11 and 0.8.0-alpha.4 pass MSVC's `/SUBSYSTEM:`,
  `/ENTRY:` and `/OUT:` to MinGW's `gcc`: nothing links. On Linux a
  change showed 0.42–0.91 s after the save. No web build of ours (it
  needs `wasm-bindgen`), the tip crate only, and a changed struct's
  layout crashes it.
- **3. A dylib of the rules** (`hot-lib-reloader`, MIT): links and
  reloads on Windows GNU (1.3–2.0 s from a save) and Linux (1.0–1.2 s),
  but a game's screens, rules and modules are trait objects whose
  vtables would be in the library, and there is no web build of it.
- **4. Scripts:** 2145 isn't done, so answered from its text, and the
  ADR names 2145 as the ticket for script reload; no new ticket.
- **The web** (2528 isn't done, so answered from its text): the page's
  `sessionStorage` holds the record across the reload (0.5 MB for ten
  minutes, about 3 MB for a whole record); the time to the same frame is
  2916's 1.3 s web rebuild plus a wasm replay this research couldn't
  measure. 3725 builds and measures it, blocked by 2528.
- **The MCP session (3414):** option 1 serves it; kept as 3726 (`start`
  with `replay: true`).
- **The code pad (2916):** the choice doesn't change ADR-0126's
  recommendation. A Codespace has no window, so a reader there uses the
  web build: once 3725 is built, a rebuild reloads the page at the
  moment they were at, replayed to it, instead of the step's first
  screen; until then it starts over.
- **A data reload (2269):** the rebuild and replay keeps the player's
  place there too, with no rebuild: build the game again with the new
  files, play the session on to the current frame, swap. It takes 2357's
  replay and swap, 3724's play-on way, and `BasicReload` asking for it in
  place of `Ctx::restart`; kept as 3281.

**Deviations.**

- The notes are `docs/research/2905-code-reload.md`, not
  `docs/research/code-reload.md`: every research page is named for its
  ticket. The ticket's *Writes* line and criterion say so now.
- 2357 isn't done, so no `--watch-code` branch was built: option 1 was
  prototyped as its parts, with throwaway tests (a 10-minute record made
  with `Harness::start_recording`, replayed with `Harness::from_session`)
  and `cargo shuyi run --session` on the template's game and Hello,
  Grid. The ADR says to reuse 2357's replay rather than build a second.
- Options 2 and 3 were tried on small programs of their own, not on
  Hello, Grid: the toolchain was the first question, and a game's code
  being trait objects (which neither tool can reload) settles the rest
  without a port.
- The ticket said the template links with "Rust's own linker": on
  Windows GNU it links with MSYS2's `gcc`, since `rust-lld` can't read
  the GNU import libraries there (ADR-0049); `rust-lld` is Linux's.
- Linux ran in WSL with gcc 13 and OpenSSL's headers unpacked into the
  user's folder (no root); Docker wasn't running.
- Other sessions loaded the machine (112 `cargo` processes, CPU at
  85 %): rebuilds swung from 3.7 s to 51 s. The rebuild figure is
  `compile-times`' quieter run, and every other figure is a range.
- The ticket was 40 days old: its names were checked against `main`
  (`SessionRecord`, `Playback`, `Stamps`, `Harness::from_session`,
  `run --session`, `BasicReload`, `Ctx::restart`); 2009, 2269, 2916, 2518,
  2519 and 2220 are done as it says, and 2357, 2145, 2528 and 3414 are
  open.

**Settled elsewhere.** 2145's clause on 2905 now holds what ADR-0177
says (it times its own reload); 2357 notes the play-on way and
`Rewind::Here` it must leave room for; 2528's and 3414's **Out** name
3725 and 3726; 3414 and 3724 share one fingerprint (`crates/cli/src/fingerprint.rs`,
a clause on both); 3415, `docs/research/2916-code-pad.md` and
`docs/ROADMAP.md` name the new tickets.

Follow-ups: 3724, 3725, 3726, 3281

No break: no code changed. Nick input: none.
