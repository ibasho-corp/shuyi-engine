---
id: "2893"
title: The site can be searched, over Learn, the problem codes and the how-to pages
type: infra
milestone: MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 2893 — The site can be searched, over Learn, the problem codes and the how-to pages

## Context

Split off 2843 (the README as a front door and the how-to pages) at its
**Split** line: steps 7 and 8, the site's search, past its 900 lines.

`site/config.toml` has `build_search_index = false`. 2801 left search as
a follow-up "if Learn grows" (`tickets/done/2801-*.md`). Learn now holds
the book, the problem codes' pages (`site/errors.sh`), the book's
project, and since 2843 the how-to pages, one for each skill of the pack
(`site/content/learn/how-to/`, written by `cargo xtask site-data` from
`skills/`). A person who wants "rebinding" or a problem code has no way
to find it but the menus.

**Milestone:** MVP, as 2843's was (Nick, 2026-11-28, `docs/decisions.md`,
*the first release's guards*).

## Scope

**In:**
- Site search over Learn, the problem codes and the how-to pages, with
  Zola's built-in index, a search box in the menu and a link to the API
  docs' own search.

**Out (do not do):**
- An in-session docs search for agents (the `docs` contract operation):
  3412's.
- A search service, a hosted index, or a JavaScript build step.

**Estimated size:** about 450 lines (code 250, tests 120, docs 80).

## Implementation steps

1. **The search index.** In `site/config.toml`: `build_search_index =
   true`, and a `[search]` table with `index_format =
   "elasticlunr_javascript"` (Zola 0.21 writes `search_index.en.js` and
   `elasticlunr.min.js`). Turn `in_search_index` off for the playground
   and the News feed pages if they crowd the results. Check
   `elasticlunr.min.js`'s license from the file Zola 0.21.0 writes
   (elasticlunr.js is MIT), commit its text under `site/static/`, and add
   its row to `THIRD_PARTY_ASSETS.md`.
2. **The search box.** `site/static/search.js`, plain JavaScript with no
   build step, as the site's other scripts: a box in `base.html`'s menu
   that loads the index on first focus, lists the top results with their
   section (book, problem code, how-to), works from the keyboard alone,
   and ends with "Search the API docs for …" linking
   `/api/shuyi/?search=<query>`. Without JavaScript the box is hidden.
   `site/check-build.sh` checks that the index exists and is under a
   budget: measure it once, set the budget at 1.5 times that, and write
   both in `site/README.md`.
3. **Docs.** `site/README.md`: the search (its rows in *What is where*).

## Acceptance criteria

- [x] Searching the built site for "quick start" lists the quick start
      first, "SH0001" lists that problem code's page, and "rebinding"
      lists the input how-to page.
- [x] `search_index.en.js` is under the budget written in
      `site/README.md`, and `check-build.sh` fails past it.
- [x] `elasticlunr.min.js` has its row in `THIRD_PARTY_ASSETS.md` and its
      license text committed.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `site/tests/search.mjs`, run with Node by CI's `site` job
  beside `ron-paint.mjs`, loads the built `search_index.en.js` and checks
  the three searches of the acceptance criteria.

## Completion notes

**Done.** The site has a search box at the end of its menu.

- `site/config.toml`: `build_search_index = true` and a `[search]` table
  (`index_format = "elasticlunr_javascript"`). Zola 0.21.0 writes
  `search_index.en.js` and `elasticlunr.min.js` into the build's root.
- `site/templates/base.html`: the box, a `form#site-search` with the
  `hidden` attribute and every text it shows; `site/static/search.js`
  (plain JavaScript, no build step) unhides it, loads the engine and the
  index the first time the box is focused, lists the best eight pages
  with their kind (Book, Problem code, How-to, News, Site), and ends the
  list with "Search the API docs for …", linking
  `/api/shuyi/?search=<query>`. Down, Up, Enter and Escape work it, with
  the focus kept in the box. `site/static/style.css` has its rules.
- `site/check-build.sh`: the index and the engine exist, the engine's
  license is in the build, the index is under its budget (measured
  3,236,113 bytes, budget 4,854,000), and every page loads `search.js`
  and has the hidden box. Checked that it fails past the budget, by
  running a copy with the budget set to 1,000.
- `site/tests/search.mjs`, which CI's `site` job runs after
  `ron-paint.mjs`: the three searches of the acceptance criteria, through
  the script's own `find` and the built site's engine and index.
- `site/static/elasticlunr-LICENSE.txt` (the project's MIT `LICENSE`) and
  its row in `THIRD_PARTY_ASSETS.md`. The file Zola writes says
  "elasticlunr … 0.9.6 … MIT Licensed".
- `site/README.md`: *The search*, its rows in *What is where*, and the
  checks.

**Deviations.**

- No section is left out of the index: News and the playground are 4 of
  its 152 pages and don't crowd the results (the ticket left this open:
  "if they crowd").
- "rebinding" lists the input how-to page second, after SH2204, whose
  title has the word; the criterion asks that it is listed, and only the
  quick start that it is first.
- The list always holds the best page of each kind, which the ticket
  didn't ask for: "rebinding" has nine pages today, the list shows
  eight, and the pages that only say the word in their text score
  within a tenth of each other, so a later PR adding one input page
  could have pushed the how-to out and failed the search's test for
  nothing of its own. Now the input how-to is listed while it is the
  best how-to for the word (its skill says it ten times, the next once).
- The index holds each page's whole text, so it is 3.2 MB as written
  (about 400 kB gzipped, as the host sends it). It is cut neither by
  `truncate_content_length`, which would hide words deep in a long
  chapter, nor by leaving the text out. No page loads it: only a reader
  who focuses the box does.

**Evidence by hand.** In the browser, on a build of `c1a254abd` (its
base `7a540b437`; `main`'s tip `fcb5bd6c3`, merged after, only refreshes
indexes and touches nothing under `site/`): typed "rebinding", moved the
mark with Down, opened the input how-to page with Enter; a word no page
has shows "No page of the site has all of these words." and the API
docs' link; Escape shuts the list; at 375 px the box takes its own row.
The API docs' link itself isn't followed there: `pages.yml` alone builds
`/api/`.

No break: the website only, nothing a game compiles or reads.

Follow-ups: none
