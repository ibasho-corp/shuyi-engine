# ADR-0293: The docs search answers a plain question, held by a list of questions

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4071 (this), 4072 (reading a hit whole), 3439 (API
  items as hits), 3489 (words from agents' runs), 4413 and 4414 (topics)
- **Amends:** ADR-0154 §3 (more chunks), §4 (the terms and the problem
  codes' place), §5 (the rows' targets, order, cap and note) and §6 (the
  guides as resources)
- **Governs:** `crates/cli/src/contract/docs.rs`,
  `crates/cli/src/contract/docs/`, `site/data/how-do-i.toml`,
  `evals/discovery.ron`

## Context

`docs` was built for a name (`add_sprite`). Asked as a game maker asks,
it missed: of 67 plain questions, 42 had their page neither in the first
three hits nor in a "how do I" row. The direction guides and the modules
weren't in the corpus, a word in the plural didn't find its singular,
`how` and `my` counted as words, and a problem code's page, short and
full of common words, came before the page that explains the thing.

## Decision

1. **The questions are data**, `evals/discovery.ron`: the words, the page
   that answers them, and where the words were seen. A test asks each and
   fails, naming the rank, when its page is in neither the first three
   hits nor a row. A change to the search is kept only if it fixes
   questions and breaks none.
2. **Two kinds join** (ADR-0154 §7): `guide`, each of `docs/guides/*.md`
   cut at its headings and titled with its status, since most directions
   are planned; and `module`, one chunk for each module that is `ready`
   or `building` in `docs/modules.ron`, with the command that adds it. A
   guide is also an MCP resource, `shuyi://guides/<file>`.
3. **A row of a table of words is a chunk**, titled by its first cell, in
   the glossary and in *Coming from another engine*. No other page's
   tables are cut.
4. **Terms:** the words a question is asked with are dropped beside the
   stop words, and a regular English plural and its singular share one
   key, in the chunks and in the query. A key may be no word (`statu`), so
   it is never shown. No other ending is cut: no question needed
   it, and `setting` isn't `set`.
5. **A problem code's page** is first when the query names the code,
   ranks with the rest when the query quotes the error (more than half of
   its title's words, or five words or more that are all on the page), and
   comes after every other hit otherwise.
6. **"How do I" rows:** a target may be a guide, a module, or a skill's
   section. The row with the most words asked is first, then the file's
   order, three at most. A row's `note` says what the engine can't do
   yet, and names no ticket.
7. **A weak match says so.** With no row asked, a best hit whose missing
   words weigh more (by rarity) than those it holds adds a line to
   `limits` that names them.

## Consequences

- All 71 questions (four more since) find their page. A page renamed, or a new page that
  crowds one out, fails the test with the rank.
- A job people ask for is added as a question first, then a page's words
  or a row.
- `HitKind` has two more values and a row a `note`: additions, so the
  contract's version stays (ADR-0150).

## Alternatives considered

- **Leaving Markdown link targets out of the index**: measured on the
  questions, it fixed none. Not kept.
- **Leaving the wrong answers of *Check yourself* out**: it fixed none
  either, so ADR-0154 §3 still holds for `check`.
- **A full stemmer** (Porter's): joins words that differ here, and no
  question needed more than plurals.
- **Fewer points for a problem code's page**: a factor to tune, where a
  rule says when an error is what is asked.
- **Embeddings**: refused in ADR-0154, for the same reasons.
