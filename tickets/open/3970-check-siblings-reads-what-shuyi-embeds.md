---
id: "3970"
title: "`check-siblings` reads everything the `shuyi` binary and the shipped crates embed, from `build.rs`'s own list, and reads `shuyi_crew` as a name too"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3970 — `check-siblings` reads everything the shipped crates embed

## Context

`cargo xtask check-siblings` (`crates/xtask/src/siblings.rs`, tickets
3756 and 3771, ADR-0214) holds the rule that `AGENTS.md`'s *Sibling
repositories* states: nothing the engine ships names or needs Shuyi
Crew or Shuyi Studio. 3771 put "the `shuyi` command and its MCP server"
among what ships (`tickets/done/3771-crew-required-to-develop-the-engine.md:53-55`).
The retro of PRs #838–#941 (2026-12-14, its review of the tooling) found
two holes in the guard. Both were checked on `18d91cff`.

**It reads folders, not what the binary embeds.** `SHIPPED`
(`siblings.rs:30-41`) lists `crates` and `templates`. `PACK` (`:49`) adds
`skills`. But `crates/cli/build.rs:52-87,96-139` embeds these into
`shuyi`:

| Table | Folder | What `build.rs` leaves out |
| ----- | ------ | -------------------------- |
| `templates` | `templates/shuyi-default` | nothing |
| `skills` | `skills` | nothing |
| `targets` | `targets` | nothing |
| `learn` | `site/content/learn` | `book/guides/**` and `errors/**` |
| `snippets` | `site/snippets` | `**/target/**` |
| `examples` | `examples`, its `.rs` and `.md` files (through `examples_text`) | `NOT_TEXT` and `**/*.ron` |
| `tutorial` | `site/tutorial` | `NOT_TEXT` except `*.txt` and `*.map`, `**/font/**`, `**/examples/**` and `**/.cargo/**` |

The guard walks none of `targets/`, `site/content/learn`,
`site/snippets`, `site/tutorial` or `examples/`. The shipped crates also
compile in files from outside `crates/` with `include_str!` and
`include_bytes!`:
- `docs/modules.ron`, from `crates/cli/src/catalog.rs`;
- `site/data/how-do-i.toml` and `site/data/engine-terms.toml`, from
  `crates/cli/src/contract/docs.rs` and
  `crates/cli/src/contract/docs/corpus.rs`;
- `docs/guides/top-down-grid.md`, from `crates/shuyi/src/lib.rs`;
- `targets/*.ron`, from `crates/app`, `crates/ui` and `crates/playdate`;
- `LICENSE-MIT` and `LICENSE-APACHE`, from `crates/cli/src/notices.rs`;
- test files under `tools/sound-parity/corpus/` and `examples/`.

The guard reads none of these either. So a Learn page that told every
game's session to run `shuyi-crew`, which the `docs` operation then
served, would pass. Today none of these files names Shuyi Crew or
Shuyi Studio (`git grep -i -E 'shuyi[ _-]?(crew|studio)'` over them
finds nothing), so this ticket fixes the guard and nothing else.

**It misses `shuyi_crew`.** `names()` (`siblings.rs:161-164`) folds `-`
into a space and not `_`. So `use shuyi_crew::plan;` in a shipped crate
passes. So does a manifest line `shuyi_crew = "0.1"`: `NO_PACKAGE`
(`:66`) is matched with `has_word` (`:392`) on the hyphenated names
only.

**Why 3771's fix didn't hold.** It named the `shuyi` command among what
ships, but its walk reads only the folders it lists. What the command
embeds from outside those folders is one class: what `build.rs`'s
tables and the crates' `include_*!` pull in. A hand-kept list of
folders drifts from it whenever a table or an include is added. The
`examples` and `tutorial` tables came with the `docs` corpus (ADR-0154),
after the guard's list was written.

