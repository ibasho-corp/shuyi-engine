---
id: "3443"
title: "shuyi check-leaks: no public file quotes a private script line or map row"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 3443 — A leak check for a game's private files

## Context

- **The game ticket:** game#1400
  (`github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1400-the-leak-check-on-the-engines.md`).
  It came from the game's third engine-friction sweep, game#1397
  (`docs/research/2026-11-27-engine-shaped-code-audit.md`, row C1). The
  game ticket is not a blocker.
- **The job:** check that a game's public repository never quotes the
  private files it builds with, and that no CI job that checks them out
  keeps them in a cache or an artifact.
- **The friction numbers:** sweep game#1397. The game would keep about
  20 lines: its paths and its thresholds in `shuyi.ron`. It has about
  390 production lines today: `crates/xtask/src/leaks.rs` (about 325,
  game ticket 0157, game ADR-0118) and `content_layer.rs` (about 65). It
  also has a 388-line `workflow_guard.rs` compiled only for its tests,
  which reads every workflow. The ratio is about 19×. Outcome 1: an
  engine feature.
- **Today the engine states both rules only as prose.**
  `skills/shuyi-private-files/SKILL.md` §6 ("Never in public") has no
  check behind it. Its rules are: no private file copied into the
  public repository, and no job that checks the private files out
  caches `target/` or uploads an artifact embedding them. The scripts
  (`.dlg`) and maps (`.map`) are the engine's own formats, so the engine
  can read them without the game's help.
- **The generic shape:** a check, in the commands `shuyi.ron`'s
  `private_assets` part turns on, with two halves:
  1. **Quotes.** It reads every `.dlg` line (speech, narration, caption,
     reply) and every `.map` grid row from the private checkout laid
     over the public files. It reports any tracked public file that
     holds a run of N words of one of those lines (case, punctuation
     and line breaks ignored), a whole short line of at least M words,
     or a whole map row of at least R characters with three kinds of
     tile. A `{token}` splits a line into parts that are searched apart.
     The report names places only (file:line of the quote and of its
     source), never the text, because CI logs are public.
  2. **Workflows.** It reports any job in `.github/workflows/*.yml`
     that uses the private files' action and also caches `target/`
     (`rust-cache` with neither `cache-targets: false` nor the literal
     `save-if: false`, or another cache step on `target`) or uploads an
     artifact. An allow list of `(workflow, job, artifact)` covers a
     release's packages. A restore-only `rust-cache` (`save-if: false`)
     passes with `target/` kept: it saves nothing, and restores a cache
     that a job **without** the private files saved. An expression in
     `save-if` (`${{ github.ref == 'refs/heads/main' }}`) does not pass,
     since it may be true; nor does `cache-workspace-crates: "false"`
     with `cache-all-crates: "false"`, which still saves `target/` and
     leans on rust-cache's cleaning, which misses folders such as
     `target/playdate/` and `target/doc/` (game ticket 0171).
- **2026-11-28 (game 0198):** the game's `ci.yml` now has a `deps-cache`
  job with no private checkout that saves the dependencies' `target/`,
  and its `test` and `bench` jobs restore it with `save-if: false`. The
  game's `workflow_guard.rs` passes that and no longer passes the
  `cache-workspace-crates`/`cache-all-crates` pair (game PR 917). The
  workflow half above follows it.
- **An example from a game that isn't tactics:** a visual novel kept
  public for its code, with its script in a private repository. Its
  snapshot tests or a pasted README excerpt would quote a line in the
  same way.

## Nick input

None.

## Scope

**In:**
- `shuyi check-leaks` in `crates/cli`, run when `private_assets` is
  set. Its settings go in `private_assets.leaks` (`#[non_exhaustive]`,
  every field defaulted):
  - `phrase` (default 7);
  - `short` (4);
  - `row` (12);
  - `unsearched` (path prefixes, default `["tickets/"]`);
  - these four only. **From the split:** `uploads` (the allowed
    `(workflow, job, artifact)` triples) and `action` (the private files'
    action) are 3499's, with the workflow half.
- The tracked files come from `git ls-files`. The private lines are read
  through the engine's own `.dlg` and `.map` readers from every file
  under the checkout's `folders` (`private_assets.folders`), which the
  project already names; a public file is never a source.
- The template's `ci.yml` (private-files part) runs it.
- The `shuyi-private-files` skill's §6 names the check.
- **The API is additive.** It adds a new command and a new optional
  config part, and breaks nothing.
- **What changes for the game:** game#1400 deletes its copy and runs
  the engine's check, in the PR that moves the pin past this ticket.

**Out (do not do):**
- Searching issues, pull requests or commit messages: the check reads
  only the tracked files.
- Reading any private format but `.dlg` and `.map`.
- Quoting a found line in the output.

**Estimated size:** about 1,000 lines (code 400, tests 500, docs 100).

**Split:** past 900 lines, split off the workflow half (its reader and
allow list) into a new ticket.

## Implementation steps

