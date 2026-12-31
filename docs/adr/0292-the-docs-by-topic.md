# ADR-0292: The docs by topic: a small llms.txt, a capped file per topic cut at headings, and no cap on llms-full.txt

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4413 (this), 4414 (new games are sent to the topics
  and to `shuyi docs`), 4071 and 4072 (the search), 3989 (ADR-0291), 2876
  (ADR-0197)
- **Supersedes:** ADR-0197 §2 (the margin), §3 (the budget of
  `llms-full.txt`)
- **Amends:** ADR-0197 §1 (a page read by name has its line in its section's
  twin, not in `llms.txt`), ADR-0291 §3 (its rule holds each topic and
  `llms.txt`, in place of `llms-full.txt`)
- **Governs:** `crates/xtask/src/llms.rs`, `crates/xtask/src/llms/`,
  `site/data/doc-parts.toml`, `site/llms-header.md`

## Context

`llms-full.txt` held Learn in one file of at most 400 000 bytes, about
100 000 tokens, for an agent to read whole. On 2026-12-31 it was 399 852
bytes, so any chapter's growth failed every PR. Nick, that day: "100,000
pre-fill is too much, we should be partitioning and having search strategies
better than this".

`llms.txt`, which an agent reads first, was 35 291 bytes: a line for each of
some 180 pages and crates, most of them read by name or never.

Ten chapters fill the full file. Three are over 40 000 bytes alone, so a
topic can't always be whole pages.

## Decision

1. **The parts are data.** `site/data/doc-parts.toml` lists the topics: each
   an `id`, a `title`, its `answers` (the questions it answers, in a game
   maker's words) and its `pages`. An entry is a page of Learn, or a page
   from one `##` heading on, up to the page's next entry in any part.
2. **A part is a file**, `/llms/<id>.md`, of at most `cap` bytes, 40 000: the
   text `llms-full.txt` holds for its entries, under links to the whole
   pages. A link to a heading of the same page goes to the page's twin.
3. **Each page is in exactly one part.** `cargo xtask llms` fails on a page
   in none, an entry in two, an entry that names nothing, and a cut page
   whose start is in no part.
4. **Pages read one at a time are in no part:** a project's steps, the
   guides, the how-to pages, the problem codes. Their section's twin ends
   with their list, and `llms.txt` has one line for the section. So has a
   page written whole for a newcomer.
5. **`llms.txt` is at most 10 000 bytes** (`INDEX_BUDGET_BYTES`). The API's
   crates move to `/llms/api.md`.
6. **Every link** of `llms.txt`, the parts, the lists and `api.md` is
   checked.
7. **A cap is held by ADR-0291's rule**, each part's and `llms.txt`'s: over
   it, a branch that grew that file since its base fails, and any other, and
   `main`, is warned. The base's Learn is cut by the base's list, so the
   sizes are of the files an agent gets: a section moved to a part counts as
   that part's growth. The error names the pages and sections that grew.
   There is no margin under a cap: a race leaves a part a little over, with
   `main` green, and the next PR that grows it moves or trims a section.
8. **`llms-full.txt` stays, with no cap**, as a file to download and search.
   Each release attaches and attests it, and the site keeps each released
   version's copy.

## Consequences

- An agent reads about 2 500 tokens, then one topic of at most 10 000, where
  it read 109 000.
- A chapter that grows can only fail on its own topic, and moving a section
  to another part is one line of data.
- A new page of Learn needs its line in the list. The error says so.
- An agent that picks the wrong topic pays for a second one. The `answers`
  are what it picks by; 4414 tests them against real questions.
- A released version has no topics: `cargo shuyi docs` answers for it, from
  the docs of the engine the game pins.
- A page cut into parts must write its links inline: a reference's
  definition stays in the section that holds it.

## Alternatives considered

- **Raise the cap of `llms-full.txt`.** It buys weeks, and an agent still
  reads everything to find one thing.
- **A file per page, the twins alone.** They exist. Three chapters are over
  40 000 bytes, and an index of every page is the 35 000 bytes this removes.
- **Split the chapters themselves.** They are written for people in the
  book's order, and an agent's topic is not a chapter's (2891 splits one for
  its readers' sake).
- **Cut by size, not by heading.** A cut in the middle of a section moves
  with every edit, and no line can say what each piece answers.
- **Search alone.** It needs the tools installed, and an agent with only a
  URL has none.
