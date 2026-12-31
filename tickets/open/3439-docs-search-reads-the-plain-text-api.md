---
id: "3439"
title: "shuyi docs searches the API too: the plain-text listing as Api hits, and the doc aliases as their terms"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
tier: 2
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
embeds a tracked copy, which a job on `main` keeps current.

**The site's own listings are too big to read** (added 2026-12-21).
`llms.txt` offers each crate's items "to read or search whole"
(`crates/xtask/src/llms.rs`, about line 1744). `shuyi_ui.txt` is 1,125,845
bytes, `shuyi_cli.txt` 1,030,206, `shuyi_assets.txt` 752,001 and
`shuyi_core.txt` 436,164. An agent that follows the advice fills its
context. In those four, about 6,100 lines (394 KB) are headers of derived
trait impls (`Clone`, `Debug`, serde's).

**Two costs the first plan left out.** Today's corpus is about 1.45 MB,
indexed afresh in each process in about 0.2 s in a debug build (ADR-0154
§2 and §4). Those four listings without their derived impls are about
2.95 MB more. And one BM25 index over both would change every term's
rarity and the average length, so `play a sound` could fill with function
signatures. So the copy has a size budget, and the API has an index of
its own that a plain question never reads.

**Agents read the source for what `docs` doesn't answer.** The audit of
2026-12-22 counted, in the 313 transcripts of one real game, 962 logged
shell calls (in 83 of them) that name the engine's source, 276 of them
searching for `pub fn`, `pub struct` and the like, and 36 (in 16) that run
`cargo shuyi docs` or `explain`. The 962 include reads of clones and
repeated log lines; a narrower count, cargo's checkout only, found about
249 against 25.

Amended 2026-12-22 (audit): a size budget, a separate index for the API, and a daily job on `main` that rewrites the copy, in place of failing each PR; an API hit also says where the item's code is.

## Nick input

None.

## Scope

**In:**

- **A tracked copy** of the listing, `crates/cli/api/<crate>.txt`, one
  per crate of `site/data/api.toml`, written by `cargo xtask api-text
  --items crates/cli/api`. One line an item: its path, its signature with
  each module path cut to its last name, its first doc sentence and its
  aliases, and its source file and line in the engine's repository (from
  rustdoc JSON's `span`; check its shape in the pinned nightly's JSON). A
  field and a method are items. No `impl` line, so a change to a trait
  impl doesn't move it. `cargo xtask pr-size` counts it as
  generated (`is_generated`).
- **A size budget** for `crates/cli/api/`, a constant set from the
  measured size plus a tenth. The writer refuses to write past it, so the
  job below can't push a copy that turns `main` red, and a test holds the
  tracked files to it.
- **The site's files, by the same writer.** `/api/<crate>.txt` (`--out`,
  which pages.yml runs) holds the items only too, with no derived trait
  impl. `--plain`, which the change feed reads, stays complete.
- **`llms.txt` stops saying "read whole".** It names the prelude and
  `shuyi docs <name>` first (and `shuyi docs --api <path>` once it is
  there), then the files, each with its size.
- **After this PR's first copy, only `main` writes it.** A second job in
  `.github/workflows/adr-index.yml`, on its daily schedule and by hand,
  in the same environment (it holds the deploy key, ADR-0182 §4): it
  installs the pinned nightly, runs `api-text --items`, and pushes when
  the files differ, by the same push-and-retry step. It doesn't run on
  each merge, because it builds the rustdoc JSON of every crate, which
  the light build of the other job never does. So the copy may be a day
  behind `main`. An amendment to ADR-0182 records it (`write-adr`).
