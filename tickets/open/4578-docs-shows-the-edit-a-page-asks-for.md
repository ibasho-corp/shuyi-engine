---
id: "4578"
title: "An agent that reads a chapter through `docs` or as an MCP resource sees the edit the page asks for"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4578 — `docs` shows the edit a page asks for

## Context

From the audit of 2026-12-22, read in the code. The corpus behind `shuyi
docs` drops every `try_it` shortcode: `("{{", "try_it") => {}`
(`crates/cli/src/contract/docs/corpus.rs:285`). The MCP resources of the
Learn pages (3434, done) serve the same text. The website's Markdown twin
keeps them, each edit as a `diff` (`try_it`,
`crates/xtask/src/llms.rs:1224`). So one page reads two ways.

The book calls it 46 times, and often it is the point of the sentence
before it. An agent reads:

- `rules-as-commands.md:114`: "Here, planting stops costing a seed:", then
  nothing, then "That's one line of the rules." Which line is never said.
- `frame-and-skins.md:205`: "changing the look changes one line of the
  skin:", then nothing.
- `box-pusher/01-new.md:137`: "Open `en.ron`, make this change, save", then
  nothing.

ADR-0154 §3 says a page is read as its twin reads it, and lists "`try_it`
dropped" with no reason. A `try_it` is mostly pictures, which is the likely
one. But its edits (`file`, `find`, `replace`) and its `alt` and `after`
sentences are text.

No open ticket fixes it. 3450 shares the shortcode readers between the two
programs, and leaves the corpus's own loop and its output as they are.

## Nick input

None.

## Scope

**In:**
- **`site/tutorial/tries.toml` is embedded** through the `tutorial` table
  `crates/cli/build/embedded.rs` already lists. That table skips `**/*.toml`: let
  the one file at its root through, and still skip each step's
  `Cargo.toml`. So no new path outside the crate is named, which 4247 would
  have to carry into the package.
- **`clean` expands a `try_it`:**
  - with edits: for each, ``In `<file>`:`` and a `diff` block, the lines
    of `find` with `- ` and of `replace` with `+ `, as the twin writes
    them, then the `after` sentence;
  - with none: the `alt` sentence, since there it is only a picture;
  - a name the list lacks goes to `unknown`, as a missing snippet does.
- **Held equal to the twin.** The xtask test that holds each page's headings
  and snippet code equal to its twin's compares the `diff` blocks too.
- **The words that say it is dropped:** the module doc of `corpus.rs`,
  `docs/contract.md:1969`, and ADR-0154 §3 (an amendment, `write-adr`).

**Out (do not do):**
- The pictures, or links to them: `docs` answers text.
- The search's ranking (4071).
- Reading a page whole on the command line (4072).

**Either order with 3450:** if 3450 is done, the arguments are read with its
`crates/cli/src/shortcodes.rs`, and its stored copy of the corpus, if it
keeps one, is made again; if not, 3450's "byte-equal before and after" is
measured with this in.

## Implementation steps

1. See the test fail first: a page with a `try_it` with edits, whose text
   must hold the `diff`. `corpus/tests.rs:69` asserts today that a `try_it`
   leaves nothing: it changes.
2. `build.rs`, then a small reader of the tries in `corpus.rs`. It needs
   `alt`, `after` and `edits` only, and is read once
   (`std::sync::LazyLock`).
3. `clean` and the xtask test.
4. Run the queries of `crates/cli/src/contract/docs/tests.rs`, and of
   `evals/discovery.ron` if it exists. If one gets worse, leave the `- `
   lines out of what is indexed, and keep them in what is shown.
5. The docs, the ADR.

## Acceptance criteria

- [ ] `corpus::learn_page("book/rules-as-commands.md")` holds `- self.seeds
      -= 1;` and `+ self.seeds -= 0;` after "stops costing a seed:".
- [ ] **Guard:** the xtask test fails when a page's `diff` blocks differ
      between the corpus and the twin. It runs over every page.
- [ ] No Learn page has an entry in `unknown`.
- [ ] The table stays under ADR-0154's 600 KB, and the notes say how much
      `shuyi` grew (about 16 KB, estimated from the file).
- [ ] No pinned query of the docs tests has a worse rank.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a try with one edit, with two, with none, and a name that isn't in
  the list.
- Integration: the xtask comparison over the real pages.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
