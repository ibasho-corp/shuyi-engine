---
id: "3281"
title: "A new own part under `run --watch` keeps the player's place: the game is built again with the new files and replays the session to the same frame"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2357", "3724"]
nick_input: none
completed:
---

# 3281 — A new own part replays to the same moment

## Context

2269 (done, [ADR-0164](../../docs/adr/0164-the-short-path-reloads-its-own-files-and-restarts-on-a-new-own-part.md))
made a game on the short path reload its own files under `cargo shuyi
run --watch`. The text, the palette and the keymap show at once. A new
own part (a map, a dialogue file, a table of the game's) starts the game
over at its first screen: `BasicReload` asks `Ctx::restart(first)`
(`crates/ui/src/basic.rs`, `crates/ui/src/ctx.rs`), because a screen built
from the old map can't be patched in place. So the player loses their
place in the stage. ADR-0164 left keeping it to 2905.

2905's research ([ADR-0177](../../docs/adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md)
§6, `docs/research/2905-code-reload.md`, *A data reload that keeps the
player's place*) found the rebuild-and-replay keeps it with no rebuild at
all: build the game again from its start with the new files, play the
session's record on to the current frame, and swap the new game in, as
after a rewind. The pieces:

- **2357**: a rerunnable start (`Start::rerunnable`, which
  `BasicGame::start` builds), the replay (`crates/platform/src/app/rewind.rs`,
  a new `App` from the rerun on `HeadlessPlatform::from_session`), the swap
  (`App::branch_here`, the sound restarted), and the request (`DebugView`'s
  `rewind`, `Game::take_rewind`);
- **3724**: the replay that plays on past the first difference
  (`Check::PlayOn`), since a new map plays differently wherever a piece
  meets the change.

The record's content stamp (`Made::content`) differs after a data change,
so the replay ignores it (`Stamps::Ignore`). The record notes the first
frame that named changed files (`SessionRecord::reloaded_at`, 2518): the
replay plays from the first frame with the new files, as if they had
always been those.

## Nick input

None.

## Scope

**In:**
- **A request to replay here** (`shuyi-ui`): 2357's `Rewind` gains
  `Rewind::Here`, "build the game again with the files it holds now and
  replay to the current frame". `Rewind` is `#[non_exhaustive]` (2357),
  so it is additive.
- **`BasicReload` asks for it** (`crates/ui/src/basic.rs`): on a new own
  part it sets `Rewind::Here` in place of `Ctx::restart(first)`. Where
  the game can't go back (2357's refusals, in `DebugView::rewind_note`: a
  `Start::new` start, an `App` that isn't recording, a truncated record),
  `App` falls back to the restart as today, and the note says why.
- **`App` replays here** (`app/rewind.rs`): for `Rewind::Here`, the
  replay's load is handed the files the running game holds now (its
  bundle after the reload), in place of the start's own; it plays the
  record to the current frame with `Check::PlayOn` and `Stamps::Ignore`,
  and swaps the new game in, unpaused. Read 2357's code for the seam that
  hands a rerun its files, and name it in the module's docs.
- **What the developer sees:** a line in App's log (3040: `Info`,
  category `Platform`): `the new stage.map replayed 3600 frames in 0.4 s;
  it first played differently at frame 212`, or `…; it played the same`.
- **ADR-0164 §3 is amended** by a short ADR (the `write-adr` skill): a new
  own part replays to the same frame where the game can go back, and
  restarts where it can't. Its row in `docs/adr/README.md`, and ADR-0164's
  status names it.
- **Docs:** `docs/formats.md`, *Hot reload*; `docs/templates.md`'s `base`
  row (which says a new own part starts over); the book's
  `site/content/learn/book/assets-and-formats.md` where it says the same.

**Out (do not do):**
- a reload of the game's code: 3724;
- a game off the short path (its own `GameData`): it may set
  `Rewind::Here` itself, and the docs say so; nothing here changes its
  modules;
- a release build: `BasicReload` is only installed with debug tools.

**Estimated size:** about 800 lines (code 300, tests 350, docs 150).

## Implementation steps

1. Read ADR-0164, ADR-0177, 2357's rewind (`Rewind`, `take_rewind`, the
   refusals, the replay and the swap), 3724's `Check`, and `BasicReload`.
2. `Rewind::Here`, and the replay with the running game's files.
3. `BasicReload` asks for it; the fallback to the restart.
4. The log line; the ADR; the docs.

## Acceptance criteria

- [ ] A Harness test on a `BasicGame` whose own part is a map, built from
      a table of files as `crates/cli/src/basic/tests.rs` builds its games,
      recording from its rerunnable start: play into its stage for 300
      frames, change the map in a far corner the piece never reached
      (`Harness::change_file`), and after the reload the stage shows the
      new corner with the piece where it was, at frame 300, and the log
      says it played the same.
- [ ] The same with the change under the piece's path: the replay plays on
      to frame 300 and the log names the first frame that differed.
- [ ] A game whose start isn't rerunnable, or that isn't recording,
      restarts at its first screen as before, and `rewind_note` says why.
- [ ] The ADR amending ADR-0164 §3 is written and indexed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Rewind::Here` taken once; the fallback's note.
- Snapshot / integration: the Harness tests above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
