---
id: "4082"
title: "A sound or music cue that audio.ron lacks is found by shuyi lint, and at run time it is an error line with the nearest cue, not a panic"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/game.rs", "crates/cli/src/contract/lint.rs", "crates/cli/src/contract/codes.rs", "crates/cli/errors", "docs/contract.md"]
---

# 4082 — An unknown cue is found before the game runs

## Context

Found by the audit of 2026-12-21, by misspelling a cue in a made game.
`ctx.audio.play_sound("chmie")` passes `cargo shuyi check` and `cargo
shuyi lint`. Then the debug game panics the first time the sound plays,
which may be the last level.

- The panic is a `debug_assert!` in `Game::collect_audio`
  (`crates/ui/src/game.rs:714`). It says `audio request for a cue not in
  the audio manifest`. It doesn't name `audio.ron`, the caller, or the cue
  that was meant.
- A release build says nothing at all: the sound is just missing.
- `lint` (`crates/cli/src/contract/lint.rs`) runs `check-keys`,
  `check-text` and the rules' fence, and none of them knows cues.

4065 (open) wants `shuyi monkey` to report such a cue as `silent_cue`. In
a debug build this panic comes first, so 4065 can't pass as it stands.

## Nick input

None.

## Scope

**In:**
- **`shuyi lint` reads cues.** A string literal, or a `const` in the
  game's own code that holds one, given to `play_sound`, `start_sound`,
  `play_music` or `play_music_with`, is looked up in the game's
  `audio.ron`. One that isn't there is a finding with its file, line and a
  problem code of its own: the next free `SH21xx` (2579 plans `SH2105`).
- **What it leaves alone:** a cue built at run time, one the game adds
  itself (`add_sound`), and the engine's widget cues, which may be missing
  on purpose. A game with no `audio.ron` gets a limit, as the other checks
  do.
- **At run time** an unknown cue is one `error` line in the game's log, the
  first time each cue is asked for, in debug and release alike. The game
  goes on, silent for that sound. `new_problems` counts the line.
- **Both messages** name `audio.ron` and the nearest cue ids it has.
- **A test must still fail on it.** Today the panic fails a game's own
  Harness test. The template's test that plays the game gets a check that
  the log holds no `error` line, and the `shuyi-test` skill says how to
  write it.
- The code's page, `docs/contract.md`'s `lint` and log parts, and a
  `Behaviour:` line for the panic that is gone.

- **Either order with 4065:** if 4065 is done, its `silent_cue` finding
  reads the unknown cue from the log line this ticket writes; if not,
  nothing to do (4065 reads that line when it lands).
- **Either order with 4547:** if 4547 is done, the nearest cue comes from
  its public `nearest` in `shuyi-assets`; if not, use the edit distance in
  `crates/assets/src/lang/lines.rs:310` (private today), and 4547 moves
  this use to `nearest`.
- **Either order with 4561:** if 4561 is done, `verify` already fails a
  scenario whose game logged an error: add a scenario test with a cue
  `audio.ron` lacks, and leave out the log check in the template's own
  test; if not, keep that check, and 4561 adds the scenario test.

**Out (do not do):**
- Cues made from data at run time: 4065 finds them by playing.
- `@music` lines and a cinematic's music: 2384.
- The other `debug_assert!` beside it, for a looped cue played with
  `play_sound`. That is a mistake in the code, not in a name.

**Estimated size:** about 350 lines (code 160, tests 140, docs 50).

## Implementation steps

1. Read how `check_keys.rs` walks a game's Rust (`rust_lines.rs`) and
   which folders `shuyi.ron` gives it. Look for `audio.ron` in the same
   asset folders.
2. Write the check, its `LintCheck` kind, its code and its page.
3. Replace the `debug_assert!` with a log line, as the audio queue's own
   problems are logged a few lines above it. Change the test that expects
   the panic (`crates/ui/src/game/tests.rs:894`).
4. The template's test, the skill and the docs.

## Acceptance criteria

- [ ] In a fixture, a misspelt literal and a misspelt `const` are each a `lint` finding with file and line that names the right cue, and a right one gives nothing.
- [ ] A cue the game adds with `add_sound`, and a widget cue `audio.ron` lacks, give nothing.
- [ ] A game that plays an unknown cue goes on, with one `error` line however often it plays it.
- [ ] A new game with a misspelt cue in its first screen fails its own checks: its tests, or `verify` where 4561's verdict replaces the log check.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader on literals, constants, a call over two lines, and a
  call in a comment; the nearest cue; the log line in a debug and a
  release build.
- Integration: `lint` on the fixture; a session's `new_problems` after an
  unknown cue.

## Completion notes
