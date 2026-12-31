# ADR-0291: A text budget fails only the branch that grew the text, and a raise gives a new reason

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 3989 (this), 2876 and 2886 (`llms-full.txt` over its
  budget), 2890 (the book's budget), 3513 (ADR-0220), 4413 (the docs by
  topic), 3580 (a red `main`)
- **Amends:** ADR-0197 §2 (inside the margin or over the budget, the branch
  that grew Learn fails and any other is warned), ADR-0220 §3, §4 and §5
  (over a cap is an error only on the branch that grew the text or moved the
  cap; a loose cap is a warning; a raise needs a new comment line)
- **Governs:** `crates/xtask/src/text_budget.rs`,
  `crates/xtask/src/text_budget/`, `crates/xtask/src/llms/growth.rs`,
  `crates/xtask/src/book/budget.rs`, `crates/xtask/src/context.rs`,
  `tools/book-budget.ron`, `tools/context-budget.ron`

## Context

Three checks hold a text to a size: `cargo xtask llms` (`llms-full.txt`),
`check-book` (each page of the book) and `check-context` (what an agent
reads whole). Each compared the checkout's size with a cap, so it failed
whoever pushed next. Two PRs that each fit merge, the sum is over, and
`main` and every open PR are red until somebody trims a text they never
touched. Between 2026-12-16 and 2026-12-21, 24 of `ci.yml`'s 130 failed
runs were a text budget, 10 of them on `main`. No PR re-runs on its base
before it merges (decision of 2026-11-28), so the race stays.

`llms-full.txt`'s warning inside its margin showed on every PR alike, and
nobody acted on it. A raised cap needed a comment, and an old comment
answered for every later raise.

## Decision

1. **One rule, one function.** `text_budget::hold` takes a text's size and
   cap in the checkout and at the branch's base. Over the cap is an error on
   a branch that grew the text, lowered its cap, or moved the cap and left
   the text as long. It is a warning on any other branch, on one that shrank
   the text and left it over, and where there is no base: `main` and a
   release. A base that can't be read excuses nothing: an error.
2. **The base** is `adr_index::guard_base`'s: a PR's in CI, the merge base
   with `origin/main` by hand. `cargo xtask llms` takes it as `--base`.
3. **`llms-full.txt` is held to its budget less its margin.** The base's
   site is not built. `llms/growth.rs` sums what each source gives the file
   on both sides: a page of Learn it holds, without the passages it leaves
   out and with the lines its snippets show, and the title of a page it
   lists. The base's file weighs less by the difference, and the error names
   the pages that grew the most. The sums are kept by page, so a cap on some
   of the pages is held by the same rule.
4. **Under a cap is no error.** `check-book` notes the lower cap of a page
   10 % under its row's. `check-context` warns of a cap more than 5 % above
   its file, whoever changed it.
5. **A raise needs a new reason**, in both budget files: a comment line,
   right above the row or at its end, that the base's row lacks
   (`text_budget::raises`). A reworded line passes: a reviewer sees it.
6. **One headroom.** The cap `check-book` names is `context::cap_for`, the
   count and 5 % rounded up to the next 100, not the next 100 alone, which
   left no room for a paragraph.

## Consequences

- A race leaves `main` green with a warning, and the next PR that grows the
  text trims it or raises the cap. A text can stay a little over until then.
- While `llms-full.txt` is inside its margin, a PR that adds to Learn must
  trim as much as it adds. That is the ratchet: 380 000 bytes is the size
  the file may grow to freely.
- A saving in a file `check-context` caps is kept only if somebody lowers
  the cap: a PR that trims is never refused.
- A test never asserts that the repository's own texts are under their caps:
  it would fail every PR again. The checks do.

## Alternatives considered

- **A merge queue, or an up-to-date rule.** Declined (decision of
  2026-11-28).
- **Build the base's site and weigh its file.** Exact, and it costs the
  `site` job a second build with its copy scripts.
- **Sum the sources' whole files.** A passage for a newcomer, a project's
  step or a test beside a snippet would fail a PR that adds nothing to the
  file.
- **Raise the caps.** It buys weeks, and the next race is the same.
