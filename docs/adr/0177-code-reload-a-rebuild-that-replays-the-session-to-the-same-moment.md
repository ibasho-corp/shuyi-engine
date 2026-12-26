# ADR-0177: Code reload is a rebuild that replays the session to the same moment, playing on past the first difference; scripts reload as files; no hot patching

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 2905 (this research); 2357 (the replay and the
  hand-over it builds on); 3724 (the desktop), 3725 (the web), 3726 (the
  MCP session), 3281 (a data reload that keeps the place); 2145 (scripts);
  2528 (`web --serve`), 3414 (the MCP session's staleness)
- **Governs:** `crates/platform/src/session.rs`,
  `crates/platform/src/app.rs`, `crates/app/src/lib.rs`

## Context

Nick asked for "hot reload" as on Bevy's homepage (`docs/decisions.md`,
2026-10-20). Assets reload already (ADR-0071). Code doesn't: a developer
who changes a rule or a screen restarts the game and plays back to where
they were.

Ticket 2905 measured four ways on Nick's machine (Windows GNU) and on
Linux, `docs/research/2905-code-reload.md`:

1. **Rebuild and replay.** The game is deterministic (ADR-0002), and a
   debug build records every input at the platform boundary (ADR-0072,
   ADR-0074). A rebuild starts the new program and replays the record.
   On a game from the template: a rebuild of about 4 s, a start of
   0.3–1 s, and a replay of about 0.7 s a minute of play in `dev` (6.8 s
   for ten minutes; 1.9–2.2 s with the game's crates at `opt-level = 1`;
   0.7–1.4 s in `release`). A code change keeps the record's stamp, so it
   replays checked. But a changed rule plays differently, and `Playback`
   stops at the first frame whose hash differs: reversing one pick of
   the template's wanderer stopped a 10-minute record at frame 318 of
   37,802.
2. **Hot patching with `subsecond`** (MIT OR Apache-2.0). On Linux a
   change showed 0.4–0.9 s after the save. On Windows GNU `dx` 0.7.11
   and 0.8.0-alpha.4 pass MSVC's linker flags (`/SUBSYSTEM:`, `/ENTRY:`,
   `/OUT:`) to MinGW's `gcc`, and no build links. It patches the crate
   with `main.rs` only (its docs), crashes on a changed struct's layout,
   needs `dx` and `dioxus-devtools` (94 crates in a small program), and
   patches a web build only through `dx`'s pipeline and `wasm-bindgen`,
   which ours doesn't use.
3. **A dylib of the rules** (`hot-lib-reloader`, MIT). It links and
   reloads on Windows GNU (1.3–2.0 s from a save) and Linux (1.0–1.2 s),
   and the host's state lives on. But a Shuyi game's code is trait
   objects (screens, `TurnRules` impls, modules) whose vtables would be
   in the library, a changed layout is undefined behaviour, and there is
   no web or Playdate build of it.
4. **Scripts** (2101, ADR-0093). A rule written as a script is a file,
   and 2145 makes it reload through 2220's registry with no rebuild.

Ways 2 and 3 also keep the state the old code made, and go on from a
state the new code may never make: the run is no longer one program's,
and its record no longer replays.

## Decision

1. **The engine's code reload is a rebuild that replays the session to
   the same moment**, on every target that runs `App::frame`. It uses
   2357's replay and hand-over (`App`'s rewind: a headless replay through
   2518's `session::Playback` from the game's real `Start`, then the swap
   with the clock restarted, the sound restarted and held input
   forgotten). Nothing builds a second replay.
2. **A replay after a change plays on.** `shuyi_platform::session` gains
   a second way of playing a record beside the checked one: every frame's
   input played as recorded to the target, the first frame whose hash
   differs noted (its number, both hashes), and no stop. The checked way
   stays the default and stays what 2357's rewind, `replay` and `run
   --session` use: there a difference is a bug. After a reload, the
   first difference is a fact the developer is told ("the new code first
   played differently at frame 318, 5.3 s in"), never a failure.
3. **The desktop: `shuyi run --watch-code`** (3724). It runs the game's
   window program from a copy in a folder of the watcher's own (not the
   MCP host's shared `.shuyi-running/`, ADR-0115), so cargo relinks while
   the game is on the screen, and lays
   the files' folder over it as `run --watch` does. On a change to the
   game's Rust or manifests it builds; a failed build prints its errors
   and the game plays on. After a good build it asks the running game for
   its record, which the game writes and then quits, and starts the new
   program from that record, which plays it on to its last frame and
   hands over to the window. The developer is told the time it took and
   the first difference.
4. **The web** (3725, after 2528's `web --serve`). The page's dev script
   asks the game for its record before it reloads the page, and keeps it
   in the tab's `sessionStorage`; after the reload, the shell hands it to
   the game before its load, and the game plays it on and goes on.
5. **The MCP session** (3726, after 3414 and 2357). When an answer would
   be stale, `start` with `replay: true` rebuilds the host, starts the
   game as the session did, plays the session's steps on the new build,
   and answers where the scene first differs.
6. **A data reload keeps the place** (3281). Where `BasicReload` now
   starts the game over at its first screen on a new own part (ADR-0164
   §3), it builds the game again from its start with the new files and
   plays the session on to the current frame, with no rebuild. ADR-0164
   §3 stands until 3281 lands and amends it.
7. **Scripts reload as files.** A rule a game writes as a script reloads
   through 2145's `HotScript`, with no rebuild and no replay; 2145 is its
   ticket, as written.
8. **No hot patching and no reloaded library** in the engine or the
   template: no `subsecond`, no `dioxus-devtools`, no dylib of a game's
   rules. A developer may still use either on their own game.

## Consequences

- Code reload works on Nick's machine, on every desktop, and on the web
  once 3725 is built, with no unsafe code and no new dependency.
- The game stays one program's: the run after a reload is the run the
  new code makes from the same inputs, and its record replays.
- It is slower than patching: about 5–6 s after a minute of play and
  11–12 s after ten minutes, against 0.4–0.9 s for `subsecond` on Linux.
  The replay grows with the session; 2357's measure writes the ticket for
  keyframes if a 10-minute replay passes a second, and that ticket
  shortens this one as much.
- After a change that plays differently, the game is wherever the
  recorded input takes it under the new rules, which may not be where the
  developer was. The first difference says where they parted.
- `run --watch-code` needs a debug build that records (ADR-0074), and
  the game must quit when asked; a game that hangs is stopped after a
  timeout, and its record is lost.

## Alternatives considered

- **Hot patching with `subsecond`, as an option beside the replay** —
  it doesn't link with Windows GNU, the toolchain of Nick's machine and
  the one the engine is developed on, so the option couldn't be used or
  tested there; it brings 94 crates and an installed CLI, patches only
  one crate, can't patch our web build, and leaves state the new code
  didn't make. Worth another look only if `dx` links on Windows GNU and
  patches a workspace's crates; nothing in the engine waits on that.
- **A dylib of the game's rules** — it would ask every game to put its
  rules behind free functions of a fixed shape, keep trait objects of the
  old library alive or crash, and has no web or Playdate build.
- **The checked replay alone** — it stops at the first difference, and
  a change to a rule is made to play differently: the developer would
  see the frame where the change first mattered, not the frame they were
  at.
- **Snapshots of the game's state, loaded into the new program** — a
  state saved by the old code, read by the new, is the same layout
  problem as patching, moved into serde; ADR-0002 and 2357 rebuild state
  by replaying inputs, never from a snapshot.
- **A rebuild that starts the game over** (what `run --watch` and 2528
  do today) — what the developer has now, and what they asked to be rid
  of.
