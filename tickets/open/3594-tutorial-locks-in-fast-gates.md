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
0.5 s, `check-context` 0.4 s and `check-book` 0.35 s.

**A failed gate runs twice.** `claims_of` (`gates.rs:1339`) always calls
`base_keys`, which checks out `origin/main` and runs the same gate there, to
say whether the base fails too. When the failure names a file the branch
changed, the answer is known and the second run is wasted.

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

- **The document checks in `--fast`:** `check-links`, `check-book`,
  `check-context`, `changelog` and `docs-rules` each run when the diff
  touches what they read, and say "not needed" otherwise. Check first which
  of them xtask's light build (no `engine` feature, ADR-0236) can run. One
  that can't stays out of `--fast`, and the notes say so: `--fast` must
  never build the engine for them.
- **One run of a failure the branch caused:** when the failed gate's text
  names a file the branch changed, `claims_of` doesn't call `base_keys`, and
  the row says the branch changed that file.

**Either order with 3989:** if 3989 is done, `check-book` and
`check-context` follow its rule with no change; if not, nothing to do.

**Either order with 4209:** if 4209 is done, put these checks in its
concurrent run; if not, 4209 takes them with the other fast gates.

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
   gates of their own with a `Local::When` rule each, in the light build.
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
- [ ] `--fast` refuses a broken Markdown link, and a book page over its word
      cap, before the push (a test for each).
- [ ] A fake gate whose failure names a changed file runs once; one whose
      failure names no changed file still runs on `origin/main`.
- [ ] The notes give `--fast`'s warm time before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the gate's plan under `--fast` for a manifest change and for a
  `.rs`-only change; each document check's plan for a diff that touches
  what it reads and one that doesn't; the fake gate's run count.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
