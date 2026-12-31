---
id: "4408"
title: "llms.txt gives the problem codes one line instead of 75, and names the skills and the examples before them"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/xtask/src/llms.rs", "site/errors.sh", "site/README.md"]
---

# 4408 — llms.txt gives the problem codes one line, and names the skills and the examples before them

## Context

Found twice by the audit of 2026-12-22, by reading the code. `llms.txt` is
the page an agent with no training on Shuyi is told to fetch first.
`llms_txt` (`crates/xtask/src/llms.rs:1717-1728`) writes a line for every
page of every section of Learn, the problem codes' too:

```text
- [SH0001: The command's arguments or input are wrong](https://shuyi.dev/learn/errors/sh0001/index.md)
```

There are 75 codes (counted in `crates/cli/errors/`), about 110 bytes a
line, so about 8,200 bytes or 2,000 tokens at four bytes each. That is
computed from the titles; the site wasn't built. The list grows with each
code. An agent never picks a code from a list: the tools print the code, and
`cargo shuyi explain <code>` prints its page.

**The order puts them in the way.** `sections` (line 809) sorts by weight,
then by path. The book, `errors/` and `how-to/` all have weight 0, so the
codes stand between the book and the how-to pages, which are the skills,
task by task.

**The examples aren't named.** `examples/hello-grid`, `examples/snake` and
`examples/trails` each have a `README.md`. Skills point to them as the model
to follow, and `llms.txt` has no line for them.

**This changes a decision.** [ADR-0197](../../docs/adr/0197-llms-full-txt-lists-the-pages-read-by-name-and-warns-near-its-budget.md)
§1 says that a lookup section's pages keep their `llms.txt` lines, and 2876
(done) asked for the same. Its reason for a list was that an agent must be
able to see which codes exist. `llms-full.txt` keeps that list, and this
ticket puts it on the codes' own page too, one step from `llms.txt`. Today
that page's twin, `/learn/errors/index.md`, names none of them:
`lookup_list` is added in `full_twins` only (line 306).

The gain is small, and is had once for each session that reads the file. The
one recorded smoke run never fetched it (`evals/smoke/91fefa9b.md`).

## Nick input

None.

## Scope

**In:**
- A new key, `extra.by_name = true`, that `site/errors.sh` writes on the
  codes' section. `llms_txt` writes such a section as its own line, saying
  how many pages it has and that `cargo shuyi explain <code>` prints one.
- The section's own twin ends with the list of its pages (`lookup_list`).
- `site/errors.sh` gives the section a weight that puts it after the how-to
  section.
- A section *Examples* after Learn's: a line for each `examples/*/README.md`
  with its title and first sentence, linked to its raw file at the commit,
  as the contract's link is.
- An amendment to ADR-0197 §1, with the reason above.
- **From 4413 (done, ADR-0292):** the codes have their one line in
  `llms.txt` and their list on their own page's twin, as the guides and the
  how-to pages have, with no new key. So only the *Examples* section is left
  here, inside the index's budget of 10,000 bytes (`INDEX_BUDGET_BYTES`).
  Strike the other bullets, their steps and criteria, and the title's first
  half.

**Out (do not do):**
- The guides' lines. They have `extra.lookup` too
  (`crates/xtask/src/guides.rs:568`), but an agent chooses a direction from
  them, and 2888 marks the planned ones there. That is why this needs a key
  of its own.
- `llms-full.txt`'s content and budget.
- The API section's words and sizes: 3439.

## Implementation steps

1. `front_matter` reads `by_name` beside `lookup`. A section with it is
   still `Kind::Lookup`.
2. `llms_txt`, and its sentence on pages read by name (line 1710). Reword
   `lookup_list`'s first sentence, which says "This file lists", so that it
   is true in a twin too.
3. The weight and the key in `errors.sh`, and its comment. Check that the
   weight moves nothing on the site: no template lists Learn's sections by
   weight today (`site/templates`, searched 2026-12-22).
4. The examples' lines. `check_links` already checks a raw link against the
   checkout.
5. ADR-0197, and *The docs for agents* in `site/README.md`.

## Acceptance criteria

- [ ] No line of `llms.txt` links into `learn/errors/` but the section's
      own.
- [ ] `/learn/errors/index.md` links every code's page.
- [ ] The how-to section comes before the problem codes, and the three
      examples have a line each.
- [ ] Every guide keeps its line.
- [ ] The notes give `llms.txt`'s bytes before and after, from a built site.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/xtask/src/llms/tests.rs`): the fixture of `with_lookup`
  with `by_name`: its pages are absent from `llms.txt` and listed in the
  section's twin. Without the key, the test
  `a_lookup_sections_pages_are_listed_in_the_full_file_not_held` stays as it
  is.
- Unit: `the_problem_codes_section_is_a_lookup` also asks for `by_name`.
- Unit: an example with no `README.md` gets no line.
- Snapshot: the `llms.txt` of the fixture site.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
