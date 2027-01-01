---
id: "2543"
title: "The rules crate's fence checked by shuyi lint alone, which fails when it couldn't check it, and lint takes check-keys' and check-text's findings as data"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2543 — The fence checked once, by a `lint` that never passes unchecked

## Context

2015 fenced a new game's rules crate
([ADR-0032](../../docs/adr/0032-the-layers-as-data-checked-over-cargo-metadata-a-float-ban-in-the-simulations-and-a-new-games-rules-crate-kept-pure.md)
§4): the rules crate's `clippy.toml` bans hash maps, floats and the
clock, `src/lib.rs` denies float arithmetic, and `tests/layers.rs`
fails on a screen or device crate under the rules. 2534 then made
`shuyi lint`: `check-keys`, `check-text` and the fence (clippy's JSON for
the three lints, then `cargo tree`) in one answer with file and line
(`crates/cli/src/contract/lint.rs`).

There is one template, `templates/shuyi-default`. The rules crate is in
its grid stage (`stages/top-down-grid/crates/rules/`), and every game
gets the `base` part's `ci.yml` and `AGENTS.md`, so every game runs
`lint`.

What the layering left behind (a retro of PRs #38–#68, 2026-10-22, and
the audits of 2026-12-21 and 2026-12-22):

- **`lint` answers "OK" for a fence it didn't check.** `ok` is
  `findings.is_empty()`, and each of these is only a line in `limits`:
  the `rules:` package's name is misspelt, clippy isn't installed, the
  rules crate doesn't compile, `cargo tree` fails. The test
  `a_cargo_that_fails_is_a_limit_and_one_that_doesnt_start_an_error`
  (`lint/tests.rs`) pins it. That was 2534's choice, which this ticket
  changes, and it reaches the installed `shuyi lint` and the MCP tool. A
  rules crate made by hand, with no
  `clippy.toml` of its own, has no bans, so clippy finds nothing and
  `lint` passes with no limit at all. A game's CI runs the workspace's
  clippy and tests too, so a compile error is caught there; the rest
  isn't.
