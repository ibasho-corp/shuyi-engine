---
id: "2033"
title: "One list of a new game's gates: the template's ci.yml, a test that every copy matches it, and `verify` back in the copies that lack it"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2033 — One list of a new game's gates, a test that every copy matches it, and `verify` back in the copies that lack it

## Context

Found by an analysis of the engine for areas that do the same job twice
(2026-10-28). A game made with `shuyi new` runs a list of gates that is
written by hand in several places, and no test compares any two of them.

**The full list** is the `gates` job of the template's
`templates/shuyi-default/base/.github/workflows/ci.yml`, from `cargo fmt
--all --check` on. Eight commands today: `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo
test --workspace --locked`, `cargo shuyi verify`, `cargo shuyi check`,
`cargo shuyi check --target all`, `cargo shuyi check-keys` and `cargo
shuyi lint`. (`cargo shuyi check-leaks` after them runs only in a game
with private files.)

**The fast list**, for before a push, is the code block under *The
gates* in the template's `base/AGENTS.md`: `fmt`, `lint`, `clippy -p
<crate>`, `test -p <crate>` and `verify`.

The copies have drifted already. `verify` was added to the full list,
to the root `ci.yml`'s `templates` job and to step 3 of
`skills/shuyi-gates/SKILL.md`. It is missing from:

- `crates/xtask/src/gates.rs`: the local gates `templates (grid)` and
  `templates (blank)`, so a broken `play.ron` passes the local run of
  the `templates` job and fails in CI;
- `.claude/skills/run-gates/reference/templates.md`, the same commands
  for a person;
- `skills/shuyi-gates/example.ron`, whose header says "every gate of the
  game's CI passes";
- a sentence of `docs/contract.md` (*CI with the gates*, on `shuyi new`).

`GATES` in `crates/xtask/src/eval/task.rs`, the agent eval's `Gates`
check, is the full list less `cargo shuyi check`, `check --target all` and
`verify`. Each of those is or becomes a check kind of its own (`Check`,
`Targets`, and 4567's `Verify`), so `GATES`' commands don't change here.
Its doc comment still names `AGENTS.md`, and
`crates/xtask/src/eval/tests.rs` pins `GATES.len()`.

Amended 2026-12-22 (audit): the source is the template's `ci.yml`, as
`AGENTS.md`'s block is now the fast list, this ticket puts `verify` back
in the copies that lost it, and the eval's `verify` is 4567's.

## Nick input

None.

## Scope

**In:**
- **`cargo shuyi verify` in the copies that lack it**, after the tests,
  as `ci.yml` has it: the two gates of `gates.rs`,
  `reference/templates.md` and `example.ron`. `contract.md`'s sentence
  stops listing the commands and names the template's `ci.yml`.
- **The pinned count** in `crates/xtask/src/eval/tests.rs`
  (`assert_eq!(GATES.len(), 5)`) goes: rule 8's comparison replaces it.
- **One test,** `every_copy_of_a_new_games_gates_is_the_templates_list`,
  in `crates/cli/src/template/tests.rs`. It builds the `blank` and
  `grid` games' plans (`built_in_plan`, read with `text_of`), and reads
  the repository's files from `concat!(env!("CARGO_MANIFEST_DIR"),
  "/../..")`, as `crates/cli/src/contract/codes/tests.rs` does. Before
  comparing, each command is trimmed and loses any `--locked`. It
  checks:
  1. **the full list:** each made game's `ci.yml`, `gates` job: the
     `run:` commands from `cargo fmt --all --check` on, less a step with
     an `if:` (`check-leaks`). Both games give the same list;
  2. **`AGENTS.md`:** each command of the first code block after `## The
     gates`, with `-p <crate>` read as `--workspace`, is in the full
     list;
  3. **the root `ci.yml`, `templates` job:** every `run: |` block with a
     line that is exactly `cargo shuyi check` (at least one). Its
     `cargo` lines, less the job's own extras, are the full list. The
     extras are named in the test: `cargo generate-lockfile`, `cargo
     shuyi verify --json > verify.json`, `cargo shuyi check-skills
     .claude/skills` and `cargo shuyi doctor`;
  4. **`crates/xtask/src/gates.rs`:** in each `templates (…)` gate, the
     commands run in the made game (the text from `cargo` on), less the
     same extras, are the full list;
  5. **`reference/templates.md`:** its first code block's lines after
     `cd `, less the same extras, are the full list;
  6. **`skills/shuyi-gates/SKILL.md`:** step 3's block is the full list
     (add its missing first line, `cargo fmt --all --check`), and step
     2's block is `AGENTS.md`'s without `cargo shuyi lint`, which step 1
     runs;
  7. **`skills/shuyi-gates/example.ron`:** the `Cargo(args: [...])` and
     `Shuyi(args: [...])` steps after the last `Edit(`, as commands, are
     the full list with `cargo shuyi lint` moved first;
  8. **`GATES`:** its commands are the full list without `cargo shuyi
     check`, `cargo shuyi check --target all` and `cargo shuyi verify`,
     each a check kind of its own (`Check`, `Targets`, 4567's `Verify`).

  A failure names the file, gives both lists, and says the template's
  `ci.yml` is the list and the copy changes to match it.
- **The readers are small private functions** in the tests module, line
  by line. No new dependency.
- **Comments** that name the source and the test: above *Run its gates*
  in the root `ci.yml`, in `reference/templates.md`, and at `GATES`
  (whose doc comment names `AGENTS.md` today). The root `ci.yml`'s
  `perspectives` job runs neither `verify` nor `check --target all`: its
  comment says so, and that the `templates` job runs the full list.
- **Either order with 2374:** if 2374 is done, the `templates` job has a
  step "An eight-way grid game passes its gates" with no `cargo shuyi
  check` line, so rule 3 doesn't read it: nothing to do; if not, nothing
  to do either.
- **Either order with 2527:** if 2527 is done, the soak is a check of
  grid games only, in files only the grid stage writes (its own
  workflow and `crates/rules/AGENTS.md`), and the root job runs it in
  its grid-only step, after "Run its gates". None of the rules reads
  those: check the test passes; if not, nothing to do (2527 adds the
  soak by these rules).
- **Either order with 2552:** if 2552 is done, its module's lines are in
  a `run:` block and a code block of their own: check that rule 3
  doesn't read that block (it has no `cargo shuyi check`) and rule 5
  reads only the game's block; if not, nothing to do (2552 keeps its
  lines apart).
- **For the game:** no API change (ADR-0038 §6: no `Breaking:` line). No
  template file changes, so no made game changes.
- **Either order with 2543:** if 2543 is done, `check-keys` still stands
  in the `gates` job's list, so the test here is written on that list as
  it is; if not, write the test on today's lists, and 2543 checks that it
  still passes.

**Out (do not do):**
- Changing which gates a game runs.
- The eval's `Verify` check and tic-tac-toe's `play.ron` (4567 does
  them).
- Writing the copies from the source (a generator, or an include): the
  copies are workflows, Rust, Markdown and RON, read by people and
  agents as they are. The test is enough.
- Failing a graded game that has no `play.ron`: the box-pushing
  reference has none, and 2881 writes the book's.
- The engine's own gates (the rest of the `run-gates` skill, and CI's
  other jobs).
- Other skills' examples that run some of the same commands
  (`shuyi-input`, `shuyi-screen`, `shuyi-ship`): they run what their
  skill teaches, not the gate list.
- An `xtask` check instead of the test: only `shuyi-cli` composes a
  template's plan, and its tests already read the repository's files.

## Implementation steps

1. Read `crates/cli/src/template/tests.rs` (`built_in_plan`, `text_of`)
   and the places in Context.
2. Write the readers as private functions in that tests module, each
   with a unit test on a short sample: a workflow job's `run:` commands,
   a job's `run: |` blocks with a `cargo shuyi check` line, a Markdown
   code block under a heading, a `gates.rs` gate's steps, the example's
   steps after the last `Edit(`, `GATES`' strings, and `command(line)`
   (trimmed, with `--locked` dropped).
3. Write `every_copy_of_a_new_games_gates_is_the_templates_list` with
   rules 1–8, and see it fail on the copies Context names.
4. Settle the either-order clauses above with what is done.
5. Add `verify` to the copies, fix `eval/tests.rs`, `contract.md` and
   the comments, `GATES`' doc comment among them.
6. Run `cargo test -p shuyi-cli --lib template` and `cargo test -p
   xtask eval`. Then edit one copy by hand (not committed) and see the
   test fail naming that file.
7. Run the gates.

## Acceptance criteria

- [ ] `cargo test -p shuyi-cli --lib template` runs
      `every_copy_of_a_new_games_gates_is_the_templates_list`, and it
      passes.
- [ ] Removing a command from any one copy, by hand and not committed,
      makes that test fail with a message naming the file.
- [ ] `git diff main --stat -- templates` is empty.
- [ ] `cargo shuyi check-skills skills --tickets tickets/open` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`shuyi-cli`, `template::tests`): each reader of step 2 on its
  sample: a block after another heading isn't read; a `--locked` is
  dropped; a `run:` before `cargo fmt` is skipped; a step with an `if:`
  is skipped; a block with no `cargo shuyi check` line is skipped.
- Unit: `every_copy_of_a_new_games_gates_is_the_templates_list` on the
  real files.
- Unit (`xtask`, `eval::tests`): the planned steps still pass with the
  pinned count gone.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