This ticket writes `crates/xtask/src/embeds.rs` itself:
`embedded(root)` lists every file a crate compiles in, with the file and
line that embeds it, from each literal `include_str!` and
`include_bytes!` and from `build.rs`'s tables, which this ticket makes
data both sides read. The literals can be read with `ci_reuse.rs`'s
`path_literals` and `folded` (4236). Parsing `build.rs` would not do for
the tables: it builds `examples` from a walk of `../../examples`,
written under `$OUT_DIR`, and calls `.dir(&text)` with no literal.

Amended 2026-12-22 (audit): the scan of embedded files is written here,
as 3560 no longer writes it, so this ticket has no blocker.

## Nick input

None.

## Scope

**In:**
- **One list of the tables.** A new file, `crates/cli/embedded.rs`,
  sits beside `build.rs` and is outside `src/`, so the crate doesn't
  compile it. It holds:
  - `pub const TABLES: &[Table]`. Each `Table` has a `name`, a `dir`
    (written from the repository's root, such as
    `site/content/learn`), its `skip` globs, and whether only its `.rs`
    and `.md` files' text is embedded (the `examples` table);
  - `NOT_TEXT`, which moves there from `build.rs`.

  `build.rs` reads the file with `#[path = "embedded.rs"] mod
  embedded;`, as it already reads `example_text.rs`. It then makes each
  table from the list (joining `../../` to `dir`) and prints
  `cargo::rerun-if-changed=embedded.rs`. A text-only table is still
  staged: `examples_text` walks its `dir`, writes each `.rs` file's
  `example_text` and each `.md` file under `$OUT_DIR/examples-text`,
  and embeds that folder, as `build.rs:96-139` does today; only where
  it reads the folder and its skips from changes. The tables `shuyi`
  embeds stay exactly what they are today, in content as well as in
  count.
- **`embeds.rs` reads the list**, with no parsing of `.dir("…")` calls.
  It uses `#[path = "../../cli/embedded.rs"]`, as
  `crates/xtask/src/main.rs:143` already reads
  `../../cli/src/test_exe.rs`. Each table's files are those that
  `shuyi_embed`'s `walk(root.join(dir), skip)` lists, keeping only `.rs`
  and `.md` for a text-only table. The literal `include_str!` and
  `include_bytes!` half is written here too.
- The walk works in the light build (`cargo xtask-process
  check-siblings`, CI's `tickets` job): include `crates/embed`'s walk by
  `#[path]`, as `shuyi-embed` is optional behind `engine` (ADR-0236).
- **The guard reads the class.** `siblings::run` gets a pass over
  `embeds::embedded(root)`. It checks each listed file except two
  kinds:
  - a file that `SHIPPED`'s or `PACK`'s walk already reads (every file
    under `crates/` but `crates/xtask`, `templates/` and `skills/`), so
    no line is reported twice. The `skills` table keeps the pack's
    opening rule;
  - a file embedded only by `crates/xtask` (`DEVELOPMENT`).

  The pass reads with `read_text`, which reads past a binary file as
  it does today. Of a text-only table's `.rs` file it reads what is
  embedded, not the file: each source line's `example_text` (which
  reads line by line, `src/contract/docs/example_text.rs`), so a
  private function's `// shuyi crew` comment passes and a match keeps
  its source line. Each line `lines_naming` finds is an error:
  `<file>:<line>: names Shuyi Crew or Shuyi Studio, and <how> puts it
  in what the engine ships: using the engine never requires them
  (ADR-0214)`. `<how>` is `` `shuyi` embeds it (table `learn`,
  crates/cli/embedded.rs) `` or `` `include_str!` at
  crates/cli/src/catalog.rs:<line> ``. An error from `embedded(root)`
  is an error of the guard: a guard that can't read the list passes
  nothing.
- **`_` reads as `-`.** `names()` folds `_` into a space as it folds
  `-`, and `NO_PACKAGE`'s match reads a line with its `_` turned into
  `-`. So `use shuyi_crew::plan;` and `shuyi_crew = "0.1"` fail.
- Docs, each one sentence:
  - `siblings.rs`'s module doc (`:6-20`);
  - `AGENTS.md`'s *Sibling repositories*: what the engine ships
    includes "the files the `shuyi` command embeds";
  - `build.rs`'s module doc, which names `embedded.rs`.

