---
id: "3713"
title: "`clip` makes a GIF from a replay with no window, and compare plays one seed two ways side by side"
type: feature
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-30
---

# 3713 — Clips and A/B comparisons

> may be unparked alone.

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*)
shape this ticket, and where its text below says otherwise they win:

- **The studio is for games, not for the engine.** It is for every game
  made with Shuyi, and Nick tries it first on Visions of Shuyi's work.
  The engine's own ticket tools (3564–3573) are separate repository
  work.
- **Harnesses first, at tier 2.** It rides on the agent tools people
  already use (Claude Code, Codex, Cursor), through skills, MCP, and
  plugins and mods that change the harness's own UI and behaviour
  (3721). A Shuyi app of our own, Shuyi Studio (a working name), is the
  tier 3 north star (3718).
- **Four control levels:** `engineer`, `designer`, `director` (approves
  the vision at milestones, not each feel choice) and `one-shot`.
- **The floor**, at every level: money, accounts, publishing, licenses,
  and anything that leaves the machine (an upload, a push, a message).
- **Rule 1 holds per worker:** each worker works one ticket or item, one
  branch, one PR; one chat may conduct several at once, up to the
  user's agent count.
- **No token budget to ask about:** the runs use Nick's subscription.

A designer-level user is shown the game, never code. Feel questions need
something to look at: the same seed played under option A and option B.
Shuyi's replays are exact, so the two clips differ only by the option.
Today the MCP tool `frame_png` gives one PNG; `frame-png --every --count
--gif` (2589) writes frames after a script as a GIF, but no contract
operation clips a span of a run, and nothing compares two settings.

## Nick input

None.

## Scope

**In:**
- A contract operation `clip`: a replay and a step span → a GIF, frames
  from the same headless path as `frame_png`, a frame stride and a size
  cap.
- `compare`: two settings (a RON value each) on one seed and inputs →
  one side-by-side GIF and a table of the scene's numbers at the end.
- A GIF encoder crate under MIT or Apache-2.0 (checked with
  `cargo deny`), in `shuyi-cli` only: it is never in a game's build, so
  rule 13's size toggle doesn't apply; the ticket's PR says so. (`gif`
  0.14, MIT OR Apache-2.0, is there already, from 2589.)
- Schemas, `docs/contract.md`, the contract version.

**Out (do not do):**
- MP4: no permissive encoder is assumed; a later ticket if one is found.
- A hosted share link (2611 is local only).

**Estimated size:** about 900 lines (code 400, tests 350, docs 150).

## Implementation steps

1. Pick and check the encoder's license (`gif`, already in `shuyi-cli`).
2. `clip` over the replay runner.
3. `compare`.
4. Contract, skills, book.

## Acceptance criteria

- [x] `clip` on a fixed replay gives the same bytes on two runs.
- [x] `compare` of one value against itself gives two identical halves.
- [x] `cargo deny` passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5): it adds none.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: a clip's digest. Unit: the span and stride; the size cap.

## Completion notes

What was done:

- `clip` (`crates/cli/src/contract/clip.rs`): the replay is what `run`
  plays (start options with the game's `--seed`, a script, idle frames).
  The frames from `from` to `to`, every `stride`, are painted as the run
  passes them, through a new `Session::play_painting` (a `Headless`
  paints with its `with_picture`, the `frame_png` path) over a new
  `Script::play_each` in `shuyi-platform`, which calls back after each
  frame. Written with the existing exact-palette `encode_gif`. Caps:
  `max_frames` (120 by default, 600 at most; the cut frame is answered
  and in the limits) and `max_bytes` (8 MiB by default; over it,
  `SH0001` and no file). The answer has the GIF's SHA-256 (`digest`).
- `compare`: a setting is one field of one RON file
  (`--file`, `--field hero.jump`, `--a`, `--b`), set with
  `ron_text::set_field` and laid over the game's files before it loads
  through a new `GameTools::session_edited` (default: not offered;
  `BasicTools` lays a `Layer::owned` of the file over its files). The
  two clips side by side (4 black pixels apart), `same_pictures`, and the
  numbers of the scene's data at the end by JSON Pointer, those that
  differ first, at most 200.
- Both are contract operations: CLI, MCP tools, schemas (version stays
  62: two new operations break no client, `cargo xtask contract`),
  `docs/contract.md`, `README.md`, the usage, the prelude.
- Checked on the examples through the CLI: `clip` on Hello, Grid gave the
  same bytes twice (sha256 `1486b872…`); `compare` on Snake with
  `tuning.ron`'s `start_length` 6 against 3 painted the two snakes side
  by side, and listed `/length` 7 against 4 among the numbers that
  differ. Hello, Grid writes its own `GameTools`, so its `compare`
  answers `SH3001` as documented.

Deviations:

- Step 1: the encoder needed no choice: `gif` 0.14 (MIT OR Apache-2.0)
  has been in `shuyi-cli` since 2589 (`frame-png --gif`); the ticket's
  Context and step 1 are corrected. `cargo deny check licenses bans`
  passes, and no dependency is added, so rule 13 doesn't apply.
- "A step span": a span of frames, as `run` counts them, not of a
  record's steps: frames are what a picture is made of, and a headless
  run of a script is the exact replay a picture can be painted from. A
  session record or a tick record isn't clipped: a session record stops
  at the first frame whose hash differs, so a changed setting can't play
  it. No ticket: `clip` covers the replays a designer is shown.
- `BasicTools::session_edited` lays its layer in `BasicGame::over`'s
  place: a layer a tool program laid there itself is left out for that
  comparison (none of the engine's do; it's in the rustdoc and
  `docs/contract.md`).

- Review (CodeRabbit, #762): the start's frame could be picked twice
  after a wait of 0 (`Pick` now never picks a frame not after the last
  one asked about), and a clip's pictures weren't bounded in memory
  before `max_bytes` (the frame cap is now lowered to hold at most
  512 MiB of pictures, four of each frame's size for `compare`).

Follow-ups: none
Size: 1,560 counted lines, the last 63 the review's two fixes to this PR's own code, which can't land apart from it; before them it was 1,497. It would have split cleanly at `compare` (`GameTools::session_edited`, the side-by-side picture, the numbers' table) after `clip`.
Book: the tools chapter (`tools-for-agents.md`) has a section, *A clip, and two values side by side*.
Skills: `shuyi-test` 1.6 shows `clip` and `compare` in its step on pictures.
Behaviour: none. The additions (`GameTools::session_edited`, `Session::play_painting`, `Script::play_each`, `Op::Clip`, `Op::Compare`) have defaults or are new; `gh search code` on the game for `impl Session for` and `fn play_each` found nothing.
Game: nothing to adopt, the game gets `clip` at its next pin move, and `compare` once its own `GameTools` writes `session_edited`.
