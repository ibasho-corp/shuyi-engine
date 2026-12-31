---
id: "3294"
title: "The screen that holds a stage is an engine type, so a new game carries no copy of Screen, and the perspectives job runs only on code"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3294 — The screen that holds a stage is an engine type, and the perspectives job runs only on code

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #764 (ticket
2503, several perspectives in one new game, ADR-0186).

1. **A new game carries a hand-kept copy of the `Screen` trait.** A
   game made with two stages or more gets
   `templates/shuyi-default/flow/crates/game/src/stages/flow.rs`, whose
   `Flow` forwards every method of `Screen` to the stage it holds
   (`flow.rs:122-191`: `name`, `update`, `draw`, `debug_draw`,
   `debug_readout`, `is_overlay`, `actions`, `state_hash`, `as_any`,
   `as_any_mut`, `covered`, `uncovered`). All 12 are forwarded today
   (`crates/ui/src/screen.rs:123-222`). But `Screen`'s methods other
   than `name`, `update` and `draw` have defaults. A method added to
   `Screen` later compiles in every game already made, takes its default
   in the flow, and so silently does nothing for the stage it holds. No
   test checks that the flow forwards each method: a grep of
   `crates/cli`, `crates/xtask` and `tools` for `debug_readout` finds
   none. Because the file is the game's own once written, a pin move
   can't fix it. Only the engine can, by holding the forwarding itself.
2. **The `perspectives` CI job runs on every pull request.** It waits
   for `changes`, but its `if:` only skips a run that reuses an earlier
   one's code jobs (`needs.changes.outputs.reuse == ''`, ticket 3991,
   `.github/workflows/ci.yml`), whatever the PR changes, and
   `crates/xtask/src/gates.rs` registers it as `Filter::Always`. On
   the ticket-only PR #812 it ran for 6 minutes (run 47190687284,
   19:58:02 to 20:04:10) while `lint` and `determinism` were skipped; the
   longest of 4 later runs took 5.6 minutes. That is compute time, on
   pull requests of docs or tickets alone. It builds games from the
   template and the engine, as the `templates` job does, and that job
   asks for `needs.changes.outputs.code == 'true'`, which
   `changes.yml` answers `false` on a reuse too. The same class was fixed
   for `sound-parity` by 2039 (done), for that job alone.

   This half needs nothing of the first. It can go in a pull request and a
   ticket of its own, before it.

The game makes no flow of its own: `gh search code --repo
ibasho-corp/visions-of-shuyi "stages::door"` found nothing (the game pins
engine revision `81ff016f`). Only `shuyi new`'s games change.

Amended 2026-12-22 (audit): the `perspectives` job asks for `code == 'true'` alone, and the list of gates that always run names every CI job that has one today.

## Nick input

None.

## Scope

**In:**
- In `shuyi-ui`'s `screen` module, an engine type that holds a screen
  and forwards every `Screen` method to it, with hooks for what a holder
  adds: before the held screen's update (a door), after it when it
  returned `Transition::None` (a declared move), its own actions added
  to the held screen's, its own readout lines, and what to do with a
  `Transition::Replace` (hold the new screen in its place). Name it
  `screen::Holder<G, H>` over a trait `screen::Hold<G>` for the hooks,
  unless the work finds a simpler shape that keeps forwarding in the
  engine. It is `#[non_exhaustive]` or has private fields (ADR-0039),
  and `Hold` gives every hook a default.
- The template's `flow.rs` keeps the game's part: `StageId`, `Carry`,
  `start`, `every`, `at`, `carry`, the door and the moves, written as a
  `Hold` over `stages`. It no longer implements `Screen` itself. Its
  public names stay, so `stages_rs` (`crates/cli/src/template/stages.rs`)
  and the generated `tests/moves.rs` need no change beyond the type.
- The guard: a test in `shuyi-ui` with a probe screen that records each
  method called on it. It calls every `Screen` method through a
  `Holder`, and asserts each reached the probe. A second test reads
  `crates/ui/src/screen.rs` (`include_str!`), lists the `fn` names of
  `pub trait Screen`, and fails when one is missing from the probe's
  list, so a new method can't skip the first test.
