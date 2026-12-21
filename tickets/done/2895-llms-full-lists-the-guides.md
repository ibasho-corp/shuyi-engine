---
id: "2895"
title: llms-full.txt lists the guides rather than holds them, and fits its budget again
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 2895 — llms-full.txt lists the guides rather than holds them, and fits its budget again

## Context

CI's `site` job fails on `main` at a5656b09a (run 50704780086, job
156461684198) and on every open PR: its step *Check the docs for agents*
says `llms-full.txt is 400954 bytes, over its budget of 400000`
(`FULL_BUDGET_BYTES` in `crates/xtask/src/llms.rs`).

**The merges that crossed it.** Three PRs merged one after the other:
#1094 (ticket 4151), #1088 (ticket 2431) and #1090 (ticket 2429). Each
fitted the budget on its own base; together they passed it. There is no
merge queue (decision of 2026-11-28), so nothing builds the three
together before the last one lands.

**It came back, a third time.** Ticket 2876 (2026-12-04) made the
problem codes a lookup section, listed rather than held; ticket 2886
(2026-12-15) left out the glossary's rows for a newcomer to programming,
to making games or to Rust. Learn grows on most merges, and the room
each made ran out. Ticket 3989 is the lasting guard: it makes the PR
that grows the file inside its margin fail, rather than warn.

**What can go.** ADR-0197's rule: a section an agent reads one page at a
time, by name, is a lookup section, whose pages `llms-full.txt` lists,
each title linked to its own twin, rather than holds. The guides fit it:
18 pages (`docs/guides/`, copied to `site/content/learn/book/guides/` by
`cargo xtask site-data`), 27 880 bytes of `llms-full.txt`, most of them
a short planned note, each for one kind of game. An agent making a game
reads the one guide of its kind, by name, never all of them at once.
The rule is ADR-0197's; it needs no new ADR.

## Nick input

None.

## Scope

**In:**
- The guides' `_index.md`, which `cargo xtask site-data` writes
  (`site_pages` in `crates/xtask/src/guides.rs`), sets
  `extra.lookup = true`, so `cargo xtask llms` lists the guides in
  `llms-full.txt` as it lists the problem codes.
- The test of that page, `llms.rs`'s module doc and `site/README.md`'s
  paragraph on `llms-full.txt`.

**Out (do not do):**
- Raising `FULL_BUDGET_BYTES` or changing `FULL_MARGIN_BYTES`.
- Editing any guide's or chapter's text.
- Making the PR that grows the file inside its margin fail: ticket 3989.

## Implementation steps

1. `crates/xtask/src/guides.rs`, `site_pages`: the index's front matter
   gains `[extra]` and `lookup = true`, with a comment saying why.
2. `crates/xtask/src/guides/tests.rs`, `the_book_s_pages_follow_the_readme`:
   the index holds it.
3. `crates/xtask/src/llms.rs`'s module doc and `site/README.md`.

## Acceptance criteria

- [x] On `main` with this change (after `site/errors.sh`, `cargo xtask
      site-data` and the copy scripts), `llms-full.txt` is under its
      budget by more than `FULL_MARGIN_BYTES`, so the margin's warning
      is gone.
- [x] The guides' section in `llms-full.txt` lists each guide, its title
      linked to its twin; each guide's own twin is unchanged.
- [x] No guide's or chapter's text changes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally, and the PR's `site` job passes.

## Tests required

- Unit: the guides' `_index.md` that `site_pages` writes sets
  `extra.lookup = true`.

## Completion notes

Done on 2026-12-21.

- **Measured** at a5656b09a plus this branch, as CI's `site` job builds
  it (`site/errors.sh`, `cargo xtask site-data`, the three copy scripts,
  then `cargo xtask llms --full-only --commit HEAD`): `llms-full.txt`
  400 918 bytes before (CI: 400 954, its commit line longer),
  374 482 after, 25 518 under the budget, outside the 20 000
  margin.
- **The failure's claim**, `site-e2f693b95eab`, was taken by the session
  working ticket 2337 (#1095), which found it, for this branch; it is
  released with the merge's commit.
- **Deviation:** none from the steps.

Guard: none, three PRs that each fit their base passed the budget together (no merge queue, decision of 2026-11-28); 3989 makes the PR that grows llms-full.txt inside its margin fail
Book: none, no page's text changed; only what `llms-full.txt` copies of the guides changed, which `site/README.md` says.
Skills: none, no schema, template, format or problem code changed.
Follow-ups: none
Coordinated: local_af3b50b8-efb8-4981-8c6f-c60fe4ef6e35 (2337, #1095), local_3c8ce33b-3784-41ce-b943-2c6d477f13c6 (4062, #1096); neither PR touches these files
