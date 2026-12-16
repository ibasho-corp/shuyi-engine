---
id: "4047"
title: "Shuyi Crew's context packs get outlines and docs hits: `cargo xtask outline {paths}` and `cargo xtask tickets docs <NNNN>`"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4047 — Shuyi Crew's packs get outlines and docs hits

## Context

A request from Shuyi Crew: crew#0041
([`tickets/open/0041-the-engines-packs-get-their-item-and-rules.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/tickets/open/0041-the-engines-packs-get-their-item-and-rules.md)),
which waits on this ticket and on 4046 (`engine#4047` and `engine#4046`
in its `blocked_by`). This ticket doesn't wait on either. **From 4046
(done):** `shuyi-crew.ron` names `context.item` and `commands.charter`,
and `docs/ticket-commands.md` lists `tickets show` and `charter`: add
these two beside those lines.

**The job:** a worker starting a ticket sees the shape of the files it
will touch (their public items and where they are) and the docs pages
that answer its question, without opening each file.

**The generic shape:** two read-only commands: one prints each given
source file's outline (its items and their line ranges); the other
prints the docs search's hits for a work item.

**An example outside games:** any Rust service's agent fixing a bug in
two modules wants their items and line ranges before it reads either,
and the docs pages its issue's title finds.

**What Shuyi Crew does with them.** `shuyi-crew context <item>` builds
a pack from commands a project's `shuyi-crew.ron` names (Shuyi Crew's
[`docs/context.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/docs/context.md)).
`context.outlines` and `context.docs` get the item's paths (its
footprint's, from `tickets footprint`) on their standard input, one a
line, and in `{paths}`, each double-quoted; `{id}` is the item. Their
output is text, taken as given. Outlines are cut first and docs second
when a pack is over its budget (24,576 bytes), a line at a time from the
end: put what matters most first. Without them, each section is the
item's paths alone. The pinned Shuyi Crew (0.1.0, `docs/crew-pins.md`)
already reads both: no pin move.

`shuyi docs <words…>` is the docs search
([ADR-0154](../../docs/adr/0154-the-docs-search-bm25-over-an-embedded-corpus-at-the-pinned-revision.md),
`docs/contract.md`'s `shuyi docs`), over the corpus at the pinned
revision.

## Nick input

None.

## Open questions

- Q1 [technical] Which parser reads a `.rs` file? | default: a scanner of
  the xtask's own (comments, strings, characters skipped, brackets
  matched), no dependency: `syn` would need `proc-macro2`'s
  `span-locations`, turned on for every proc macro of the workspace's
  build | settled by agent: `crates/xtask/src/outline.rs`'s module doc
- Q2 [technical] A folder: its files right in it, or every file under it?
  | default: right in it, `.rs` and `.md` only: a footprint names wide
  folders (`site/content/`, `.claude/skills/`), and a pack is cut from its
  end | settled by agent: Scope below, `docs/ticket-commands.md`'s
  *`outline`*
- Q3 [technical] A file with no `pub` item (`main.rs`) prints nothing? |
  default: its top-level items whatever their visibility, its `use`s and
  modules left out, so the criterion's `main.rs` has an outline | settled
  by agent: Scope below, `crates/xtask/src/outline.rs`
- Q4 [technical] `tickets docs` in the light build: the library or the
  binary? | default: the binary (`cargo run -q -p shuyi-cli -- docs`):
  `cargo xtask-process` builds none of the engine's crates (ADR-0236) |
  settled by agent: `crates/xtask/src/tickets/docs.rs`'s module doc

## Scope

**In:**
- `cargo xtask outline [<path>…]`, the paths as arguments or, with none,
  one a line on standard input: for each path, a line `## <path>`, then
  one line an item: its kind and name and its line range
  (`pub fn draw  L120-L184`), for a `.rs` file each `pub` item at the
  file's top level and in its `impl` blocks (methods indented under
  their `impl`), and a file with no `pub` item its top-level items
  whatever their visibility, its `use`s and modules left out (Q3); a
  Markdown file, its headings with their ranges. Other files, and a path
  that doesn't exist (a file the ticket will create): the path and `(no
  outline)`. A folder: the `.rs` and `.md` files right in it, in name
  order (Q2). The parser is a scanner of the xtask's own (Q1).
- `cargo xtask tickets docs <NNNN> [--limit N]`: the docs search's hits
  for the ticket's title (front matter), as `shuyi docs` prints them,
  `--limit` 10 by default.
- Name both in [`shuyi-crew.ron`](../../shuyi-crew.ron):
  `context.outlines: Some("cargo xtask-process outline")` (paths on
  standard input) and `context.docs: Some("cargo xtask-process tickets
  docs {id}")`.
- Both in [`docs/ticket-commands.md`](../../docs/ticket-commands.md).

**Out (do not do):**
- The ticket and the charter in a pack: 4046.
- Any change to `shuyi docs` itself or its ranking.

## Implementation steps

1. `crates/xtask/src/outline.rs`: the outline of one file, and of a
   list; wire `outline` in `main.rs`.
2. `crates/xtask/src/tickets/docs.rs`: the ticket's title, then the
   docs search as the CLI's `docs` command runs it (a call into the
   library, or the `shuyi` binary: the engine's choice); wire `tickets
   docs`.
3. The profile and the docs page; CI's `crew` job runs the pinned Shuyi
   Crew on the profile already.

## Acceptance criteria

- [x] `cargo xtask outline crates/xtask/src/main.rs docs/README.md` prints each file's items or headings with their line ranges, and the same from standard input; a missing path prints `(no outline)`.
- [x] `cargo xtask tickets docs <NNNN>` prints the docs search's hits for an open ticket's title; an unknown id exits 1.
- [x] `shuyi-crew.ron` names both, and CI's `crew` job passes on it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the outline of a fixture `.rs` file (a `pub fn`, a private
  `fn` left out, an `impl` with a `pub` method, a nested module) and of
  a Markdown file; a missing path.
- Integration (`crates/xtask/tests/cli.rs`): `outline` from arguments
  and from standard input give the same; `tickets docs` on a fixture
  ticket.

## Completion notes

- `crates/xtask/src/outline.rs`: `cargo xtask outline [<path>…]`, the
  paths as arguments or one a line on stdin. Rust through a scanner of
  its own (no dependency); Markdown through the ticket lint's fence
  reader (`tickets::marks::lines`, now `pub(crate)`).
- `crates/xtask/src/tickets/docs.rs`: `cargo xtask tickets docs <NNNN>
  [--limit N]` runs this checkout's `shuyi docs <title> --limit N`
  (`cargo run -q -p shuyi-cli`): the ticket commands run in the light
  build, which can't link the search. Its first run builds `shuyi` in
  `target/` (1 min 24 s cold here), later ones don't.
- `shuyi-crew.ron` names both (`context.outlines`, `context.docs`);
  `docs/ticket-commands.md` has their rows and a section each;
  `crates/xtask/src/usage.txt` their entries.
- Deviations: a file with no `pub` item gives its private top-level items
  (Q3), so `main.rs` has an outline; a folder gives only the `.rs` and
  `.md` files right in it (Q2). The integration test of `tickets docs`
  runs the unknown id and a bad `--limit`; the fixture ticket's hits are
  a unit test with a fake runner (`tickets::docs::tests`), as a test that
  runs cargo inside `cargo test` would wait on its lock.
- Book: none, only `xtask` changed, which no game uses and the book
  doesn't cover.
- Skills: none, no schema, template, format or problem code changed.
- Guides: none, no direction, module or move added.
- Ticket commands: none, two new text commands, no JSON answer changed
  (`ticket-commands --check`: no break).
- No break.
- Size: 1,075 counted lines, past 1,000; it would split cleanly between
  `outline` and `tickets docs`, each with its own profile line.
- `main` (at 2ca869c and 4544d53) fails the ticket lint and its tests:
  `tools/flaky.ron` lists the cell `macos slowdown:decode_ogg_ms` twice,
  4218's entry from #1011 and 4044's from #1013. This branch's `gates
  --fast` stops there; with one entry dropped in the working tree only,
  the ticket lint and all of xtask's tests passed, and the file went back
  as it was. No ticket: 4044 and 4218 both own that cell.
- Follow-ups: none
