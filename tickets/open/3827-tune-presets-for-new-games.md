---
id: "3827"
title: "Tune presets: title, level, boss, victory and game-over tunes and jingles as `.tune.ron`, seeded like the sfx presets, cued by a new game"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3802", "2384"]
nick_input: none
completed:
---

# 3827 — Tune presets for new games

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

A new game ships no music; the template has four menu sounds. 3802
plays tunes written as text through `.sfx.ron` instruments, and 2384
plays `audio.ron`'s music cues.

Nick decided on 2026-12-14 that the engine makes no music with
generative models: music comes from deterministic methods. Presets are
our own output, made by code, so they raise no license question.

## Nick input

`None.`

## Scope

**In:**
- 6 to 8 presets in `crates/assets` (beside `crates/assets/src/sfx/presets`),
  each with seeded variations (key, tempo, instruments).
- A contract operation and MCP tool listing and writing them, beside
  `crates/cli/src/contract/sfx.rs`.
- The template's `audio.ron` names a title tune and a level tune.
- **Either order with 3611:** if 3611 is done, its title and levels cue
  the tunes; if not, 3611 does.

**Out (do not do):**
- Music from models (not pursued, decision of 2026-12-14). MIDI
  (2205). Adaptive layers past 2341's crossfades.

## Implementation steps

1. Write the presets and their tests (the same bytes for the same seed).
2. Add the operation to the contract and the MCP tool list.
3. Wire the template (and the shell, if 3611 is done) to cue them.

## Acceptance criteria

- [ ] Each preset renders the same bytes on two runs and on wasm32.
- [ ] A new game plays a title tune and a level tune with no file added by hand.
- [ ] Each preset loops with no click at the seam (a sample test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Golden render hashes; a contract test; the template's CI.

## Completion notes

*(Filled in by the session that completes the ticket.)*
