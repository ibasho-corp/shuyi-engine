---
id: "4034"
title: "No hand-written recursive file walker comes back after 3450: a guard, and the copy_tree helpers 3450 missed"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3450"]
nick_input: none
completed:
---

# 4034 — A guard for 3450's walker, and the `copy_tree` helpers it missed

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

3450 adds `shuyi_cli::fs_tree` (`files_under` over `shuyi_embed::walk`,
and one `copy_tree`) and moves the simple walkers onto it
(`tickets/open/3450-one-shortcode-reader-and-walker.md`, Context and
Scope). The sweep found what it misses:

- **Two more `copy_tree` helpers.** 3450 names `crates/cli/src/web.rs`
  and `tries.rs`. xtask has three: `docs_rs.rs:377`, `eval/run.rs:359`
  and `tries.rs:581`, plus `tries.rs:565` `touch_tree`.
- **No guard.** 3450's acceptance criteria have none for walkers, and
  40 non-test xtask files call `read_dir`. `book.rs:278` and
  `llms.rs:563` `markdown_under` are still byte-identical.

Without a guard, the next walker is written by hand again (`AGENTS.md`
rule 14).

The first point is wrong, and the first criterion below would do harm.
`docs_rs.rs:279`'s `copy_tree` copies the files `git ls-files` lists, so
a folder walk would copy `target/` too. `eval/run.rs:359`'s leaves out
every link on purpose, since an unattended agent wrote the game it
copies, and `shuyi_embed::walk` follows links. The files named here are
also in xtask's light build, which has no `shuyi-cli`.

The audit of 2026-12-22 proposes to close this ticket: 3450 now has its guard, keeps the `copy_tree` helpers apart with the reasons, and tests that the eval's copy leaves out a link.

Amended 2026-12-22 (audit): the wrong claim is corrected, and the rest of the work is 3450's.

## Nick input

None.

## Scope

**In:**
- `docs_rs.rs`'s and `eval/run.rs`'s `copy_tree` call
  `fs_tree::copy_tree`; `tries.rs`'s `touch_tree` too if it is a walk
  plus a touch.
- Any recursive `read_dir` walker 3450 left in `crates/xtask/src` or
  `crates/cli/src` that `fs_tree` can serve.
- The guard below.
- **Behaviour:** none, unless a converted walker's order changes (then
  a `Behaviour:` line, as 3450 says).

**Out (do not do):**
- Walkers that skip unreadable entries silently or record metadata
  (`imports.rs`' flatten): 3450 keeps them, and the guard allowlists
  them.
- A file in a part of xtask that builds without `shuyi-cli`: it keeps
  its own copy and joins the allowlist with that reason.

### Before and after

Before (`eval/run.rs:359`, about 15 lines):

```rust
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? { ... copy_tree(&entry.path(), &to.join(entry.file_name()))? ... }
    Ok(())
}
```

After: `shuyi_cli::fs_tree::copy_tree(from, to)?`.

About 40 lines go beyond 3450's own estimate of about 200.

## Implementation steps

1. Point the two missed `copy_tree`s (and `touch_tree` if it fits) at
   `fs_tree`.
2. Convert any walker 3450 left that `fs_tree` serves.
3. Write the guard with the allowlist of 3450's declared exceptions.

## Acceptance criteria

- [ ] `grep -rn "fn copy_tree" crates/xtask/src crates/cli/src` finds
      only `fs_tree`'s.
- [ ] Guard (AGENTS.md rule 14): a test fails when a non-test file in
      `crates/xtask/src` or `crates/cli/src` calls `fs::read_dir` inside
      a function that calls itself, outside `fs_tree`, with an allowlist
      of 3450's declared exceptions (`imports.rs`' flatten).
- [ ] The completion notes count the lines removed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The guard, with a fixture that has a self-recursive `read_dir` walker
  (fails) and one through `fs_tree` (passes).
- `docs_rs`'s and `eval run`'s existing tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
