---
id: "2893"
title: The site can be searched, over Learn, the problem codes and the how-to pages
type: infra
milestone: MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] Searching the built site for "quick start" lists the quick start
      first, "SH0001" lists that problem code's page, and "rebinding"
      lists the input how-to page.
- [ ] `search_index.en.js` is under the budget written in
      `site/README.md`, and `check-build.sh` fails past it.
- [ ] `elasticlunr.min.js` has its row in `THIRD_PARTY_ASSETS.md` and its
      license text committed.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `site/tests/search.mjs`, run with Node by CI's `site` job
  beside `ron-paint.mjs`, loads the built `search_index.en.js` and checks
  the three searches of the acceptance criteria.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
