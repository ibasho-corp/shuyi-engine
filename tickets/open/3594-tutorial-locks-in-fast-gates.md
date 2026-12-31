---
id: "3594"
title: "`gates --fast` runs the quick document checks, and a failure the branch caused is answered at once"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3594 — `gates --fast` runs the quick document checks

## Context

Each tutorial step under `site/tutorial/NN-*/` is a game with its own
`Cargo.lock`, which locks the engine's crates by path, `shuyi-cli`
included; `site/tutorial-steps/locks/` keeps the copies the steps are
made from. CI's `tutorial`, `exercises` and `tickets` jobs read them
`--locked`. A new dependency of an engine crate makes every one of them
stale, and those three jobs fail.

2073 added the gate that finds this in seconds: `tutorial locks` in
`crates/xtask/src/gates.rs` runs `cargo metadata --locked` in each step,
and only when `touches_tutorial_locks` matches the diff: a manifest or
lock of the engine's crates or the root, or a file under `site/tutorial/`
or `site/tutorial-steps/`.
But it isn't one of `--fast`'s gates (no `.fast(…)`), and the local run
is `--fast` alone (ADR-0166, the `run-gates` skill): it never runs before
a push. So the same failure reached CI three times in a fortnight:

- 3804 (#767), new font crates in `shuyi-assets`;
- 2118 (#761), `shuyi-procgen`;
- 3434 (#788), `sha2` in `shuyi-cli`: `tutorial (1/2)`, `exercises`
  and `tickets` failed with "cannot update the lock file … because
  --locked was passed", fixed by a second push that refreshed the locks.

The fix that held before (2073's gate) lives in a run nobody makes
locally. This ticket puts it in the run everyone makes.

**The document checks have the same gap** (audit of 2026-12-21). In
`gates.rs`, neither `tickets' checks` nor `site` has a `.fast(…)`. Of 51
sampled PRs, 19 had a CI run that failed on `check-book` (9), `check-links`
(6), or `check-context`, `changelog` or `docs-rules`. They cost almost
nothing here: `check-links` 4.1 s cold, `docs-rules` 0.6 s, `changelog`
0.5 s, `check-context` 0.4 s and `check-book` 0.35 s. The audit of
2026-12-22 counted commits in the 40 PRs from #1080 to #1121: 7 PRs had
one that brought a text back under its word or byte cap, and 3 had one
that took a ticket's number out of rustdoc, which `check-links` refuses
too. A book page classes as `code`, so each trimmed sentence after the PR
opens runs every code job again.

**A failed gate runs twice.** `claims_of` (`gates.rs:1325`) always calls
`base_keys`, which checks out `origin/main` and runs the same gate there, to
say whether the base fails too. When the failure names a file the branch
changed, the answer is known and the second run is wasted.

Amended 2026-12-22 (audit): each document check has its trigger, and the
clause about xtask's light build is gone.

## Nick input

None.

## Scope

**In:**
- `tutorial locks` gets `.fast(Fast::Yes)`, keeping its `Local::When`
  rule, so `--fast` runs it only when `touches_tutorial_locks` matches
  (a manifest or lock that can make a step's lock stale, or a file under
  `site/tutorial/` or `site/tutorial-steps/`), and says "not needed"
  otherwise.
- Its failure prints the existing hint (the refresh loop and
  `cargo xtask tutorial-steps --locks`).
- `--fast`'s list in the `run-gates` skill (its *Before a push* and the
  gates' table) and its `reference/hooks.md` name it, as they name
  the `tutorial steps` gate.

- **The document checks in `--fast`,** all five. `gates` runs each as its
  own program (`spawn` in `gates.rs`), so none builds anything. Each runs
  on a trigger (`Fast::IfTouches`, so the full run still runs it always)
  and says "not needed" otherwise:

  | Check | Runs when the diff touches |
  | ----- | -------------------------- |
  | `check-links` | anything: it reads every Markdown file and the comments of `crates/` and `examples/`, and a file removed breaks a link to it |
  | `check-book` | `site/content/learn/`, `site/tutorial/`, `tools/book-budget.ron` |
  | `check-context` | a path of `tools/context-budget.ron` or that file, `templates/`, `skills/`, `crates/xtask/src/gates.rs` |
  | `changelog` | `tickets/done/`, `site/content/news/intro/`, the root's `Cargo.toml` |
  | `docs-rules` | anything: `tools/docs-rules.ron`'s own triggers decide |

  Check the table against what each command reads before writing it.
  Without `--pr-branch`, `docs-rules` only warns of a missing line; that
  stays, as the ticket may still be open.
- **One run of a failure the branch caused:** when the failed gate's text
  names a file the branch changed, `claims_of` doesn't call `base_keys`, and
  the row says the branch changed that file.

**From 3989 (done):** `check-book` and `check-context` fail a text over its
cap only on the branch that grew it, and need no change here.

**Either order with 4209:** if 4209 is done, put these checks in its
concurrent run; if not, 4209 takes them with the other fast gates.

**Either order with 4296:** if 4296 is done, the steps keep no lock and
the `tutorial locks` gate is gone: drop its part of this ticket (the
first three **In** bullets, steps 1 and 2, the first three acceptance
boxes) and keep the document checks and the single run of a failure; if
not, do all of it, and 4296 takes the gate out of `--fast` again.

**Out (do not do):**
- Running the gates at the same time (4209), and building the site.
- Refreshing the locks by itself (a gate reports; the hint says how).
- `fuzz/Cargo.lock` and `tools/export-check/lune-cafe/Cargo.lock`: no
  CI job reads them `--locked` against the engine's crates today.
- Changing CI's jobs.

**Estimated size:** about 350 lines (code 150, tests 170, docs 30).

## Implementation steps

1. In `crates/xtask/src/gates.rs`, add `.fast(Fast::Yes)` to the
   `tutorial locks` gate.
2. Update the tests in `crates/xtask/src/gates.rs` that list `--fast`'s
   gates or their plans, and add one: with a changed
   `crates/cli/Cargo.toml`, or a file under `site/tutorial/`, the gate
   is planned in `--fast`; with only a `.rs` file under `crates/`
   changed it is "not needed".
3. Split the five document checks out of `tickets' checks` and `site` as
   gates of their own, `check-links` and `docs-rules` with `Fast::Yes`, the
   others with a `Fast::IfTouches` rule. `check-context --write` writes the
   `run-gates` skill's table.
4. In `claims_of`, compare the files named in the output with the branch's
   changed files before `base_keys`.
5. Time `--fast` warm before and after, on a diff that touches a book page.
6. Update the `run-gates` skill and its `reference/hooks.md` (the pre-push hook's
   list of gates) to name it.

## Acceptance criteria

- [ ] `cargo xtask gates --fast` on a diff that changes
      `crates/cli/Cargo.toml` runs `tutorial locks`, and fails when a
      step's lock is stale, printing the refresh hint.
- [ ] On a diff `touches_tutorial_locks` doesn't match (a `.rs` file
      under `crates/` alone), its row says "not needed"; one that changes
      a file under `site/tutorial/` runs it.
- [ ] A test in `crates/xtask` holds both.
- [ ] `--fast` refuses a broken Markdown link, a book page over its word
      cap and a ticket's number in a crate's rustdoc. A test plans the
      check for each of the three diffs, the last one a `.rs` file alone;
      the notes show each one fail by hand.
- [ ] The full `gates` run still runs all five on any diff.
- [ ] A fake gate whose failure names a changed file runs once; one whose
      failure names no changed file still runs on `origin/main`.
- [ ] The notes give `--fast`'s warm time before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the gate's plan under `--fast` for a manifest change and for a
  `.rs`-only change; each triggered document check's plan for a diff that
  touches what it reads and one that doesn't; the fake gate's run count.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
