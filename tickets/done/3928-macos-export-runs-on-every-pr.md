---
id: "3928"
title: "The macOS export runs on pushes to `main` only, as meant: no matrix `include` adds back what its `exclude` drops, and check-pins refuses one that does"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3928 — The macOS export runs on pushes to `main` only, as meant: no matrix `include` adds back what its `exclude` drops, and check-pins refuses one that does

## Context

CI's `export` job (`.github/workflows/ci.yml`, `export:`, ticket 3004)
is meant to export `windows`, `linux` and `web` on every pull request
and `macos` only on pushes to `main`: the comment above the job says so,
and so does ADR-0058 §7. The matrix says it with an `exclude`:

```yaml
target: [windows, linux, web, macos]
exclude: ${{ github.event_name == 'push' && fromJSON('[]') || fromJSON('[{"target":"macos"}]') }}
include:
  - target: windows
    host: windows
  - …
  - target: macos
    host: macos
```

But GitHub applies a matrix's `include` after its `exclude`, and an
`include` entry that matches no combination left is added as a new one.
So on a pull request the `exclude` drops `macos`, and the `include`
entry `target: macos` adds it straight back. Every pull request that
changes code runs `export (macos)`:

- on PR #860 (CI run 48717782882, 2026-12-11) it waited 21 minutes for
  one of the account's five macOS runners and then ran 14.5;
