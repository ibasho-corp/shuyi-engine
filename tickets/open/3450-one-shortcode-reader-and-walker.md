---
id: "3450"
title: "One Learn-page shortcode reader and one file walker for the CLI and xtask, in two files xtask's light build can include, and a guard against the next hand-written walker"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3450 — One Learn-page shortcode reader and one file walker, and a guard

## Context

The redundancy sweep of 2026-11-28 found two parsers of the same page
markup, and hand-written folder walks. Read again on 2026-12-22:

- **Two shortcode readers.** The `docs` operation's corpus
  (`crates/cli/src/contract/docs/corpus.rs`, lines 304–436) and `cargo
  xtask llms` (`crates/xtask/src/llms.rs`, lines 1062–1348) read the
  Learn pages' shortcodes separately:
  - `call` is the same scan. The corpus returns an `Option` and llms a
    `Result` with messages.
  - `arguments` is the same, with stricter errors in llms.
  - `anchored` is the same, apart from llms trimming `\r`.
  - `snippet` and `shot` read the same keys.
  - `corpus.rs` hand-writes the table that `crates/xtask/src/api_text.rs`'s
    `table` writes.

  About 110 lines go from `corpus.rs` (estimated). The two `clean` and
  `expand` loops differ in behaviour (`{% end %}`, the newcomer, check
  and exercise blocks, `try_it`), so they stay.
- **Hand-written walkers.** `markdown_under` is the same function in
  `crates/xtask/src/book.rs:300` and `llms.rs:566`, and `no_std.rs:63`'s
  `rust_files` is it with another extension. `links.rs`'s
  `files_with_extension` and `pins.rs`'s `all_files` add the folders to
  skip. More of the kind are in both crates' other files.

**xtask can't reach `shuyi-cli` from these files.** Since 3963 (done,
ADR-0236), xtask has a light build with neither `shuyi-cli` nor
`shuyi-embed`, and CI's `tickets` job runs it. `llms`, `book`,
`api_text`, `readme`, `links`, `pins`, `no_std` and `tries` are all in
it. So the shared code is two files that use only `std`, which xtask
includes by path, as `crates/xtask/src/main.rs` includes
`../../cli/src/test_exe.rs` already. No new crate and no new dependency.

4034 planned the guard and the `copy_tree` helpers after this ticket.
Its guard is here now, and the helpers stay apart (*Out* says why).

Amended 2026-12-22 (audit): the shared code moved where xtask's light build can use it, the `copy_tree` merge went, and 4034's guard joined.

## Nick input

None.

## Scope

**In:**
- **`crates/cli/src/shortcodes.rs`**, using only `std`, with no file
  access: the strict `call` and `arguments`, `anchored` and `whole`
  (trimming `\r`), what `snippet` and `shot` take as two structs read
  from the arguments, and the engine-terms table's writer (from rows of
  six cells; each side keeps its own reading of the TOML).
  - xtask includes it (`#[path = "../../cli/src/shortcodes.rs"] mod
    shortcodes;`), and `llms`, `book`, `readme` and `api_text` use it.
  - The corpus uses it too, treats an `Err` from `call` as plain text,
    and keeps its own wording ("snippet: no `file`", "no anchor z").
  - It holds only what both sides call: an item xtask doesn't use is a
    dead-code warning there, which fails CI.
- **`crates/cli/src/fs_tree.rs`**, using only `std`, included the same
  way: `files_under(dir, keep) -> io::Result<Vec<PathBuf>>`, sorted.
  `keep` is asked about each folder and file, and a folder it refuses
  isn't entered. A link to a folder isn't followed, as `links.rs` does
  today.
  - `book`, `llms`, `links`, `pins`, `no_std`, and each other walker of
    the two crates that reads the same files through it, call it.
  - `tutorial_steps.rs` keeps `shuyi_embed::walk`, whose stricter rules
    (UTF-8 names, no two paths that differ only in case) it needs.
- **The guard**, a test of `shuyi-cli` beside `test_exe_guard.rs`, which
  reads the sources already: no function in `crates/cli/src` or
  `crates/xtask/src` outside test code both calls `read_dir` and calls
  itself, except those in a list, each with its reason.
- **Behaviour:** the corpus's output for every page stays byte-equal. A
  walker converted to `files_under` answers in path order: say so in a
  `Behaviour:` line if any shipped command's output order changes.
- **Either order with 4578:** if 4578 is done, the corpus expands a
  `try_it` with its edits as diffs: read its arguments with `shortcodes`,
  and take the byte-equal copy from after it; if not, nothing to do (4578
  uses `shortcodes` for the arguments).
- **Either order with 2845:** if it is done, move what it added to
  either reader into `shortcodes`. If not, nothing to do (it extends
  `shortcodes`, as its clause says). 3434 (done) changed neither
  reader: its Learn-page resources call `corpus::learn_page`.

**Out (do not do):**
- The `copy_tree` helpers, which only share a name. `docs_rs.rs`'s copies
  the files `git ls-files` lists, so a folder walk would copy `target/`.
  `eval/run.rs`'s leaves out every link on purpose, since it copies a
  game an unattended agent wrote. `tries.rs`'s skips `LEFT_OUT` at every
  depth, and `web.rs`'s takes a filter and counts. The last three call
  themselves, so they are in the guard's list with these reasons.
- Walkers that skip unreadable entries silently or record metadata
  (`imports.rs`'s flatten): they keep their own walks, and are in the
  list.
- Merging the two `clean` and `expand` loops.

**Estimated size:** about 700 lines changed (about 350 removed, 350
added), estimated from the steps.

## Implementation steps

1. Move llms' `call`, `arguments`, `anchored`, `whole` and the argument
   structs into `crates/cli/src/shortcodes.rs` with their tests. xtask
   includes the file and calls them.
2. Point `corpus.rs` at them. Delete its `call`, `arguments`, `is_mark`,
   `anchored` and the table's text. Its tests pass unchanged.
3. Add `fs_tree.rs`, and replace `markdown_under` and the simple walkers.
4. Write the guard, with its list of the walkers that stay.

## Acceptance criteria

- [ ] `grep -n "fn call\b\|fn arguments\b\|fn anchored\b" crates/cli/src/contract/docs/corpus.rs crates/xtask/src/llms.rs`
      finds nothing, and neither does `grep -rn "fn markdown_under"
      crates/xtask/src`.
- [ ] `cargo clippy -p xtask --all-targets -- -D warnings` and `cargo test
      -p xtask` pass, with and without `--no-default-features`, and
      `the_light_build_depends_on_no_engine_crate` is unchanged.
- [ ] `shuyi docs`' corpus is byte-equal before and after, for every
      Learn page (a test that compares it with a stored copy, or the
      existing corpus tests).
- [ ] `cargo xtask llms --check` and the book build pass with the same
      output.
- [ ] `cargo tree -p shuyi --edges normal` lists no `pulldown-cmark`.
- [ ] Guard: the test fails on a made-up function that walks a folder by
      calling itself, naming it and `fs_tree`, and passes on one that
      calls `files_under`.
- [ ] A test holds that `eval::run::copy_tree` leaves out a link.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `shortcodes` (a good call, a missing closer, a bad key, a CRLF
  anchor), and `files_under` (a filter, a refused folder, the order).
- The corpus and llms tests are the regression suite.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
