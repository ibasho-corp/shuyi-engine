---
id: "4550"
title: "shuyi docs answers in one call: the best match carries its section's text, and every hit and link names an address the agent can read"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4071", "4072"]
nick_input: none
completed:
touches: ["crates/cli/src/contract/docs", "crates/cli/src/mcp/resources.rs", "docs/contract.md"]
---

# 4550 — shuyi docs answers in one call

## Context

Found by the audit of 2026-12-22, by reading the code. 4071 makes the right
page come first, and 4072 lets an agent open what it found. After both, an
answer still costs a second call, and some addresses it gives lead nowhere:

- **The best answer has no text.** A how-do-I row (`HowRow`,
  `crates/cli/src/contract/docs.rs:132`) has a path and an anchor only.
  Each hit has at most 400 bytes. So even a perfect first answer needs
  another call.
- **The URL is another revision's.** `Hit::url` and `HowRow::url` point to
  `ENGINE_SITE` (`crates/cli/src/contract/new.rs`), whose docs follow
  `main`. ADR-0154 embeds the corpus so that an answer matches the engine
  the game pins. No field gives the pinned address
  (`shuyi://learn/<path>`, `skill://<name>/<path>`), though the MCP
  server's instructions describe the scheme.
- **Links inside a page can't be followed.** `mcp/resources.rs:8` says a
  Learn page's text is "as its Markdown twin reads it". The twin's links go
  through `rewrite_links` (`crates/xtask/src/llms.rs`). The corpus's `clean`
  (`contract/docs/corpus.rs:229`) never touches links. An agent reads
  `[chapter 6](@/learn/book/games-and-screens.md#asking-the-screen-below)`,
  which is Zola's own form. 280 lines in 26 Learn pages hold such a link
  (counted), 158 of them in the glossary. A picture comes out as
  `/shots/<example>/<name>.png`, which is no address either.
  `a_page_reads_as_its_twin` looks for leftover shortcodes only.

The saving is an estimate: one round trip for each question whose first
answer is right, and the rest of a page that was read for one section.

## Nick input

None.

## Scope

**In:**
- **`text`** on `DocsOutput`: the whole section of the best answer (the
  first how-do-I row, or the first hit when there is no row), up to 3,000
  bytes, cut at a paragraph, with a line in `limits` when it was cut. It is
  filled only when the match isn't one that 4071 calls weak.
- With `text` filled, each hit's excerpt is at most 160 bytes, so the
  answer doesn't grow much.
- **`uri`** on `Hit` and `HowRow`: `shuyi://learn/<path>#<anchor>` or
  `skill://<name>/<path>`, and none where no resource serves the hit. The
  field docs of `url` say that it follows `main`.
- **Links in a page's text.** `corpus::learn_page` rewrites, outside code:
  - `@/learn/<path>` to `shuyi://learn/<path>`, the anchor kept;
  - a link to a page the corpus leaves out: a problem code's to
    `cargo shuyi explain SHNNNN`, a how-to page's to its
    `skill://<name>/SKILL.md`, a guide's to the resource 4071 made;
  - anything else under `@/` (four links to `@/examples/hello-grid.md`), and
    a picture's `/shots/…`, to the site's full URL.

**Out (do not do):**
- The ranking and the terms: 4071 (done by then).
- `--read` and the anchor on `resources/read`: 4072 (done by then). This
  ticket uses its reader.
- A Markdown parser in `shuyi`: a scan for `](@/` and `](/` that skips
  fenced and inline code is enough.
- One shortcode reader for the corpus and xtask: 3450.
- `HitKind::Api` hits: 3439.

**Estimated size:** about 500 lines (code 180, tests 220, docs 100).

## Implementation steps

1. Measure first, and put the numbers in the notes: the answers' bytes for
   ten queries of `evals/discovery.ron`, and today's size of `tools/list`.
2. **Make room in the tool list.** `TOOLS_LIST_BUDGET`
   (`crates/cli/src/mcp.rs:1646`) is 155,648 bytes and only goes down. The
   list was 155,412 when it was set, so the new fields need room made
   first.
3. The links in `corpus::learn_page`, and the module docs that say where a
   page's text differs from its twin's.
4. `uri`, then `text` with its cut and its limit, then the shorter excerpts.
   `text(&DocsOutput)`, the people's form, prints the section too.
5. `cargo xtask` or `shuyi schema` for the schemas, `docs/contract.md`, the
   book's *Tools for agents*, and an amendment to ADR-0154.

## Acceptance criteria

- [ ] For every case of `evals/discovery.ron` that passes on its first
      answer, `text` holds that section's text or its first 3,000 bytes.
- [ ] Every `uri` in an answer reads through `resources/read` (a test over
      all chunks of the corpus).
- [ ] Guard: no Learn page's text, outside code, holds `](@/` or `](/`, and
      each `shuyi://` and `skill://` link in every page reads.
- [ ] The ten queries' answers are at most 25 % larger than before, with the
      sizes in the notes.
- [ ] `TOOLS_LIST_BUDGET` isn't raised.
- [ ] The contract's version doesn't rise: the fields are additive.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the link rewrite on each kind of target, in inline code and in a
  fence; the cut at a paragraph, with and without its limit.
- Integration: the tests over every chunk and every page.
- Snapshot: one answer with `text`, one with a weak match and no `text`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line, and `Behaviour:` lines for
the shorter excerpts and the links.)*
