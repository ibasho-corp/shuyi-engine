---
id: "3946"
title: The run-gates skill is the push procedure, and each CI job's reproduction is a file read when that job fails
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3946 — run-gates read on demand

## Context

The harness audit of 2026-12-13 (see 3945's Context). `run-gates` is
7,872 words, and `work-ticket` §4 loads it on every ticket. What a push
needs is its first section, *Before a push: the fast gates and the
crates you touched* (about 30 lines, ADR-0166). The rest, from *The
code gates (CI's `ci.yml`)* to *When CI fails but local passes*, says
how to reproduce each CI job, which matters only once that job fails.

Three smaller findings in the same file:

- *Before a push* asks for the wasm32 golden run and the API check
  "before the push" for some changes. CI's `determinism` and `api` jobs
  run both on every code PR. Running them locally needs wasmtime, the
  wasip1 target, a nightly and `cargo-semver-checks`, and on Windows
  only part of it passes. That is a finished-work gate run mid-task,
  against ADR-0166's own split. *The game at the next pin* is
  different: no CI job covers it, so it stays.
- The skill opens with "Verify shared skill discovery before the other
  gates: `pwsh -File scripts/sync-agent-skills.ps1 -Check`". The
  `skill loaders` gate in `crates/xtask/src/gates.rs` has no `.fast(…)`,
  so `--fast` skips it and every session runs it by hand, for diffs
  that touch no skill too.
- *Environment facts* repeats `AGENTS.md`'s *Environment* (3945 makes
  this section the one home of the machine's setup).
- `tickets/TEMPLATE.md`'s box "All gates in the `run-gates` skill pass"
  can't be ticked honestly before a push under ADR-0166, where most
  gates are CI's; it invites the "all gates" claim `work-ticket` §6
  warns about (#302).

## Nick input

None.

## Scope

**In:**
- `SKILL.md` keeps *Before a push*, *`cargo xtask gates`*, the hooks
  and WIP push, *Environment facts* (the one home, after 3945), and a
  table from each gate or CI job to its reference file.
- Each section from *The code gates* on moves to
  `.claude/skills/run-gates/reference/<job>.md`, unchanged but for
  links. Each gate's hint in `gates.rs` that names a `run-gates`
  section names its file instead.
- *Before a push* drops the wasm32 golden run and the API check as
  pre-push steps: push, read the job, reproduce on failure. It keeps
  the game at the next pin for a `Breaking:` line and the full local run
  for a Rust bump.
- The `skill loaders` gate runs in `--fast` when a path under
  `.claude/skills/`, `.agents/skills/` or `skills/`, or the generator
  `scripts/sync-agent-skills.ps1`, changed; the preamble goes. Today's
  `Fast::IfChanged` (`crates/xtask/src/gates.rs`) matches one suffix,
  and `Local::When` would gate full local runs too: add a fast-only
  predicate (e.g. `Fast::IfTouches(fn(&[String]) -> bool)`, as
  `touches_tutorial_steps` is written) covering those paths, and leave
  full runs as they are.
- `tickets/TEMPLATE.md`'s gates box becomes "`gates --fast` and the
  touched crates' clippy and tests pass locally". CI's result isn't a
  box (it can't be green before the push that ticks it); the PR reports
  it. The ticket lint accepts the old wording in existing tickets.

**Out (do not do):**
- Changing what any gate checks, or which gates CI runs.
- The other skills (3947).

## Implementation steps

1. Split the file; fix the links (`cargo xtask check-links`).
2. Grep `crates/xtask/src` for `run-gates` hints that name a section;
   point them at the reference files.
3. Add the fast-only path predicate and give it to the `skill loaders`
   gate; delete the preamble.
4. Edit *Before a push*; edit the template and the lint's accepted
   wordings (`crates/xtask/src/tickets*`).
5. `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [x] `run-gates/SKILL.md` is at most 1,500 words.
- [x] Every gate hint that names `run-gates` leads to text that exists.
- [x] `cargo xtask gates --fast` runs the skill-loader check on a diff
      that touches a skill and skips it otherwise.
- [x] The template's gates box names the local checks only.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the gate's fast condition, in `gates.rs`'s tests.
- Unit: the ticket lint accepts both gates-box wordings.

## Completion notes

- `run-gates/SKILL.md` is 1,281 words (from 7,892): *Before a push*,
  a table from each gate or CI job to its file, *`cargo xtask gates`*,
  the hooks and the work-in-progress push, and *Environment facts*.
  Each section from *The code gates* on is a file of
  `.claude/skills/run-gates/reference/`, its heading the file's title.
- *Before a push* no longer asks for the wasm32 golden run or the API
  check before a push: CI's `determinism` and `api` jobs run them, and
  their files say to run them to reproduce a failure. The game at the
  next pin and the Rust bump's full run stay.
- The `skill loaders` gate runs in `--fast` only when a path under
  `.claude/skills/`, `.agents/skills/` or `skills/`, or
  `scripts/sync-agent-skills.ps1`, changed (`Fast::IfTouches`, a
  predicate with its reason for the summary); a full run is unchanged.
  The skill's preamble asking for it by hand is gone.
- The hints in `gates.rs` (the tutorial's steps and locks) and
  `flaky.rs`' rule name their reference file.
- The template's gates box is "`gates --fast` and the touched crates'
  clippy and tests pass locally."

Deviations:
- *`cargo xtask gates`* kept its paragraphs on the post-checkout
  compression, `seed-target`, the build folders and the trim only in a
  new `reference/build-folders.md`: kept in `SKILL.md`, the file was
  past the 1,500 words the criteria allow.
- Two sentences of the moved text changed beyond links, as *Before a
  push* now says: `api.md` and `determinism.md` say to run their check to
  reproduce a failure, not before pushing.
- The ticket lint never read the gates box, so it already accepts both
  wordings. What did read it is the footprint (`tickets/footprint.rs`'
  `text_of`), which drops the template's lines as boilerplate: the 692
  open tickets that keep the old box would each have gained a `run-gates`
  footprint. `RETIRED_TEMPLATE_LINES` keeps the old wording boilerplate,
  and the test reads both.
- `tools/sound-parity/footprint.ron`: the run-gates edits giving up
  makes now name `reference/code.md` and `reference/determinism.md`;
  `reference/sound-parity.md` is removed whole, and the table's row for it
  is cut from `SKILL.md`.
- The other skills that name a `run-gates` section
  (`dependency-upkeep`, `bump-rust`, `sonar-fix`) are 3947's (**Out**);
  the table of `SKILL.md` names each of those sections, so their links
  still lead to text. `site/README.md`'s link now names the file.

Size: 1,899 counted lines, almost all the skill's text moved unchanged into its reference files: a move counts its lines twice and can't land in halves.
Book: none, no public API changes.
Skills: none, the skill pack is untouched; only this repository's
`run-gates` and the tickets' template change.
Game: nothing to adopt, the game keeps its own `run-gates` and template
(`gh search code --repo ibasho-corp/visions-of-shuyi run-gates`).
Coordinated: 3822, 3795, 3792, 3823, 3791, 3796, 3781 told (intent sent; no overlap answered)
Coordinated: 3955 (both edit site/README.md, different rows; its change to site/check-build.sh may change reference/site.md's line about it, which it fixes there)
Follow-ups: none
