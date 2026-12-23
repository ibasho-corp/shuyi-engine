---
id: "4718"
title: "`check-platform-facts`, `check-links` and `check-bpy` read the tree once"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4718 — Three repository checks read the tree once

## Context

From the audit of 2026-12-22, found by two auditors. Three checks of
`crates/xtask` do the same reading many times over:

- **`check-platform-facts`** (`platform_facts.rs`) joins every `.rs` file
  under `crates/` into one string. For each `Test(…)` guard, `is_test`
  (`:172`) splits that whole string into a new list of trimmed lines.
  `tools/platform-facts.ron` has 34 such guards, so it is split up to 34
  times (only the guards of crates in `Cargo.lock` are looked up). It takes
  6 to 8 s in each of four CI runs, where most checks of the `tickets` job
  take about 1 s.
- **`check-links`** (`links.rs`) proves a link's letter case with
  `fs::read_dir` on every folder along its path (`link_exists`, `:360`), for
  every link, and keeps nothing. A grep found about 2,900 links in 829
  Markdown files, so several thousand listings of a few hundred folders (an
  estimate). `comment_errors` (`:225`) and `process_errors` (`:76`) also
  walk and read the crates' sources separately. It took 4.1 s cold on
  Windows on 2026-12-21, and about 1 s in CI. Which part of the 4.1 s the
  listings are isn't known.
- **`check-bpy`** (`no_bpy.rs:122`) reads every tracked and untracked file as
  text, on every push, though only a file that holds the letters `bpy` can
  fail.

The gain is seconds, not minutes. The `tickets` job is not on a run's
longest path. It counts because `check-bpy` runs before every push, and
`check-links` will.

## Nick input

None.

## Scope

**In:**
- **platform-facts:** one pass over the sources gives the set of the names
  of functions under `#[test]`, by `is_test`'s own rule (the run of `#[` lines
  above the `fn`). Guards are looked up in it.
- **links:** a `Folders` cache for the run lists a folder on first use and
  answers whether it has a name, exact case. `link_exists` asks it.
- **links:** each Rust file is walked and read once, and both scans run on
  the text. The errors keep today's order: all of the comments', sorted by
  path, then all of the rustdoc's.
- **bpy:** the files to read come from `git grep -l -z --untracked -F bpy`
  (it leaves out ignored files, as today; exit code 1 is no match). The line
  rule and `LEFT_OUT` don't change.
- Each part lands only if step 1's measurement says it pays.

**Out (do not do):**
- Putting `check-links` in `gates --fast`: 3594.
- Running the gates at the same time: 4209.
- What any check accepts or prints.
- The line numbers of `relative_links`, counted from the start of the page
  for each link: too small to matter.

**Estimated size:** about 250 lines (code 120, tests 130).

## Implementation steps

1. Time the three checks with the built program (`target/debug/xtask
   <check>`), five runs warm, and once after a restart or on a fresh clone
   for the cold time. Time the parts of `check-links` with `Instant` in a
   scratch edit: the Markdown reads, the listings, the Rust reads. Write the
   table in the notes. A part under 100 ms warm is left as it is, with its
   number.
2. `platform_facts.rs`: `fn tests_in(sources: &str) -> HashSet<&str>`.
   `is_test`'s test moves to it.
3. `links.rs`: `struct Folders` over a lister it is given, so a test can
   count the listings; then the one pass over the Rust files.
4. `no_bpy.rs`: the candidates.
5. Time again.

**Targets:** `check-platform-facts` under 1 s in CI's `tickets` job, from 6
to 8 s; `check-links` at half its warm time on Windows or better. A target
missed is written in the notes with what the time is.

## Acceptance criteria

- [ ] The three checks give the same output on this repository and on a
      scratch tree with a planted error of each kind (a link with a wrong
      letter case, a comment naming a missing `docs/` file, a rustdoc line
      naming a ticket, an import of the module in an untracked file, a guard
      naming a function that isn't a test).
- [ ] Two links into one folder list it once (a test that counts the
      lister's calls: what keeps the gain).
- [ ] An ignored file that imports the module passes, as today; an untracked
      one fails.
- [ ] The notes have the times before and after, and the `tickets` job's
      step on the PR.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `tests_in` on `is_test`'s cases; `Folders`' listings and its exact
  case; `check-bpy` over a scratch repository with an ignored, an untracked
  and a left-out file.
- The existing tests of the three modules pass unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