- **The layers are checked twice.** `tests/layers.rs` and `lint`'s
  `fence()` run the same `cargo tree` arguments against the same 27
  names, and a grid game's CI runs both. The list is kept three times:
  that test, `NEVER` in `lint.rs`, and `devices` in `tools/layers.ron`
  (without the engine's crates and the luck). Two engine tests only keep
  the copies equal, and the copy in a made game never learns of a device
  crate added later. ADR-0032 §4 chose a test in the game because it
  added no gate; `lint` didn't exist yet.
- **CI proves the fence twice.** In `ci.yml`'s `templates` job, the step
  *shuyi lint finds what breaks the game's code* and the step *The rules
  crate's fence holds* each add a `breaks_the_rules` function to the made
  game's rules crate, and `shuyi-ui` under it. The first counts four
  SH2103 findings and checks the SH2104 one; the second greps clippy's
  four messages and the layers test's.
- **`lint` reads the checks' printed lines back.** `check_keys::run` and
  `check_text::run_names` return `Vec<String>` of `file:line: what`, and
  `lint`'s `reported` splits each string to find the file and line. A
  change to how `check-keys` prints a line would lose `lint`'s place with
  no test failing.
- **`lint` drops a note of `check-text`'s.** `check_text::verdict` says
  "under the N allowed: lower `check_text.max_literals` in shuyi.ron to
  M" when a game has fewer literals than its cap. `lint` compares
  `hits.len() > rules.max_literals` itself and never says it.

`check-keys` stays a gate of its own beside `lint`. With no `check_keys`
part in `shuyi.ron`, `lint` records a limit and passes, while `cargo
shuyi check-keys` fails (`project.part` in `crates/cli/src/lib.rs`); the
`shuyi-gates` skill gives that as the reason CI runs both.

Amended 2026-12-22 (audit): `check-keys` stays in a game's gates, a fence
`lint` couldn't check is a finding, and the template's `tests/layers.rs`
goes.

## Nick input

None.

## Scope

**In:**
- **`lint` never passes a fence it couldn't check.** For each package
  `rules:` names, a finding, and so `ok: false`, when:
  - the crate doesn't compile: the compiler's file, line and message
    (`compile_error` finds the place already);
  - clippy fails with no compiler message (an unknown package, no clippy
    component): on `shuyi.ron`, with `last_line` of its stderr; for a
    package cargo can't find, the message names the `rules` entry and the
    workspace's packages;
  - `cargo tree` fails: the same. A package both commands refuse for one
    reason gives one finding, not two;
  - it has no `clippy.toml` with the bans, or its `lib.rs` doesn't deny
    float arithmetic: naming the missing file or line, and 3746's way to
    get it.

  These findings get a problem code of their own, the next free `SH21nn`
  (`fence-unchecked`), with its row in `codes.rs` and its page in
  `crates/cli/errors/`: SH2103's help is about banned types. The findings
  of `check-keys` and `check-text` stay in the answer. Cargo not starting
  at all stays the failed answer it is, with SH1003.
- **What still passes:** clippy exits non-zero for other lints because of
  `-D warnings`, with messages and no fence finding. `lint` leaves those
  out on purpose, as today. A part `shuyi.ron` lacks stays a limit.
- **The template's `tests/layers.rs` goes.** `lint` is the one check of a
  game's layers. Also:
  - delete `the_crates_never_under_the_rules_are_the_templates`
    (`lint/tests.rs`), and replace
    `a_new_games_rules_test_keeps_a_copy_of_the_devices`
    (`crates/xtask/src/layers.rs`) with one that finds each of
    `tools/layers.ron`'s `devices` in `NEVER`'s source;
  - change what names the file: the grid stage's
    `crates/rules/AGENTS.md`; `crates/cli/src/template/tests.rs` and
    `plans.golden`; `lint.rs`'s module and `NEVER` docs;
    `crates/cli/errors/SH2104.md`; `skills/shuyi-gates` and
    `skills/shuyi-stage-grid`; the comment in `tools/layers.ron`;
    `docs/README.md`'s device crates row; ADR-0060's sentence;
  - amend ADR-0032 §4 (the `write-adr` skill): a game's layers are
    checked by `lint`, which runs in its CI and in its `AGENTS.md`'s fast
    checks.
- **One proof in CI.** The *shuyi lint finds …* step also checks, with
  `jq` over `lint.json`, that its four SH2103 messages name the
  disallowed `HashMap`, `f32` and `Instant::now` and the float
  arithmetic. The step *The rules crate's fence holds* goes whole.
- **Findings as data:** `check_keys::run` and `check_text::run_names`
  return a list of `Hit { file, line: Option<usize>, message }`, and
  their commands print them as today, byte for byte. `lint` maps them to
  `Finding`s with no string parsing. `reported` stays only for an error
  reading a file, if one is still a string.
- **From 2570 (done):** its hits (a keymap name after press, hit, tap or
  hold) come out of `scan_rust`, `scan_ron` and `scan_dlg` like the rest.
  It added no `lint` test, so this ticket adds one: a `.ron` string
  "Press Tab to switch" is a finding with its file and line.
- **`lint` uses `check_text::verdict`**: an over-the-cap count gives the
  findings as today, and the under-the-cap note becomes one of the
  answer's `limits`.
- `docs/contract.md`'s `lint` section says what fails it now, and the
  notes have a `Behaviour:` line: a game whose rules crate can't be
  checked, or has no fence, fails `lint` from then on.
- **From 3746 (done):** `shuyi add rules` writes the fence into a game,
  so the finding for a missing fence names it, and the grid part's files
  for a crate that is already there. The command also writes
  `crates/rules/tests/layers.rs` from the grid part, and its "already
  there" check (`wired`, `crates/cli/src/contract/add/rules.rs`) looks
  for it: take both out with the file.
- **Either order with 4028:** if 4028 is done, the one CI step also
  breaks the rules with a `sort_unstable_by_key` and counts five SH2103
  findings; if not, it counts four (4028 adds the fifth). The `NEVER`
  test reads `devices` in `tools/layers.ron` either way: 4028's list holds
  clippy's types and methods, not crates.
- **Either order with 2033:** if 2033 is done, its test keeps every copy
  of a new game's gates equal to the `gates` job of the template's
  `ci.yml`: this ticket changes no command in that list (`check-keys`
  stays), so check that the test still passes; if not, nothing to do
  (2033 writes its test on the lists as they are).
- **Either order with 2771:** if 2771 is done, the hex part's copy of
  `tests/layers.rs`, and the test in `crates/xtask/src/layers.rs` that
  keeps it equal, go with the grid part's, and its rules crate is named in
  `rules:`; if not, nothing to do (2771 copies no `tests/layers.rs`).

**Out (do not do):**
- the list of a new game's gates, `check-keys` among them (2033 tests the
  list, 4085 renames `lint`'s step);
- a rules crate or a fence in a `blank` game, which has none (`lint`
  records a limit there);
- changing what the checks look for, but for the missing fence above;
- `lint` failing when `shuyi.ron` lacks a part;
- `check-keys` and `check-text` on the engine's own code (2006, done).

## Implementation steps

1. Read `crates/cli/src/contract/lint.rs` and its tests,
   `check_keys.rs`, `check_text.rs`, `lib.rs` (the `check-keys` and
   `check-text` arms) and `ci.yml`'s `templates` job.
2. `Hit` for `check_keys::run` and `check_text::run_names`, test first:
   the commands' output is unchanged, and `lint` gets the file and line
   with no parsing.
3. `lint` calls `check_text::verdict`; a test for the note as a limit.
4. The unchecked fence as findings, with the code, its page and the
   tests below.
5. Then delete `tests/layers.rs`, and change what names it. Do it after
   step 4: until `lint` fails on a failed `cargo tree`, the test covers a
   case `lint` doesn't.
6. The CI steps, the skills and the ADR. Run the templates job's commands
   locally for `grid` and `blank` (the `run-gates` skill's templates
   section).

## Acceptance criteria

- [ ] `lint` fails, with a finding, on a rules crate with an E0425 (its
      file and line), a misspelt `rules:` package, a clippy that isn't
      installed and a failing `cargo tree`. Findings of `check-keys` in
      the same run are still listed.
- [ ] A game with a hand-made rules crate holding an `f64` product fails
      `lint`, with a finding for the missing fence. The grid template's
      own crate gives none.
- [ ] A rules crate that breaks only an ordinary clippy lint still passes
      `lint`.
- [ ] A new grid game has no `crates/rules/tests/layers.rs`, no file
      outside `tickets/` and the ADRs' history names it, and adding
      `shuyi-ui` under its rules gives SH2104 in `lint.json`.
- [ ] `ci.yml` injects the fence's breaks once, and the lint step checks
      the four messages.
- [ ] A device crate added to `tools/layers.ron` and not to `NEVER` fails
      a test.
- [ ] `lint` no longer parses `check-keys`' or `check-text`'s findings,
      and on a game with fewer literals than its cap it has the
      `max_literals` note in `limits`.
- [ ] All gates in the `run-gates` skill pass, the `templates` job too.

## Tests required

- Unit: each unchecked fence as a finding, over `FakeCargo` (this
  rewrites `a_cargo_that_fails_is_a_limit_…`); other lints' messages
  passing; one finding for a package both commands refuse; `lint`'s file
  and line for a `check-keys` and a `check-text` finding; the
  under-the-cap note; `check-keys`' and `check-text`'s printed lines
  unchanged.
- Unit: with no `check_keys` part, `lint` passes with the limit and
  `check-keys` fails: the reason a game's CI runs both.
- Integration: CI's `templates` job (grid and blank).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