- CI: `perspectives`' `if:` becomes `needs.changes.outputs.code ==
  'true'`, as `templates` has it, in place of its `reuse` test. Its
  `gates.rs` row becomes `CODE`, and the comment over the job no longer
  says it runs on every PR. It stays in the `reuse` job's JOBS list
  (`cargo xtask check-workflows` holds that list to the jobs' `if:`).
- For the class: a test in `gates.rs` that each `Filter::Always` gate's
  CI job is on a fixed list, each with a reason, so a new job that builds
  or tests needs a filter or a reason. Today's jobs, `perspectives`
  aside: `tickets`, `xtask-tests`, `site`, `crew`, and the reusable
  workflows that filter inside (`playtest`, `fuzz`, `mutants`,
  `codeql`).
- ADR-0186 §1 gets an amendment line naming the engine type.
- **Either order with 3295:** if 3295 is done, `Screen` has the method
  that tells a screen's type for the pause on focus loss, and the
  template's `Flow` forwards it to its stage: `Holder` forwards it to
  the screen it holds like every other method, the probe screen lists
  it, and a test shows the pause still opens over a stage type named
  by `pause_on_focus_lost::<S>()` while a `Holder` holds it. If not,
  nothing to do (3295 adds the method to `Holder` and to the probe's
  list when it lands).

- **Either order with 4160:** if 4160 is done, `Screen` has a method called
  as the game stops, and the template's `Flow` forwards it: `Holder`
  forwards it to the screen it holds, and the probe lists it. If not, 4160
  adds it to `Holder`.

- **Either order with 4114:** if 4114 is done, `Screen` has `held` and
  `held_mut` in place of `as_any` and `as_any_mut`: `Holder` implements
  them, returning the screen it holds, the template's `Flow` no longer
  does, and the probe's list names them; if not, `Holder` forwards
  `as_any` and `as_any_mut` (4114 turns them into `held` and `held_mut`).

- **From 4132 (done):** a probe screen that logs each method and a
  listing of `Screen`'s methods (`screen_methods`) exist, written for
  `PageHost` in `crates/ui/src/screens/pages/tests.rs`: move them where
  both can use them, and use them for `Holder` too.

**Out (do not do):**
- Games already made: their `flow.rs` stays theirs. The completion notes
  say how one moves to the engine type, in a few lines.
- New perspectives or stage parts (1122, 1126, 1127, 2771): this changes
  only the flow they plug into; CI's `perspectives` job still builds
  their pairs.
- Any change to `ScreenStack` itself.

## Implementation steps

1. Write `Hold<G>` and `Holder<G, H>` in `crates/ui/src/screen.rs` (or a
   `screen/holder.rs` beside it), re-exported in the prelude the
   template uses.
2. Write the probe-screen test and the trait-method listing test.
3. Rewrite `templates/shuyi-default/flow/.../stages/flow.rs` over it.
   Keep the doc comment's account of doors, moves and `Carry`.
4. Run the template tests (`crates/cli/src/template/tests.rs`) and the
   perspectives integration test (`crates/cli/tests/it/perspectives.rs`).
   Update `plans.golden` if the plans' text changes.
5. `ci.yml` and `gates.rs` as **In** says, with the `Filter::Always`
   list test.
6. ADR-0186's amendment line, `docs/templates.md` where it describes the
   flow, and the `shuyi-screen` skill if it names the flow.

## Acceptance criteria

- [ ] The template's `flow.rs` has no `impl Screen<Data> for`; the
      generated games of the `perspectives` test pass their gates and
      cross every move.
- [ ] A `Screen` method removed from the `Holder`'s forwarding fails the
      probe test. A method added to `Screen` without a probe entry fails
      the listing test.
- [ ] A ticket-only pull request skips `perspectives` and `ci-result`
      passes, and a change under `crates/` or `templates/` runs it.
- [ ] A new `Filter::Always` gate whose job is not on the list, with its
      reason, fails the `gates.rs` test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`shuyi-ui`): the probe test; the listing test; a `Hold` whose
  before-update hook returns a transition skips the held screen's
  update; a `Replace` from the held screen is held.
- Integration: the existing `perspectives` test, and the template's
  golden plans.
- Unit (`xtask`): the `Filter::Always` list.

## Completion notes

*(Filled in by the session that completes the ticket.)*