**Out (do not do):**
- Changing what `shuyi` embeds, or any table's skips.
- `SHIPPED`'s `templates` entry: it stays the whole folder, wider than
  the embedded `templates/shuyi-default`.
- The `code` arm of `scripts/ci-changes.sh` and the test of the gates'
  steps (3560 does them).
- **From 3775 and 4259 (done):** `tools/crew/Cargo.toml` alone may name
  Shuyi Crew's packages, as one release required exactly
  (`crew::requirement_problems`), and `tools/crew/src/lib.rs` names
  the crate `shuyi_crew` (`use shuyi_crew as _;`, ADR-0255), development
  the guard doesn't read. The `_` fold leaves `NO_PACKAGE`'s list and
  that exception as they are.

**Estimated size:** about 800 lines (code 300, tests 400, docs 100).

## Implementation steps

1. Write `crates/cli/embedded.rs` with `Table`, `TABLES` and `NOT_TEXT`.
   Rewrite `build.rs`'s `main` and `examples_text` to read them. The
   tutorial's skips keep their rule: `NOT_TEXT` without `*.txt` and
   `*.map`, plus the three folders. Write that rule as the table's own
   skip list in `TABLES`, so `build.rs` computes nothing about it.
2. Check that nothing `shuyi` embeds changed. Build `shuyi-cli` on the
   base and on the branch in the same worktree, and copy its build
   script's `$OUT_DIR` after each: every `shuyi_embed_<table>.rs`
   (each table's paths) and `examples-text/` (the staged text). The
   two copies must be byte-identical (`diff -r`). Write each table's
   file count on both sides in the notes.
3. `crates/xtask/src/embeds.rs`: read `TABLES` through `#[path]`, and
   each literal `include_str!` and `include_bytes!`. Each `Embedded`
   keeps the file and line (or table) that embeds it.
4. `crates/xtask/src/siblings.rs`: add the pass, the `_` fold in
   `names()`, and the fold for `NO_PACKAGE`.
5. Update the docs of *Scope*. Run `cargo xtask check-siblings` and
   `cargo test -p xtask` (siblings and embeds), and `cargo build -p
   shuyi-cli`.

## Acceptance criteria

- [ ] `crates/cli/build.rs` reads its tables from
      `crates/cli/embedded.rs`, and no table changed: the build
      script's tables and `examples-text/` are byte-identical on the
      base and the branch, and the notes give each table's counts.
- [ ] `embeds::embedded` lists the `examples` table's `.rs` and `.md`
      files, and no `.ron` of `examples/`.
- [ ] In a fixture tree, `check-siblings` fails each of these, naming
      the file, the line and how it is embedded:
      - a line naming `shuyi-crew` in `site/content/learn/a.md`;
      - one in `targets/a.ron`;
      - one in `examples/a/src/main.rs`;
      - one in a `docs/` file that a fixture crate's `include_str!`
        reads.
- [ ] The same line passes in `site/content/learn/errors/a.md`, which
      the `learn` table skips, and in a file only `crates/xtask`
      includes.
- [ ] A line `use shuyi_crew::plan;` in a shipped crate fails, and so
      does `shuyi_crew = "0.1"` in a workspace manifest.
- [ ] The guard: a test over the repository asserts that every file
      `embeds::embedded` lists, outside `DEVELOPMENT`, is read by
      `check-siblings`. A table or an include added later is then
      checked with no edit to `siblings.rs`.
- [ ] `cargo xtask check-siblings` passes on the repository.
- [ ] `cargo xtask-process check-siblings` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`siblings.rs`): the fixture cases of the criteria; `names()`
  with `_`, `-` and spaces; `NO_PACKAGE` with `_`, and `shuyi_crewmate`
  passing it (`has_word`'s boundary).
- Unit (`embeds.rs`): the `examples` table's files from a fixture
  folder, its `.ron` left out; a table's skip leaves its files out; a
  literal `include_str!` and `include_bytes!`, with its line.
- Repository: every embedded file is read by the guard (*the guard*
  criterion).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
