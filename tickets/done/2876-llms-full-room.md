---
id: "2876"
title: llms-full.txt lists the problem codes instead of holding each page, and warns when it nears its budget
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 2876 — llms-full.txt lists the problem codes instead of holding each page, and warns when it nears its budget

## Context

`cargo xtask llms` (ticket 2808, `crates/xtask/src/llms.rs`) fails CI's
`site` job when `llms-full.txt` passes `FULL_BUDGET_BYTES`, 400 000
bytes, "about 100 000 tokens at four bytes each" (2808's scope; ADR-0090
§5 counted against it). The budget keeps the one file an agent reads
first small enough to read whole and still have room to work.

Three book PRs merged close together on 2026-12-04: #822 (ticket 3282)
trimmed its own section to fit, then #823 (2170) and #821 (3288) merged
beside it. Each passed on its own base; together they left `main` at
401 167 bytes (measured at 0839c3e5 with `site/errors.sh` and
`cargo xtask site-data` run first, as the `site` job does), and every
open PR's `site` job failed with `llms-full.txt is 401098 bytes, over
its budget of 400000` (#831, ticket 3287, at 7ba88536). `main`'s own runs
were cancelled by newer pushes, so `main` never showed it.

This is the class of two PRs, each green on its own base, that break
`main` once merged together (2026, 2072, 2276, 3550). Nick declined a
merge queue or an up-to-date branch rule (decision of 2026-11-28); 3580
reports a red `main` after the merge. What this ticket can guard is the
budget itself: a file that sits a few hundred bytes under it is one
merge away from red, and nothing said so before it went over.

What fills the file today (89 pages): the chapters, about 300 000 bytes;
the glossary, 31 000; the guides, 30 000; and the 54 problem codes'
pages, 46 469 bytes. Each code's page is the text `cargo shuyi explain
<code>` prints (`site/errors.sh` writes it from
`crates/cli/errors/SHnnnn.md`, and the section's own page says so), and
an agent gets it the same way through the MCP server's `explain` tool,
whose instructions tell it to branch on the code. So `llms-full.txt`
holds, for each code, text the agent's own tools already give it by
name. The codes grow with the contract (31 at 2808, 54 now).

Raising the budget instead was weighed: the file grew from 104 400
bytes (2808, 2026-10-28) to 401 167 in five weeks, so a raise buys weeks
and gives up the 100 000-token promise for good. Trimming the chapters'
prose by 20 000 bytes or more would cut text no other place holds.

## Nick input

None.

## Scope

**In:**
- A section whose `_index.md` sets `extra.lookup = true` keeps its own
  page in `llms-full.txt`, followed by a list of its pages, each its
  title linked to its twin, instead of each page whole. Its pages keep
  their twins and their `llms.txt` lines.
- `site/errors.sh` sets it on the problem codes' section.
- `llms-full.txt`'s first lines, and `llms.txt`'s sentence about it,
  say that the problem codes are listed, each read by name.
- A warning, not an error, when `llms-full.txt` is under its budget by
  less than `FULL_MARGIN_BYTES` (20 000 bytes, about one chapter), on
  GitHub Actions as a `::warning::` annotation on the PR, naming the
  size, the budget and what to do.
- ADR-0197, amending ADR-0090 §5's list of what `llms-full.txt` leaves
  out; ADR-0090's `Status:` line names it.
- `site/README.md`'s paragraph on `llms-full.txt`.

**Out (do not do):**
- Raising `FULL_BUDGET_BYTES`.
- Editing the chapters' text, the glossary or the guides.
- Stopping the merge race itself: a merge queue and an up-to-date
  branch rule were declined (decision of 2026-11-28), and a red `main`
  is 3580's.
- The book's project and the newcomer passages, left out as before
  (ADR-0090 §5, Nick's rule of 2026-11-01).

## Implementation steps

1. `crates/xtask/src/llms.rs`: read `extra.lookup` into `Front` and
   `Page`, like `extra.project`. In `run`, collect the lookup sections'
   folders; `for_agents` leaves out a page (not a section) listed in one;
   the lookup section's text in the full file is its twin followed by a
   list, `- [<title>](<base><url>index.md)`, of its pages in `llms.txt`'s
   order.
2. `pub const FULL_MARGIN_BYTES: usize = 20_000;` beside the budget, a
   `margin` in `Env`, and `warnings: Vec<String>` in `Outcome`; a size
   over `budget - margin` and within the budget pushes one warning.
   `main.rs`'s `llms` passes the warnings to `report`, which annotates
   them on GitHub Actions.
3. `full_text`'s first lines and `llms_txt`'s sentence name the lookup
   sections' treatment.
4. `site/errors.sh`: `[extra] lookup = true` in the section's front
   matter.
5. Tests in `crates/xtask/src/llms/tests.rs` over the fixture site: a
   lookup section in the fixture (`crates/xtask/tests/fixtures/llms/`),
   its pages out of the full file and listed by link, their twins and
   `llms.txt` lines kept; the margin's warning at the edge (budget minus
   margin, minus one, and the budget itself), and no warning far under.
   The snapshots move with it.
6. ADR-0197, ADR-0090's `Status:` line, `site/README.md`.

## Acceptance criteria

- [x] On `main` with this change (errors.sh and site-data run first),
      `llms-full.txt` is at least 35 000 bytes under its budget, more
      than the margin (room for a chapter and the small additions
      beside it).
- [x] Each problem code's title appears in `llms-full.txt`, linked to
      its twin; no code's page body does.
- [x] Each problem code still has its twin and its `llms.txt` line.
- [x] `cargo xtask llms` warns, and passes, at `budget - margin + 1`
      bytes and at exactly the budget; it says nothing at
      `budget - margin`; it fails at `budget + 1`.
- [x] The warning is a `::warning::` annotation on GitHub Actions.
- [x] ADR-0197 written; ADR-0090's status names it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass, and the PR's `site` job passes on top of `main`.

## Tests required

- Unit: the lookup section in the full file (its pages listed, not
  whole), the twins and `llms.txt` unchanged for it; the margin's
  warning at each edge.
- Snapshot: the fixture's `llms-full.txt` and `llms.txt` snapshots.

## Completion notes

Done on 2026-12-04.

- **`crates/xtask/src/llms.rs`:** a section's `extra` now gives a
  `Kind` (`Plain`, `Project`, `Lookup`) in place of the `project` bool,
  as a fourth bool on `Page` and `Front` failed clippy's
  `struct_excessive_bools`. `full_twins` builds the full file's twins
  (moved out of `run`, which passed clippy's 100 lines), leaving out a
  lookup section's pages and putting `lookup_list`'s list under its own
  page. `FULL_MARGIN_BYTES` (20 000) beside the budget; `Env.margin`
  and `Outcome.warnings`; `main.rs` hands the warnings to `report`,
  which annotates them on GitHub Actions.
- **`site/errors.sh`** sets `lookup = true` on the problem codes'
  section, and `the_problem_codes_section_is_a_lookup` reads the script
  for it.
- **Measured** at 0839c3e5 plus this branch, after `site/errors.sh`,
  `cargo xtask site-data` and `site/copy-shots.sh`, as the `site` job
  runs them: 401 167 bytes before, 361 019 after, 38 981 under the
  budget (#831's 144 bytes still fit). The 54 codes are 54 lines of the
  list, about 5 400 bytes, in place of 46 469.
- **Deviation:** none from the steps; the tests use a `with_lookup`
  helper beside `with_project` rather than a new section in the shared
  fixture, so the other tests' snapshots stay as they were.
- **`docs/ROADMAP.md`:** `cargo xtask roadmap` also wrote the marks of
  3282 and 1142 and the list *Left before the release*, stale on `main`
  since their PRs merged, which the ticket lint fails every PR on.

Guard: `the_full_file_near_its_budget_warns` (the margin's warning at each edge) and the `::warning::` annotation on the PR when `llms-full.txt` comes within `FULL_MARGIN_BYTES` of its budget; two PRs merged beside each other can still pass it together, which no check before the merge stops (decision of 2026-11-28), and 3580 reports a red `main`.
Book: none, the book names `llms-full.txt` only as a file a game's agent reads (`tools-for-agents.md`), not what it holds; `site/README.md` and ADR-0197 say what changed.
Skills: none, no schema, template, format or problem code changed; the codes' pages are the same, only their place in `llms-full.txt` moved.
Follow-ups: none
