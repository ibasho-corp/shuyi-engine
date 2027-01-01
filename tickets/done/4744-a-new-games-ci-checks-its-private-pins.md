---
id: "4744"
title: "A new game's CI checks its private pins: private-assets --check runs on each pull request, with the history it needs"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4744 — A new game's CI checks its private pins

## Context

Ticket 3445 (ADR-0280) gave `shuyi private-assets` pin files and a
`--check` of their rules: the base pin only moves forward, on the private
`main`, and a pin file names a commit of its own branch. In a game made by
`shuyi new` with private files, only the `shuyi-private-files` skill runs
it, by hand. A pull request that moves `private.rev` back merges green, and
the game loses the files between the two commits.

Visions of Shuyi's CI has such a job (`xtask assets-pin --check --base
HEAD^1`; game#1402 moves it to the engine's command).

## Nick input

None.

## Scope

**In:**
- A step of the template's `ci.yml` that runs `cargo shuyi private-assets
  --check --base HEAD^1` on a pull request, when the game has the private
  files' action and this run could check them out (a fork's and
  Dependabot's can't).
- What it reads: two commits of the game (`fetch-depth: 2`), and the
  private repository's whole history when `private.rev` changed or there is
  a pin file. The action fetches that history today only for pin files.

**Out (do not do):**
- Changing the rules of `--check`.
- A cargo step before the private checkout.

## Implementation steps

1. `templates/shuyi-default/private-files/.github/actions/private-files/action.yml`:
   the plan step also asks for the history when `private.rev` differs from
   `HEAD^1`'s, or `HEAD^1` isn't there.
2. `templates/shuyi-default/base/.github/workflows/ci.yml`: the depth and
   the step, after the build the other `cargo shuyi` steps share. It says
   so and passes when `private/.git` isn't there.
3. Bless `crates/cli/src/template/plans.golden`.

## Acceptance criteria

- [x] A pull request that moves `private.rev` back fails, and one that adds
      its own pin file passes (the step's script run on scratch
      repositories, as `crates/cli/tests/it/private_pins.rs` runs the
      action's).
- [x] A fork's pull request, a Dependabot one and a game with no private
      files pass.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated (`shuyi-private-files` §4), or the completion notes have a `Skills:` line saying why not.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the step's script, on scratch repositories.

## Completion notes

A new game's `ci.yml` checks out two commits (`fetch-depth: 2`) and, on a
pull request of a game with the private files' action, runs `cargo shuyi
private-assets --check --base HEAD^1`; without `private/.git` it says so and
passes. The action's plan asks for the private repository's whole history
when there is a pin file, as before, or when `private.rev` differs from
`HEAD^1`'s. `private_pins.rs` runs the plan, the checkout and the new step on
scratch repositories.

Deviations:

- The plan compares `private.rev` with `HEAD^1`'s on a pull request only. A
  release's or export's checkout is one commit deep and checks no pins, so it
  would have fetched the history for nothing.
- The step runs bare, not through `scripts/gate.sh`, which would withhold why
  it failed (and adds `--json`, which `--check` refuses). It quotes no private
  file: pin files, their branches and commits only.
  `steps_printing_the_private_files` lists it with the other such steps, with
  why.

A game made before this keeps its old `ci.yml`.

Follow-ups: none

Behaviour: shuyi-cli: a new game with private files fails a pull request that moves `private.rev` back or whose pin file breaks the rules; its gates check out two commits

Game: nothing to adopt, this changes the template of new games only

Coordinated: no peers told (the conductor's instruction)
