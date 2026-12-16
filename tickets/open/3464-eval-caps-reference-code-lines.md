---
id: "3464"
title: "cargo xtask eval-lines: each eval reference's code lines over its template, capped in tools/eval-lines.ron and checked in CI, lowered and never raised"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3464 — The eval's references have a line cap

## Context

"Few lines" is half the end goal (2524, `docs/decisions.md`
2026-10-19). For the template a game starts from, it is a number CI
checks: `cargo xtask template-lines --check` caps the `blank` template's
code at 220 lines (`tools/line-budget.ron`, 2512), and the cap is
lowered, never raised (`AGENTS.md` rule 6). For the games the eval
asks for there is no such number. `cargo xtask eval-reference --all`
(3421, `crates/xtask/src/eval/reference.rs`) reports each reference's
`lines_added` in CI's summary, counted with `git diff --no-index` over a
fresh `shuyi new`, which counts tests and data with code. Nothing fails
when a reference grows.

The outside review of 2026-11-28 (2873's *Context*) found Snake's
reference at about 1,300 lines of game code. 2921 measures where they
go and sets a target. This ticket makes today's number a cap, so every
engine change that should shorten a game shows it, and no change
lengthens one unnoticed.

What exists (`origin/main`, `049b8cf6`):

- `crates/xtask/src/template_lines.rs`: `kind_of`, `count`,
  `count_files`, `composed` (the template's files without running
  `shuyi new`), `parse_budget`, `rounded` (up to a multiple of 10) and
  `check` (over the cap fails; 10 or more under fails and names the
  number to lower it to).
- `evals/tasks/*.ron`: `box-pushing`, `platformer`, `snake` and
  `tic-tac-toe`, each with a `template` and a `reference`
  (`Project(<path>)` or an overlay in `evals/references/`), and
  `unmeasured`/waiting tasks that `--all` skips.
- CI's `tickets` job runs `template-lines --check --summary` (`ci.yml`,
  about line 1534).

**Either order with 2787:** if 2787 is done, snake's row is counted over
the `arcade` template its task then names; if not, over `blank`, and
2787's PR sets snake's row to its count over `arcade` (the check names
the number).

**From 2921 (done):** copy its targets
(`docs/research/2921-where-snakes-lines-go.md`, *The target*) into the
comments above the rows. They are counted by `template_lines::count`,
code only: snake about 410 code lines over the `arcade` base with every
change the research names in place (about 510 over `blank` without the
arcade part; about 898 today); box-pushing about 920 of its 971;
tic-tac-toe none (no group of the research is in its own lines).

Measured again on 2026-12-16 by 2921's script: Snake 780 code lines
(`src/`, `build.rs`, `examples/tools.rs`; 96 of them the playtest 2164
added), the box pusher (`site/tutorial/10-ship`) 975. An outside review
of 2026-12-16 compared the smoke run's +2,738 with the reference's
1,980; 4041 counts the agent's side the same way as this ticket counts
the references'.

## Nick input

None.

## Scope

**In:**
- `tools/eval-lines.ron`'s header comment names the open tickets that
  lower each row: snake 3274, 2787 and 4042; box-pushing 3274, 3762,
  4043 and 4125. Each of those, landing second, lowers its row:
  - **Either order with 4041:** if 4041 is done, `eval-lines` counts
    with the same `template_lines` call the grade's `code` uses, and
    the smoke skill's *lines* bullet reads this command; if not,
    nothing to do (4041 falls back to `template-lines`).
  - **Either order with 4042:** if 4042 is done, snake's first cap is
    its count after it; if not, nothing to do (4042 lowers the row).
  - **Either order with 4043:** if 4043 is done, box-pushing's first
    cap is its count after it; if not, nothing to do (4043 lowers it).
  - **From 4124 (done):** box-pushing's first cap is its count after
    it: `action_set!` and `KeyBindingsScreen::all` took the reference's
    code lines from 975 to 898 (`template-lines site/tutorial/10-ship`).
  - **Either order with 4125:** if 4125 is done, box-pushing's first
    cap is its count after it; if not, nothing to do (4125 lowers it).
    **From 4123 (done):** 4123 built the engine's `LevelSelect` and left
    the reference's `levels.rs` and `progress.rs` to 4125.
- `cargo xtask eval-lines [--check] [--summary <file>] [--json]`, in
  `crates/xtask/src/eval/lines.rs`: for each task `eval-reference --all`
  would grade, the reference's code lines (Rust outside `tests/` and
  `#[cfg(test)]`, by `template_lines`'s counter) less its base's, the
  base made with `template_lines::composed` for the task's template. It
  builds and runs nothing.
- `tools/eval-lines.ron`: one row per task, `(task: "snake", code: N)`,
  with a header comment saying how it is counted and that rows are
  lowered, never raised. Each `N` is today's count rounded up with
  `rounded`.
- `--check`: a task over its row fails, naming it; one 10 or more under
  fails and names the number to lower it to (`template_lines::check`'s
  rule); a task with no row, or a row with no task, fails.
- CI: the `tickets` job runs `cargo xtask eval-lines --check --summary
  "$GITHUB_STEP_SUMMARY"` beside `template-lines`.
- `evals/README.md` and `docs/README.md` name the command and the file.

**Out (do not do):**
- Counting data files or tests (the eval's own `lines_added` stays as
  it is, for what it measures).
- Shortening any reference (2921's follow-ups).
- A cap on what a real agent writes (2525).

**Estimated size:** about 600 lines (code 300, tests 250, docs 50).

## Implementation steps

1. Read `template_lines.rs` and its tests, `eval/reference.rs` and
   `eval/task.rs`.
2. Write `eval/lines.rs`: list the gradable tasks as `--all` does, lay
   an overlay reference over the composed base or read a `Project`
   reference where it is, count both, subtract.
3. Reuse `parse_budget`'s approach for `tools/eval-lines.ron` (a list
   of rows) and `check`'s rule; move shared code into a function both
   call, not a copy.
4. Wire the command in `crates/xtask/src/main.rs` and the CI step.
5. Run it, write today's rows, and run the gates.

## Acceptance criteria

- [ ] `cargo xtask eval-lines` prints each task's code lines over its
      base, and `--json` the same as data.
- [ ] `tools/eval-lines.ron` has a row for each gradable task, each at
      today's count rounded up to a multiple of 10 (the counts in the
      completion notes).
- [ ] `--check` fails a task over its row, one 10 or more under it
      (naming the new number), a task with no row and a row with no
      task, and passes the tree.
- [ ] CI's `tickets` job runs it, with its table in the job summary.
- [ ] No counting code is copied from `template_lines.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the subtraction over a small base and reference; overlay and
  `Project` references; each failure of `--check`; the rows' parser.
- Snapshot / integration: `eval-lines --check` on the tree passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
