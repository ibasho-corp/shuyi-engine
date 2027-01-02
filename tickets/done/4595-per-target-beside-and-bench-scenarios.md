---
id: "4595"
title: "What differs by target is said by target: the files an export ships beside the game, and the targets a bench scenario plays on"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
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

- [x] With `targets: {"windows": (beside: [(path: "tools")])}` the Windows package holds `tools` and the web package holds what `export.beside` says.
- [x] An edition with a `beside` of its own ships that on every target.
- [x] A scenario with `targets: ["desktop"]` plays once, and its report has no run on the one-bit target.
- [x] A scenario naming an unknown target fails before anything is built, naming the file.
- [x] Projects and scenarios of today read and behave as before.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: which list applies, for each pair of target and edition set and
  not set; the scenario's filter and its error.

## Completion notes

`TargetExport::beside` (with `with_beside`) and `Scenario::targets` are in.
One function, `listed_beside`, answers which list applies: the edition's,
else the target's, else `export.beside`. `export` and `web` both use it.

Deviations, all technical:

- The bench's text is in the `shuyi-perf` skill, where bench is described;
  `shuyi-test` has none of it.
- "The targets the bench plays" is read as `shuyi.ron`'s `targets` and the
  `--target` one, so a scenario for another listed target doesn't fail a
  one-target run: its runs are counted as not played.
- A `beside` under `targets.playdate` is refused, as a `.pdx` ships nothing
  beside and the setting would do nothing.
- 3399 isn't done: nothing to change there.

Behaviour: shuyi-cli: the error for a `beside` path that isn't there names the list it is in (`editions.<name>.beside`, `export.targets.<id>.beside`).

Game: game#1016 and game#1622.

No break in the game: both settings are new and default to today's behaviour.

Coordinated: no peers told (the conductor's instruction)

Follow-ups: none
