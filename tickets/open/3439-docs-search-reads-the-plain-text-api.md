---
id: "3439"
title: "shuyi docs searches the API too: the plain-text listing as Api hits, and the doc aliases as their terms"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3439 — shuyi docs searches the API too: the plain-text listing as Api hits, and the doc aliases as their terms

## Context

Split off 3413 (done), whose *From 3412 (done)* clause this was: 3413
landed the plain-text API per crate (`cargo xtask api-text --out <dir>`,
`crates/xtask/src/api_text.rs`, written into `site/public/api/` by
pages.yml) and the table of other engines' words
(`site/data/engine-terms.toml`), but left them out of 3412's docs index
to stay inside its size.

3412 (done) built `shuyi docs`: BM25 over a corpus embedded in `shuyi`
at its revision ([ADR-0154](../../docs/adr/0154-the-docs-search-bm25-over-an-embedded-corpus-at-the-pinned-revision.md)).
Its §7 says how a source joins: a `shuyi_embed` table in
`crates/cli/build.rs` (or an `include_str!`, as `how-do-i.toml` is), a
variant of `HitKind` (`#[non_exhaustive]`, so additive), and a function
in `crates/cli/src/contract/docs/corpus.rs` that cuts it into chunks,
added to `corpus::chunks`. Today an agent that asks `docs` for
`draw_sprite` finds the appendix's table (3413 reads it into the corpus
as text) but no API item.

The plain-text API is built from rustdoc JSON on the pinned nightly
(`api::NIGHTLY`), which `cargo build` of `shuyi` can't run. So `shuyi`
embeds a tracked copy, which a check keeps current.

**The site's own listings are too big to read** (added 2026-12-21).
`llms.txt` offers each crate's items "to read or search whole"
(`crates/xtask/src/llms.rs`, about line 1744). `shuyi_ui.txt` is 1,125,845
bytes, `shuyi_cli.txt` 1,030,206, `shuyi_assets.txt` 752,001 and
`shuyi_core.txt` 436,164. An agent that follows the advice fills its
context. In those four, about 6,100 lines (394 KB) are headers of derived
trait impls (`Clone`, `Debug`, serde's).

## Nick input

None.

## Scope

**In:**

- **A tracked copy** of the listing, `crates/cli/api/<crate>.txt`, one
  per crate of `site/data/api.toml`, written by `cargo xtask api-text
  --out crates/cli/api` and in the shape 3413's files have. To keep it
  small it holds the item lines only (no `impl` line, no line without an
  item in the index), so a change to a trait impl doesn't move it.
  `cargo xtask pr-size` counts it as generated (`is_generated`).
- **The site's files, by the same writer.** `/api/<crate>.txt` (`--out`,
  which pages.yml runs) holds the items only too, with no derived trait
  impl. `--plain`, which the change feed reads, stays complete.
- **`llms.txt` stops saying "read whole".** It names the prelude and
  `shuyi docs <name>` first (and `shuyi docs --api <path>` once it is
  there), then the files, each with its size.
- **The check:** `cargo xtask api-text --check` (CI's `api` job) also
  fails when the tracked copy differs from what it would write, naming
  the crate and the command that rewrites it.
- **The corpus:** `HitKind::Api`; `corpus::api_chunks` cuts the copy
  into one chunk per item (title: its path; text: its signature, its
  first doc sentence and its aliases, so an alias is a term of the item
  it names); `corpus::chunks` adds them.
- **The answer** names an `Api` hit's URL in rustdoc's HTML on the site
  (`api/<crate>/…`), or none when the path doesn't map to a page.

- **A name the index doesn't hold.** A query that is one name (a type, a
  function) and matches no item says so first, then the nearest hits.
  Today `docs hit_cells` answers two unrelated pages and never says it.
- **Either order with 4072** (`docs --read`): if 4072 is done, add
  `shuyi docs --api <path>` here (about 150 lines more): every item of the
  tracked copy under a module's path (`shuyi::prelude`), each with its
  signature and first doc sentence, an unknown path `SH0001` with the
  three nearest, and an `api` field on the MCP tool, on 4072's reader. If
  not, 4072 adds it.
- **Either order with 3745:** if 3745 is done, the game's `AGENTS.md` names
  the API's text files on the site: change that line to `docs`, which
  finds them now. If not, 3745 writes the line that way.

**Out (do not do):**

- Changing the ranking (ADR-0154) beyond what a new kind needs.
- Rustdoc's own search and the aliases: 3413 (done). One file a module on
  the site: `docs --api` answers that.

**Estimated size:** about 810 lines (code 330, tests 300, docs 180),
counted from the steps and doubled; the tracked copy is left out of the
count as generated.

## Implementation steps

1. `--items-only` (or the tracked copy's own writer) in `api_text.rs`,
   and `--check`'s comparison with `crates/cli/api/`.
2. The copy written, and `pr_size::is_generated` naming it.
3. `HitKind::Api`, `corpus::api_chunks` over a `shuyi_embed` table of
   `crates/cli/api`, and `corpus::chunks`.
4. The contract's schema for the new kind (a version rise only if
   ADR-0151's rule says a client breaks: an added enum value of an
   answer).
5. Docs (the `document` skill): the book's *Tools for agents* says
   `docs` finds API items and their aliases.

6. The answer for a name the index doesn't hold, and the either-order
   parts that apply.

## Acceptance criteria

- [ ] `shuyi docs --query draw_sprite` answers
      `shuyi_ui::frame::glyph_buffer::GlyphBuffer::add_sprite` among its
      first three hits, as an `Api` hit.
- [ ] `shuyi docs --query Bundle` lists `BasicData::bundle` among its
      `Api` hits. A game's author looked for it there, found nothing, and
      read the file a second way.
- [ ] The site's `/api/<crate>.txt` has no derived trait impl, `--plain`'s
      output is unchanged, and `llms.txt` gives each file's size and
      doesn't say to read one whole.
- [ ] `cargo xtask api-text --check` fails, naming the crate, when
      `crates/cli/api/` is out of date, and passes on this branch.
- [ ] `shuyi docs hit_cells` puts `GlyphBuffer::hit_cells` first, with its
      signature, and a made-up name answers that no item has it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the items-only writer on a type with derived and hand-written
  impls; `llms.txt`'s line for a crate.
- Unit: `api_chunks` on a small fixture copy (an item, its aliases);
  the stale-copy check on a fixture.
- Snapshot: the `docs` answer for `draw_sprite`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
