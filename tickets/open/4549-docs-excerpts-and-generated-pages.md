---
id: "4549"
title: "Each hit of shuyi docs shows the word it was found by, and building the website changes no answer"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/docs", "crates/cli/build.rs", "crates/xtask/src/llms/tests.rs"]
---

# 4549 — Each hit of shuyi docs shows the word it was found by, and building the website changes no answer

## Context

Found by the audit of 2026-12-22. Two faults in the docs search
([ADR-0154](../../docs/adr/0154-the-docs-search-bm25-over-an-embedded-corpus-at-the-pinned-revision.md)),
both read from the code. Neither is about the ranking.

**An excerpt can miss the word it was cut for.** `Hit::excerpt` says it
holds the text "from where it first holds the query's rarest term, at most
400 bytes". `excerpt_start` (`crates/cli/src/contract/docs.rs:271`) finds
the start of the *line* that holds the term, not the term:

- The line starts at byte 390 and the term is 60 bytes into it.
  `start + rarest.len() <= EXCERPT` holds, so the excerpt is bytes 0 to 400
  and ends before the term.
- The term is more than 400 bytes into one long line, such as a table row.
  The excerpt starts at the line and ends before the term.

The one test, `an_excerpt_starts_where_the_rarest_term_is`, has the term
near the start of a line, so it sees neither.

**The corpus depends on whether the site was built.** `crates/cli/build.rs`
skips `book/guides/**` and `errors/**` "so the corpus doesn't depend on
whether the site was built first". 2843 (done) later added a third
generated folder, `site/content/learn/how-to/` (`.gitignore:45`, written by
`cargo xtask site-data`), and `build.rs` doesn't skip it. In a checkout
where the site was built, `shuyi` embeds a second copy of all 19 skills.
Each skill section is then in the index twice, the document frequencies
shift, and the MCP server lists 20 more Learn pages.

**Why the guard missed it.** `the_docs_search_reads_each_learn_page_as_its_twin_does`
(`crates/xtask/src/llms/tests.rs:1797`) names the same two folders in a
list of its own (`generated`, line 1803). So the how-to pages are on both
sides of its comparison, and it passes. 3412 (done) fixed the class for the
folders of its day, in two hand-kept lists.

A released `shuyi` seems unaffected: `release.yml` runs only
`site/errors.sh`. The fault shows in a developer's checkout.

## Nick input

None.

## Scope

**In:**
- `excerpt_start` finds the term's own place.
- One list of the generated folders, read by `build.rs` and by the xtask
  test, with `how-to/` in it, and a test that holds it to `.gitignore`.
- ADR-0154 §2 names the third folder.

**Out (do not do):**
- The terms, the ranking and the guides as a source: 4071 does them. The
  helper below calls `tokens`, so it follows what 4071 changes there.
- What a hit carries besides its excerpt: 4550.
- Which folders cargo watches: 4251.

## Implementation steps

1. In `contract/docs/index.rs`, add a helper that gives the byte offset and
   the length of the first word of a text whose `tokens` hold a term. It
   scans words as `tokens` does.
2. In `excerpt_start`, with `at` that offset and `len` the word's length:
   - start at 0 when `at + len <= EXCERPT`;
   - else start at the word's line when the word ends within `EXCERPT`
     bytes of the line's start;
   - else start a few words before it, on a character's boundary
     (`excerpt` already writes the `…`).
3. Add `crates/cli/src/contract/docs/generated.rs` with one public
   constant, the folders under `site/content/learn` that a site build
   writes: `book/guides/`, `errors/`, `how-to/`. `build.rs` includes it by
   `#[path]`, as it does `example_text.rs`, prints `rerun-if-changed` for
   it, and skips `<folder>**` for each. `corpus` re-exports it.
4. The xtask test reads that constant in place of its `generated` list.
5. A test beside it reads `.gitignore`: each line
   `/site/content/learn/<folder>/` is in the constant, and each of the
   constant's folders has its line.
6. ADR-0154 §2, by the `write-adr` skill's rule for amending.

## Acceptance criteria

- [ ] A line that starts at byte 390 with the term 60 bytes into it, and a
      term 1,000 bytes into one line, each give an excerpt that holds the
      term.
- [ ] Guard: a property test over the embedded corpus. For each hit of a
      fixed list of at least 30 queries, the excerpt holds the rarest query
      term that the hit's text holds. It fails on today's code (checked
      before the fix, and said in the notes).
- [ ] With `site/content/learn/how-to/` written by `cargo xtask site-data`,
      `corpus::learn_pages()` answers the same pages as without it.
- [ ] Guard: a new ignored folder under `/site/content/learn/` that isn't in
      the constant fails the test of step 5.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `excerpt_start` on the two cases above, on a term split from a
  `CamelCase` word, and on a term after a multi-byte character.
- Property: the corpus test above.
- Unit (xtask): the constant against `.gitignore`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line, a `Guard:` line, and a
`Behaviour:` line for the excerpts.)*