1. Read the game's `crates/xtask/src/leaks.rs` and `workflow_guard.rs`
   (public: `github.com/Zafnok/visions-of-shuyi`) as the reference for
   the matching rules. Their tests are the cases to port.
2. Add `Leaks` to `PrivateAssets` in `crates/cli/src/project.rs`
   (additive: **from 2096 (done)** it is `#[non_exhaustive]`).
3. Write `crates/cli/src/check_leaks.rs`:
   1. sources: lines and rows by place;
   2. the search over the tracked files;
   3. the workflow half.
4. Wire the command in `crates/cli/src/lib.rs` next to `check-keys` and
   `check-text`, with its usage text.
5. Run it in the template's private-files CI, and update the skill and
   the book's private-files page.

## Acceptance criteria

- [x] A fixture project whose public `README.md` holds 7 words of a
      private `.dlg` line fails, naming the README's line and the
      source's file:line, and its output contains none of the words.
- [x] A line wrapped over two lines of a snapshot is still found. A
      common 6-word phrase is not.
- [x] A `.map` row of 12 characters and three tile kinds is found. A
      row of one repeated tile is not.
- [x] The workflow job's criterion (a `Swatinem/rust-cache` step without
      `cache-targets: false` fails; with it, or with `save-if: false`,
      passes; `save-if` an expression or `true` fails; an allowed upload
      passes) moved to 3499 with the workflow half, at the **Split:**.
- [x] A project without `private_assets` says the check has nothing to
      do and passes.
- [x] The book's chapter is updated (2802), or the completion notes
      have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated (`shuyi-private-files` §6),
      or the completion notes have a `Skills:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the word runs, short lines, tokens, map rows, and the workflow
  reader. Port the game's cases.
- Integration: a temporary git repository with a private layer, run
  through the command.

## Completion notes

**Done.** `shuyi check-leaks` (`crates/cli/src/check_leaks.rs`), wired
in `crates/cli/src/lib.rs` beside `check-keys` and `check-text`, with its
usage line. On a project without `private_assets` it says there is
nothing to do and passes. Otherwise it reads every `.dlg` and `.map` file
under the private checkout's folders and searches every tracked file
(`git ls-files`, less `tickets/` and the checkout, a `README.md` always)
for a run of `phrase` words of a line, a whole short line of `short`
words or more as written, and a map row of `row` characters with three
kinds of tile. It names each quote as `<file>:<line> quotes
<source>:<line>`, never the text. Its rules are `private_assets.leaks`
(`Leaks`, `#[non_exhaustive]`, every field defaulted). The template's
`ci.yml` runs it in a game with private files. The game's cases are
ported (`crates/cli/src/check_leaks/tests.rs`), with an integration test
of the binary on a temporary git repository with a private checkout
(`crates/cli/tests/it/leaks.rs`).

**Deviations:**

- **Split at the Split: point.** With both halves the PR was 1,427
  counted lines. The workflow half (its reader, its allow list, and the
  settings `uploads` and `action`) is ticket 3499; this PR is 877 lines.
  The written workflow half, with its tests and the template's allowed
  upload, is kept on the local branch `t3499-check-leaks-workflow-half`
  (commit `00725810`) for 3499 to start from. Its acceptance criterion
  moved with it.
- **The sources are every script and map under the checkout's folders**
  (`private_assets.folders`), not the private checkout laid over the
  public files: a public file is never a source (a public placeholder
  the checkout doesn't replace isn't private, and would quote itself),
  and a private file no build reads (a draft in `docs/`) still is. The
  game's own check read the public layer too.
- **The engine's readers:** scripts go through `parse_dlg`, with a
  directive type that takes any game's `@name`, so a game's own
  directives don't stop it; their lines are found by the steps' places
  (`Lines`). Maps are read by their format's separator
  (`grid_map::header_lines`), not `grid_map::parse`, which needs the
  game's terrains and feature type.

Follow-ups: 3499

Game: game#1400 (the game's PR moving the pin past this ticket deletes
`crates/xtask/src/leaks.rs` and `content_layer.rs`, keeps
`workflow_guard.rs` until 3499, and runs `cargo shuyi check-leaks`; its
`shuyi.ron` needs no `leaks` part for the defaults it has today).

No break: `PrivateAssets` is `#[non_exhaustive]`, and its new field
`leaks` has a default. Searched: `gh search code --repo
Zafnok/visions-of-shuyi 'PrivateAssets'` (no hit: the game builds none),
and the game's `shuyi.ron` has no `leaks` key.

Behaviour: shuyi-cli: a game made from the template with private files
runs `cargo shuyi check-leaks` in its CI (`ci.yml`'s gates job), which
fails on a tracked file quoting a line of its private scripts or a row
of its private maps.

Book: the quick start's private-files paragraph names the check.

Skills: `shuyi-private-files` §6 names the check, its rules and its
settings, and `save-if: false` beside `cache-targets: false`;
`shuyi-gates` says a game with private files runs it.