- **The check:** `cargo xtask api-text --check` (CI's `api` job) prints a
  notice when the tracked copy is stale, naming the crates, and doesn't
  fail. With `--release` it fails. It compares without the source line
  numbers, so an edit that only moves lines doesn't make the copy stale;
  the daily job still writes the new numbers. `docs/releasing.md`, *Before a
  release*, gains the step that runs it at the release commit.
- **The corpus:** `HitKind::Api`; `corpus::api_chunks` cuts the copy
  into one chunk per item (title: its path; text: its signature, its
  first doc sentence and its aliases, so an alias is a term of the item
  it names). They are not added to `corpus::chunks`: they get an `Index`
  of their own, built on first use.
- **When `docs` reads it**, one rule in `docs::search`:
  1. `kinds` names `api`. With `api` alone, only API hits are answered.
  2. The query names an item: a word of it has `_`, `::` or an inner
     capital, or the query is one word that starts with a capital. A
     problem code (`SH2203`) is no such name. The API's hits come first,
     at most half of `limit`, then the docs' hits as today. An item whose
     last name is the query, whatever its letter case, comes before the
     other API hits.
  3. The docs index finds nothing. Then the API's hits are the answer.

  Any other query never builds the API index, and its answer is as today.
  Scores of two indexes can't be compared, so `Hit::score`'s doc says a
  score compares only among the `api` hits, or among the others. An
  amendment to ADR-0154, whose §7 has the API join the one corpus,
  records the second index.
- **The answer** names an `Api` hit's URL in rustdoc's HTML on the site
  (`api/<crate>/…`), or none when the path doesn't map to a page.
- **Where the code is.** An `Api` hit also carries `source`, the item's
  file and line in the engine's repository, and `local`, that file's
  absolute path in the checkout this `shuyi` was built from, only when the
  file is there. Both are new fields of `Hit`, left out of other hits.
  `local` only names a path: what 4072's reader opens doesn't change, and
  the source stays the last place to look (3745).
- **Either order with 4401:** if 4401 is done, nothing to do: the tracked
  copy is written from the corrected text; if not, 4401 writes the copy
  `crates/cli/api/` again when it lands. Before 4401, a struct variant's
  fields have no item in the index
  (`crates/xtask/src/rustdoc_index.rs:132`), so "no line without an item
  in the index" would drop them from the copy, and `first_sentence`
  (`crates/xtask/src/api_text.rs`) prints `^[a-z0-9_-]{1,64}$` as
  `^a-z0-9_-{1,64}$`.

- **A name the index doesn't hold.** A query that is one name (a type, a
  function) and matches no item says so first, then the nearest hits.
  Today `docs hit_cells` answers two unrelated pages and never says it.
- **Either order with 4413** (an `llms.txt` of 10,000 bytes): if 4413 is
  done, the API's list is `/llms/api.md`: write the words and the sizes above
  there, and leave `llms.txt`'s one line; if not, write them in `llms.txt`,
  and 4413 moves them.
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

- How the docs' own hits are ranked, and which pages are searched
  (4071 does it). Its cases (`evals/discovery.ron`) are plain questions,
  which never read the API's index.
- Rustdoc's own search and the aliases: 3413 (done). One file a module on
  the site: `docs --api` answers that.

**Estimated size:** about 1,050 lines (code 480, tests 360, docs 210),
estimated from the steps; the tracked copy is left out of the count as
generated.

**Split:** past 1,000 lines, split off the daily job and its ADR
amendment into a new ticket; the copy is then rewritten by hand before a
release.

## Implementation steps

1. `--items <dir>` in `api_text.rs`, with the size budget, and
   `--check`'s comparison with `crates/cli/api/`.
2. The copy written, and `pr_size::is_generated` naming it. Record its
   size, and `shuyi docs play a sound`'s and `shuyi docs draw_sprite`'s
   times in a debug build before and after, in the completion notes.
3. `HitKind::Api`, `corpus::api_chunks` over a `shuyi_embed` table of
   `crates/cli/api`, the second `Index`, and `docs::search`'s rule.
4. The daily job in `adr-index.yml`, the release step and the two ADR
   amendments.
5. The contract's schema for the new kind (a version rise only if
   ADR-0151's rule says a client breaks: an added enum value of an
   answer).
6. Docs (the `document` skill): the book's *Tools for agents* says
   `docs` finds API items and their aliases.
7. The answer for a name the index doesn't hold, and the either-order
   parts that apply.

## Acceptance criteria

- [ ] `shuyi docs draw_sprite` answers
      `shuyi_ui::frame::glyph_buffer::GlyphBuffer::add_sprite` among its
      first three hits, as an `Api` hit.
- [ ] `shuyi docs Bundle` lists `BasicData::bundle` among its
      `Api` hits. A game's author looked for it there, found nothing, and
      read the file a second way.
- [ ] For every `ask` phrase of `site/data/how-do-i.toml`, the answer is
      the one the docs index gives alone, with no `Api` hit unless that
      index found nothing (a test over all of them).
- [ ] `docs SH2203` still puts that code's page first.
- [ ] An `Api` hit's `source` names the file and line that declare the
      item, and `local` is there only when that file exists (tests).
- [ ] A copy that differs only in source line numbers passes `api-text
      --check --release`.
- [ ] A test fails when `crates/cli/api/` passes its size budget.
- [ ] The site's `/api/<crate>.txt` has no derived trait impl, `--plain`'s
      output is unchanged, and `llms.txt` gives each file's size and
      doesn't say to read one whole.
- [ ] When `crates/cli/api/` is out of date, `cargo xtask api-text
      --check` passes with a notice naming the crate, and with
      `--release` it fails.
- [ ] `shuyi docs hit_cells` puts `GlyphBuffer::hit_cells` first, with its
      signature, and a made-up name answers that no item has it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the items-only writer on a type with derived and hand-written
  impls; `llms.txt`'s line for a crate; which queries read the API's
  index (`add_sprite`, `HitKind`, `Bundle`, `SH2203`, `play a sound`,
  `How do I move`), and the order of a mixed answer.
- Unit: `api_chunks` on a small fixture copy (an item, its aliases);
  the stale-copy check on a fixture.
- Snapshot: the `docs` answer for `draw_sprite`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