- `bench` needs the whole `export` matrix, so it started at 05:39:04,
  three seconds after `export (macos)` ended, 26 minutes after the
  packages it reads were made (3926, written in #865, has that chain);
- run 48719665691 (a pull request) has an `export (macos)` job too.

Nothing checks a matrix's `include` against its `exclude`. The class is
every workflow matrix whose `include` names a combination its `exclude`
drops; on 2026-12-11 `ci.yml`'s `export` is the only matrix with an
`exclude` in the root's and the templates' workflows (`grep -rn
"exclude:" .github/workflows templates`).

## Nick input

None.

## Scope

**In:**
- **The fix.** The `export` matrix's `include` keeps only what a target
  can't say by itself: `linux`'s `container` (the sniper image, the line
  `contract/new/tests.rs` reads) and `web`'s `host: linux`. Its caller
  gives `host: ${{ matrix.host || matrix.target }}`. No `include` entry
  names `macos` or `windows`, so nothing adds back what the `exclude`
  drops.
- **The guard** (rule 14), a seventh check of `cargo xtask check-pins`,
  which already walks every workflow folder (`crates/xtask/src/pins.rs`,
  `check_workflows`): for each job's `strategy.matrix`, the entries its
  `exclude` drops are its list's mappings or, when it is an expression,
  every mapping in a `fromJSON('…')` literal in it; an expression with
  none fails as unreadable. An `include` mapping that gives every key of
  a dropped entry that entry's value fails, naming the file, the job,
  both entries and this ticket. What it can't read fails too, rather
  than passing: an `exclude` expression that may give anything beyond
  its literals, a listed `exclude` entry holding an expression, an
  `include` that is an expression, or an `include` value that is an
  expression on a key a dropped entry has.
- The comment above `export:` says why the hosts come from the target.

**Out (do not do):**
- `bench`'s `needs`: 3926 (written in #865).
- What the macOS leg checks, or running it on pull requests on purpose.
- Moving the check into `cargo xtask check-workflows` (3923, written in
  #865, creates that gate); it stays in `check-pins` until a ticket moves it.

## Implementation steps

1. `crates/xtask/src/pins/matrix.rs`: `check(display, text) ->
   Vec<String>` over one workflow's YAML (`serde_norway`), the rule of
   Scope, and its tests; `pins::run` calls it for every workflow file,
   and the module's header lists it as check 7.
2. `ci.yml`'s `export`: the `include` and `host:` of Scope, and the
   comment.
3. Run `cargo xtask check-pins` and the tests of `xtask` and of
   `shuyi-cli`'s `contract::new` (the sniper line).
4. On this PR's run, check that no `export (macos)` job ran.

## Acceptance criteria

- [x] On this PR's CI run, `export` runs `windows`, `linux` and `web`,
      and no `export (macos)` (the run in the notes).
- [x] `export (linux)` still builds in the sniper image, and
      `export (web)` on Linux.
- [x] `check-pins` fails the matrix as it was (an `include` entry
      `target: macos` beside an `exclude` expression dropping it), and a
      static `exclude` list with an `include` adding its entry back, and
      an `exclude` expression it can't read; it passes the fixed matrix,
      an `include` that only adds keys to a combination, and a matrix
      with no `exclude` (tests).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`pins/matrix.rs`): the cases of the third criterion.
- CI: this PR's run (step 4).

## Completion notes

- **The fix.** `ci.yml`'s `export` matrix keeps an `include` only for
  what a target can't say by itself: `linux`'s sniper `container` and
  `web`'s `host: linux`. The caller passes `host: ${{ matrix.host ||
  matrix.target }}`, so `windows` and `macos` need no entry, and no
  entry adds back the `macos` leg the `exclude` drops on a pull request.
  The comment above the job says why.
- **The guard.** `check-pins` has a seventh rule
  (`crates/xtask/src/pins/matrix.rs`), run over every workflow file
  `check-pins` walks (the root's and the templates'). It reads what an
  `exclude` drops, from its list or from the `fromJSON('…')` literals of
  its expression, refuses an expression it can't read, and refuses an
  `include` entry that gives every key of a dropped entry its value. On
  `main`'s `ci.yml` it fails: "job `export`: the matrix's `include`
  entry {host: macos, target: macos} adds back {target: macos}, which
  its `exclude` drops"; on the fixed one it passes. Fourteen unit tests
  cover the criterion's cases and, after the review of #866, what the
  rule can't read: an `exclude` expression with a `fromJSON` of no
  literal beside a literal one, or naming a context other than
  `github` (`needs.`, `inputs.`, …); a listed `exclude` entry holding an
  expression; an `include` value that is an expression on a dropped
  key; and an `include` that is itself an expression. Each fails. A context's
  name or a `fromJSON('…')` inside a quoted string is data, and passes.
- `shuyi-cli`'s
  `every_games_workflows_are_the_same_and_the_engines_export_is_theirs`,
  which reads the sniper `container:` line of `ci.yml`, passes.
- The `run-gates` skill's `check-pins` line names the new rule.
- **This PR's run** (CI run 48726999740) has `export (windows)` on
  `windows-latest`, `export (linux)` on `ubuntu-latest` in its
  container (its "Initialize containers" step) and `export (web)` on
  `ubuntu-latest`, and no `export (macos)`.
- **3926 landed first** (#870), against the order agreed below. It moved
  the web and Linux legs into jobs of their own, but kept `include`
  entries for `windows` and `macos`, so `main` ran the macOS export on
  every pull request again; this branch's guard fails `main`'s `ci.yml`
  on it. The merge of `main` resolves it as agreed: `export` is
  `target: [windows, macos]` with its `exclude` and no `include`, and
  passes `host: ${{ matrix.target }}` and no container.
- No other deviation from the steps.

Guard: `cargo xtask check-pins` (run by CI's `tickets` job and by the full `cargo xtask gates`; `--fast` leaves it out) fails any workflow matrix whose `include` adds back a combination its `exclude` drops, or one it can't read, in every workflow folder.
Follow-ups: none
Coordinated: 3571 (both edit `ci.yml`, in different jobs: 3571 a pathspec in `sound-give-up`, this ticket the `export` matrix; #855 lands first, and a merge of `main` is clean either way)
Coordinated: 3084 (both edit `ci.yml`, in different jobs: #852 the `sound-give-up` job, this ticket the `export` matrix; either lands first, and the other merges `main` cleanly)
Coordinated: 3921 (both edit `ci.yml`, in different jobs: 3921 the `lint` job, this ticket the `export` matrix; either lands first, and the other merges `main` cleanly)
Coordinated: 3924 (both edit `ci.yml`, in different jobs: 3924 the `eval` job, this ticket the `export` matrix; either lands first, and the other merges `main` cleanly)
Coordinated: 3925 (both edit `ci.yml` and the `run-gates` skill, in different places: 3925 the `test` job and a line beside the local `cargo test`, this ticket the `export` matrix and the `check-pins` line; either lands first, and the other merges `main` cleanly)
Coordinated: 3927 (both edit `ci.yml`, in different jobs: 3927 a `--notice` line in `api` and `tickets`, this ticket the `export` matrix; either lands first, and the other merges `main` cleanly)
Coordinated: 3926 (the same `export` matrix: agreed that this ticket lands first, and that 3926 keeps no `include` entry for what the `exclude` drops; 3926 landed first in #870 with `include` entries for `windows` and `macos`, and this branch's merge of `main` drops them)
Coordinated: 3923 (both edit `crates/xtask/src/pins.rs`, the `run-gates` skill and `ci.yml`: this ticket lands first, as the one further along; 3923 merges `main` after it and keeps both sides of the adjacent `pins.rs` and `check-pins` skill lines)
Book: none, CI's own workflow and check; nothing a game reads changed.
Skills: none, no schema, template, format or problem code changed.
