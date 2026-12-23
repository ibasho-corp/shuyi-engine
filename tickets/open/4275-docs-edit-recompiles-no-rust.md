---
id: "4275"
title: "An edit to a Learn page, a skill, the template or an example no longer recompiles shuyi-cli in the engine's checkout"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4275 — An edit to a Learn page, a skill, the template or an example no longer recompiles shuyi-cli in the engine's checkout

## Context

From the audit of 2026-12-22. `crates/cli/build.rs` embeds seven folders
in `shuyi-cli`: `templates/shuyi-default`, `skills`, `targets`,
`site/content/learn`, `site/snippets`, `site/tutorial` and the text of
`examples` (`build.rs:52-87` and `:96-139`). It prints
`cargo::rerun-if-changed` for every folder and file in them, and the
tables are `include_bytes!` of absolute paths. So one changed word in a
skill or a Learn page reruns the script and recompiles all of
`shuyi-cli`, and then everything above it: the `shuyi` program that
`.mcp.json` runs, xtask, `site/snippets`, and the tools of Hello, Grid,
Snake and Trails.

The examples have it worst. Each `.rs` file there is watched, though only
its `example_text` is embedded, and `examples/hello-grid/Cargo.toml:87`
depends on `shuyi-cli` by path for its `tools` feature. So a one-line edit
in an example compiles `shuyi-cli` before the example's own tool program.

Nearly every ticket here has a book and a skills criterion, so most
sessions meet this. What one such edit costs is not measured. In the cold
build of 2026-12-22 (machine at 100 % CPU, so three or more times too
slow) the script took 2 s, `shuyi-cli`'s library 65 s and its program
16 s. A real edit is an incremental build, so it is less. Step 1
measures it.

Reading the tables from disk in a debug build isn't enough by itself:
while they are also embedded and watched, the recompile stays. So this
ticket does both halves, the read and the end of the watch.

## Nick input

None.

## Scope

**In:**
- **A live table in `shuyi-embed`.** `Table::write_live()` beside
  `write()`. It writes the folder's absolute path and the skip patterns
  instead of the files, and prints no `rerun-if-changed` for the folder,
  when all of these hold; else it does what `write()` does:
  - the build script's `PROFILE` is `debug`;
  - `SHUYI_EMBED` isn't `1`;
  - `CARGO_MANIFEST_DIR` is under neither `CARGO_HOME` (a game's git or
    registry dependency) nor `target/package`.
- **Reading it.** A macro (`live_files!`) gives a function that answers
  `&'static [(&'static str, &'static [u8])]`: the embedded table, or the
  folder walked with `shuyi_embed::walk` once per process and kept. A
  folder that is gone fails with a message naming it and the fix (build
  again, or `SHUYI_EMBED=1`).
- **`shuyi-cli` uses it** for its seven tables: the statics `LEARN`,
  `SNIPPETS`, `TUTORIAL` and `EXAMPLES`
  (`crates/cli/src/contract/docs/corpus.rs:26-33`), `TARGETS`
  (`contract/target.rs:48`), `EMBEDDED` (`skills.rs:56`) and `BUILT_IN`
  (`template.rs:56`) become functions. For the examples, `example_text`
  is applied when the table is read; it is already a module of the crate.
- **The running server's origin.** `mcp/forward/origin.rs` records the
  commit its checkout's inputs were at when it started, and `differs`
  trusts that its answers are that commit's. A live table is read later.
  After the tables' first read, check the inputs again, and drop the
  recorded commit when they changed.
- **CI tests what ships.** The `test` and `coverage` jobs set
  `SHUYI_EMBED=1`, so the tables, `embedded_bytes()` and its size guard
  are tested as embedded. One test covers the live form.
- An amendment of ADR-0138 §5.

**Out (do not do):**
- The session's own disk layer, its stale answers and the launcher
  (3414 does it).
- An example's `dist/` folder that makes a build script stale (4251 does
  it): the embedded form keeps the watch.
- Release builds, installed programs and games: they embed as today.
- Moving `build.rs`'s list of tables into data (3970 does it): keep the
  list readable from one place, wherever it is.
- The files `include_str!` reads (`docs/modules.ron`,
  `site/data/how-do-i.toml`, `site/data/engine-terms.toml`, the problem
  codes' pages). They change less often, and the codes' pages are in the
  crate.
- Reading a page again while the server runs: the docs index is built once
  a process. A reconnect shows an edit, with no compile.

**Estimated size:** about 650 lines (code 250, tests 300, docs 100).

## Implementation steps

1. Measure, on a warm target folder and a quiet machine, three runs each
   of `cargo build --bin shuyi` after touching one Learn page, one file of
   `skills/`, and `examples/hello-grid/src/tools.rs`; the last also with
   `cargo build -p hello-grid --example tools --features tools`. Note the
   units compiled and the seconds. Under 5 s for each, close the ticket
   with the table.
2. `write_live()` and the macro, with a scratch-crate test.
3. The seven tables, one commit each, so that a snapshot that moves is
   seen.
4. `origin.rs`.
5. CI's variable. Then the same measurements again.
6. The ADR; `build.rs`'s module doc; `docs/repository.md` if it names the
   embedding.

## Acceptance criteria

- [ ] **Guard:** a scratch crate that uses `write_live()` is built in
      debug, a file of its folder is changed, added and removed, and each
      next debug build compiles nothing and the program sees the change.
      A release build of it compiles again each time.
- [ ] After touching a Learn page, a skill and a template file,
      `cargo build --bin shuyi` in the engine's checkout compiles no
      crate. After an edit of `examples/hello-grid/src/tools.rs`, it
      compiles nothing and the example's tool build compiles only
      `hello-grid`. Step 1's table is in the notes, before and after.
- [ ] A game that depends on the engine by git (a scratch `CARGO_HOME`)
      embeds the tables, in debug too.
- [ ] A debug `shuyi` whose checkout was moved fails with the message,
      not with an empty docs search.
- [ ] `docs`, `explain`, `new` and `skills` answer the same in both forms
      (their existing tests, run once with `SHUYI_EMBED=1` and once
      without).
- [ ] A server whose checkout's skills changed between its start and its
      first read no longer says that it answers for its commit (a test in
      `origin/tests.rs`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: when `write_live()` embeds and when it doesn't (profile, variable,
  a manifest under `CARGO_HOME`); a folder that is gone; the skip patterns
  give the same paths in both forms.
- Integration: the scratch crate; the seven tables equal in both forms.

## Completion notes

*(Filled in by the session that completes the ticket.)*
