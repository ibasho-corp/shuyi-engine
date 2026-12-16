---
id: "4047"
title: "Shuyi Crew's context packs get outlines and docs hits: `cargo xtask outline {paths}` and `cargo xtask tickets docs <NNNN>`"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4047 — Shuyi Crew's packs get outlines and docs hits

## Context

A request from Shuyi Crew: crew#0041
([`tickets/open/0041-the-engines-packs-get-their-item-and-rules.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/tickets/open/0041-the-engines-packs-get-their-item-and-rules.md)),
which waits on this ticket and on 4046 (`engine#4047` and `engine#4046`
in its `blocked_by`). This ticket doesn't wait on either; **either
order with 4046:** they touch different commands; if 4046 is done, add
these two beside its lines in `shuyi-crew.ron` and
`docs/ticket-commands.md`; if not, nothing to do (4046 adds its own).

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

## Scope

**In:**
- `cargo xtask outline [<path>…]`, the paths as arguments or, with none,
  one a line on standard input: for each path, a line `## <path>`, then
  one line an item: its kind and name and its line range
  (`pub fn draw  L120-L184`), for a `.rs` file each `pub` item at the
  file's top level and in its `impl` blocks (methods indented under
  their `impl`); a Markdown file, its headings with their ranges. Other
  files, and a path that doesn't exist (a file the ticket will create):
  the path and `(no outline)`. A folder: its files', in name order. The
  parser is the engine's choice; a new dependency names its license.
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

- [ ] `cargo xtask outline crates/xtask/src/main.rs docs/README.md` prints each file's items or headings with their line ranges, and the same from standard input; a missing path prints `(no outline)`.
- [ ] `cargo xtask tickets docs <NNNN>` prints the docs search's hits for an open ticket's title; an unknown id exits 1.
- [ ] `shuyi-crew.ron` names both, and CI's `crew` job passes on it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the outline of a fixture `.rs` file (a `pub fn`, a private
  `fn` left out, an `impl` with a `pub` method, a nested module) and of
  a Markdown file; a missing path.
- Integration (`crates/xtask/tests/cli.rs`): `outline` from arguments
  and from standard input give the same; `tickets docs` on a fixture
  ticket.

## Completion notes
