---
id: "4337"
title: "A grid game's rules stop on an integer overflow in a release build as they do in a debug one"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2190"]
nick_input: none
completed:
touches: ["templates/shuyi-default/stages/top-down-grid/Cargo.toml.tmpl", "skills/shuyi-gates/SKILL.md"]
---

# 4337 — The rules stop on an overflow in release too

## Context

Found by the audit of 2026-12-22, by reading.

No `Cargo.toml` of the engine or of the template sets `overflow-checks`.
So Rust's defaults hold: a debug build panics on an integer overflow, and
a release build wraps.

`TurnRules` and `TickSim` promise that the same state and input give the
same new state. A plain `self.gold += reward` on a `u32` breaks that at
the edge: `shuyi run`, `playtest`, `verify` and `replay`, built in debug,
panic at that step, while the shipped game goes from about 4.29 billion to
near 0 and plays on. A release record of such a run doesn't replay in the
debug tools, which stop earlier than the player's symptom. Nothing in the
rules' fence sees it.

2190 fixes this divergence in the engine's own `Pos`, `path` and `tick`
arithmetic, and puts the switch for the whole release profile out of its
scope. This ticket's switch is narrower: two packages, the game's rules
and `shuyi-core`, so the renderer, the decoders and the mixer keep their
speed. 2190 is the blocker because the core's known sites must saturate
first: else an overflow there would newly stop a shipped game.

**The trade-off, plainly:** a shipped game now stops with a crash report
that names the line, where it used to play on in a wrong state. An author
who prefers the other takes the lines out.

**What it doesn't fix:** a `usize` past 2^32 stops the web build and not
the 64-bit one. That difference becomes loud, not gone.

## Nick input

None.

## Scope

**In:**
- **Measure first.** The cost is unknown. In a new grid game, with and
  without the switch: `cargo shuyi bench` if it has what it needs there,
  else a release run of `playtest --tries 2000`, three times each, the
  median; and the bytes of the release `.wasm`. **Stop and close the
  ticket** with the numbers if the rules get more than 10 % slower or the
  `.wasm` more than 1 % larger.
- `templates/shuyi-default/stages/top-down-grid/Cargo.toml.tmpl`, which
  the composer merges into the game's workspace:

  ```toml
  [profile.release.package."{{crate_name}}-rules"]
  overflow-checks = true

  [profile.release.package.shuyi-core]
  overflow-checks = true
  ```

  with a comment of two lines on why, and on what to write in place of a
  plain `+`: `saturating_add`, `checked_add` with a refused command, or a
  wider type.
- Check, and write down, which arithmetic the switch reaches: a generic
  function of `shuyi-core` used by the rules, and the standard library's
  `Sum` and `AddAssign`, whose checks may follow another crate's settings.
- The `shuyi-gates` skill's part on the fence, and the book's
  `rules-as-commands.md`, each in a few lines. Both say that a `blank` game
  adds the first entry when it makes a rules crate.
- A note in ADR-0032, whose fence this belongs to.

**Out (do not do):**
- The whole release profile, in the template or the engine.
- The examples: `examples/trails` has a server, and what a panic in a room
  does to the others is a question of its own.
- A lint against plain arithmetic in a game's rules.
- How `playtest` answers a rules panic (4078 does it).

## Implementation steps

1. Measure, on a machine that is otherwise idle, and decide as above.
2. Add the lines. `merge_toml` in `crates/cli/src/template/compose.rs`
   merges the profile tables key by key: check the made `Cargo.toml` and
   that cargo gives no warning on it.
3. Add the CI step, then the words.

## Acceptance criteria

- [ ] The completion notes have the two timings and the two sizes, with
      the machine they ran on.
- [ ] In CI's `templates` job (grid), a test added to the made game's rules
      crate that adds 1 to a `black_box`ed `u32::MAX` panics under `cargo
      test --release -p demo-rules`. It is taken out again after. This is
      the guard.
- [ ] The same test in `crates/game` wraps, so the switch reaches no more
      than it says.
- [ ] A new `blank` game's `Cargo.toml` has neither entry, and builds with
      no warning.
- [ ] The completion notes have a `Behaviour:` line and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/cli/src/template/tests.rs`): the grid plan's `Cargo.toml`
  holds both entries, with the game's own crate name.
- Integration: the `templates` job's step.

## Completion notes

*(Filled in by the session that completes the ticket.)*
