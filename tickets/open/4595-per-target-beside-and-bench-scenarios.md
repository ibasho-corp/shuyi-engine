---
id: "4595"
title: "What differs by target is said by target: the files an export ships beside the game, and the targets a bench scenario plays on"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4595 — What differs by target is said by target: the files an export ships beside the game, and the targets a bench scenario plays on

## Context

Two small requests from a game on the engine, one change of the same kind.

1. **The game tickets:** game#1016 and game#1622. Neither is a blocker of
   this one.
2. **The job in one sentence:** ship a file with one target's package and
   not the others', and measure a scenario only on the targets it is about.
3. **No friction review:** two settings that exist for all targets at once.
4. **The generic shape:**
   - `export.beside` (`crates/cli/src/project.rs`) lists what every
     package ships beside the program. An `Edition` may replace it
     (`Edition::beside`), and a target may not: `TargetExport` has only
     `package` and `features`, and the test
     `the_export_part_names_features_and_what_ships_beside`'s neighbour
     (about line 1168) holds that `beside` under a target is an error. A
     tool that ships only with the Windows package has nowhere to be named.
   - A `*.bench.ron` (`Scenario`, `crates/cli/src/bench.rs`) is played on
     every target listed. A scenario about the colour look costs CI a run
     on the one-bit target too.
5. **An example from another genre:** a sandbox game ships its level
   editor with the desktop package alone, and measures its shader-heavy
   weather on the desktop alone.

## Nick input

None.

## Scope

**In:**
- `TargetExport::beside: Option<Vec<Beside>>`, in place of `export.beside`
  for that target, as `Edition::beside` is. An edition's list wins over a
  target's, since an edition is the narrower choice; the doc comment says
  so. `TargetExport::new` keeps its arguments, and a builder
  `with_beside` sets it.
- `Scenario::targets: Vec<String>`, empty by default, which means every
  target. A name that isn't among the targets the bench plays is an error
  naming the file and the target. The report leaves out the runs that
  weren't played, and says how many.
- `docs/contract.md`, the `shuyi-ship` skill, and the bench's part of the
  `shuyi-test` skill.
- **Either order with 3399:** if 3399 is done, its check of names that
  clash looks at the target's own list; if not, nothing to do (3399 checks
  the list that applies).
- Additive: `TargetExport` is `#[non_exhaustive]`, both fields have
  defaults, and the bench's format version stays. No dependency. The
  game's PR that moves the pin follows this one.

**Out (do not do):**
- Adding to `export.beside` for one target: a target's list replaces it.
- Budgets by scenario, or a second set of budgets.
- `disclosure` by target.

## Implementation steps

1. The export's field, and the one function that answers which list
   applies to a target and an edition.
2. The bench's field: filter `kinds` in `measure` by scenario, and check
   the names when the plan is made.
3. Turn the test that pins the error into one of the new behaviour.

## Acceptance criteria

- [ ] With `targets: {"windows": (beside: [(path: "tools")])}` the Windows package holds `tools` and the web package holds what `export.beside` says.
- [ ] An edition with a `beside` of its own ships that on every target.
- [ ] A scenario with `targets: ["desktop"]` plays once, and its report has no run on the one-bit target.
- [ ] A scenario naming an unknown target fails before anything is built, naming the file.
- [ ] Projects and scenarios of today read and behave as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: which list applies, for each pair of target and edition set and
  not set; the scenario's filter and its error.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
