---
id: "4741"
title: "The import check, xtask's tests and the docs gate pass locally on a clean branch, after a site build and on Windows"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4741 — The import check, xtask's tests and the docs gate pass locally on a clean branch, after a site build and on Windows

## Context

Found by 4316 on 2026-12-28, on a branch that changed none of them. Three
local checks fail on code CI passes:

- **`cargo xtask check-imports` after a site build.** `cargo xtask
  site-data --site site` copies `docs/guides/` into
  `site/content/learn/book/guides/`, which git ignores
  (`.gitignore`). `files_of` (`crates/xtask/src/imports.rs`) walks the
  folder on disk, so it reads the copies and reports five paths past the
  preludes in `rts.md` and `top-down-grid.md`. `gates --fast` and the
  pre-push hook run this check, so a worktree that built the site can't
  push until someone deletes the folder. CI never builds the site before
  it.
- **An xtask test after a site build.** The same build writes
  `site/content/learn/how-to/`, and
  `the_docs_search_reads_each_learn_page_as_its_twin_does`
  (`crates/xtask/src/llms/tests.rs`) then fails on
  `learn/how-to/shuyi-dialogue.md`: its list of generated folders holds
  `learn/book/guides/` and `learn/errors/`, and not that one.
- **The `docs` gate on Windows.** `RUSTDOCFLAGS="-D warnings" cargo doc
  --workspace --no-deps --locked` fails with "unresolved link to
  `process`": `crates/xtask/src/eval/run.rs`'s module docs link the module
  `process`, which is `#[cfg(unix)]`. CI builds the docs on Linux.

## Nick input

None.

## Scope

**In:**
- `check-imports` reads no file git ignores: its lists come from `git
  ls-files` with the untracked files that aren't ignored, as other checks
  of `crates/xtask` do, or `files_of` skips what git ignores.
- The other checks `gates --fast` runs that walk `site/` on disk are looked
  over for the same thing, and fixed too.
- The test's generated folders come from one list, `learn/how-to/` in it.
- `run.rs`'s docs name `process` in plain backticks, and so does any other
  doc of `crates/xtask` that links an item another system compiles.

**Out (do not do):**
- Holding `docs/guides/` to the preludes: its pages are read by no import
  check today.
- Building the docs on Windows in CI.

## Implementation steps

1. Build the site's data (`cargo xtask site-data --site site`) and see
   `check-imports` fail.
2. List the files through git in `crates/xtask/src/imports.rs`, and look
   over the other fast checks.
3. Fix the docs' links, and run the `docs` gate's command on Windows.

## Acceptance criteria

- [ ] After `cargo xtask site-data --site site`, `cargo xtask check-imports`
      and `cargo xtask gates --fast` pass on a clean branch.
- [ ] After the same, `cargo test -p xtask` passes.
- [ ] A new page not yet added to git is still read by `check-imports`.
- [ ] The `docs` gate's `cargo doc` passes on Windows with the GNU toolchain.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a scratch repository with an ignored page past the preludes, a
  tracked one and an untracked one: only the last two are reported.

## Completion notes

*(Filled in by the session that completes the ticket.)*
