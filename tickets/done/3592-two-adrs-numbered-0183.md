---
id: "3592"
title: "Two ADRs numbered 0183: the flow's ADR (2503) becomes ADR-0186, and the checks no longer read the bot's ADR table on a PR"
type: bug
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 3592 — Two ADRs numbered 0183: the flow's ADR (2503) becomes ADR-0186, and the checks no longer read the bot's ADR table on a PR

## Context

`main` holds two ADRs numbered 0183 since 2026-12-01:

- `docs/adr/0183-pilots-for-tick-games.md`, from 2164 (#759, merged
  06:47 UTC);
- `docs/adr/0183-several-stages-in-one-new-game-a-flow-that-holds-the-stage-moves-and-a-door.md`,
  from 2503 (#764, merged 19:40 UTC).

`cargo xtask check-docs` (its duplicate check, `ids::duplicate_adrs`,
2052) now fails on `main` and on every PR that merges it: "ADR-0183 is
taken by …, renumber the newer one". The newer one is 2503's.

**How both PRs took one number.** It happened twice over, each time in
the window `cargo xtask next-id adr` can't see:

1. Each session chose its ADR's number before the other's PR showed the
   file: #759 added `0182-pilots-…` at 04:09, #764 added
   `0182-several-stages-…` at 04:31 (its number chosen earlier).
2. `main` then took 0182 itself (3565's ADR). Both PRs merged `main` at
   05:31 and renumbered a minute apart (#759's ff4aed8b at 05:33, #764's
   2ccca30f at 05:34), as the `work-ticket` skill's §6 says. Each ran
   `next-id adr` while GitHub still showed the other's file as 0182, so
   both took 0183.
3. CI ran #764's checks last at 06:23, on a merge ref without #759's
   0183, and passed. #764 merged at 19:40 on those results. `main`'s
   ruleset requires no check and no up-to-date branch
   ([decision of 2026-11-28](../../docs/decisions.md#2026-11-28-no-up-to-date-branch-rule-for-main)),
   so nothing re-ran `check-docs` on the merge.

Before 3565 (ADR-0182), two PRs that each added an ADR both edited the
index's table in `docs/adr/README.md`, so the second conflicted, merged
`main` again, and its CI then ran the duplicate check on the real
result. 3565 moved the table to a bot on `main` and took that conflict
away, and with it the accidental re-run.

**Earlier fixes of the class.** 2052 counted the ADR renumbers of
2026-10-22 to 2026-11-08 (0083 claimed by three PRs at once) and added
`next-id` and the duplicate check. The check holds only on the merge
ref of each PR's last push, and `next-id` reads only what is pushed, so
neither can see a number another session took a minute ago. 3564
(`next-id --reserve`, a git ref per number, open) closes that window at
the source: a reserved number is taken atomically, so two renumbers can
never pick the same one. 3580 (open) makes a red `main` open an issue,
which reports what still gets through.

**The fix can't pass either, as things stand.** On a PR the index's
table is held to the base's (`adr_index::guard`, 3565), and the bot
rewrites it only after the merge. Two checks read that frozen table:
`ids::duplicate_adrs` fails its two 0183 rows ("ADR-0183 has 2 rows;
keep one"), and `cargo xtask check-links` fails its row linking the
renamed file. So the PR that renumbers an ADR fails both, whatever it
does: editing the table fails the guard. That holds for every rename of
an ADR file, not only this one, so the fix covers both readers.

## Nick input

None.

## Scope

**In:**
- Renumber 2503's ADR to the number `cargo xtask next-id adr` gives
  (0186), with `git mv`, and its own heading.
- Every link and mention of it: the status lines of ADR-0013 and
  ADR-0042, `docs/templates.md`, the doc comment of
  `crates/cli/src/template/stages.rs`, and 2503's done ticket.
- `ids::duplicate_adrs` reads the ADR files only, not the index's rows:
  the bot makes one row a file, so two rows of one number on `main` are
  two files of it, which the file check already fails.
- `check-links` skips the links between the adr-index markers of
  `docs/adr/README.md` (a new `adr_index::block_lines`): they are the
  files' names, written by the bot, whose run's `--check` holds them on
  `main`. The text around the table is checked as before.
- The `xtask` usage text and the `run-gates` skill say so.
- 3564's Context names this case, so the reservation it builds is the
  guard this ticket leaves for ADR numbers.

**Out (do not do):**
- 2164's ADR-0183 and its mentions (ADR-0027, ADR-0148,
  `crates/core/src/bots/tick.rs`, the `shuyi-balance-bots` skill, 2164's
  ticket): it merged first and keeps the number.
- The table of `docs/adr/README.md`: the adr-index bot writes it on
  `main` after the merge (3565), and `check-docs` fails a PR that edits
  it.
- An up-to-date rule or a merge queue for `main`: Nick declined both
  (decision of 2026-11-28).
- Reserving numbers: 3564.

## Implementation steps

1. `git fetch origin`; `cargo xtask next-id adr` (0186 on 2026-12-01).
2. `git mv` the flow's ADR to `0186-…`; its heading reads `# ADR-0186:`.
3. Replace the flow ADR's `ADR-0183` with `ADR-0186` in the files the
   Scope lists, leaving every mention of the pilots' ADR alone.
4. `crates/xtask/src/ids.rs`: drop the row count from
   `check_adr_numbers` and `index_row`.
5. `crates/xtask/src/adr_index.rs`: `block_lines(index)`, the lines from
   the start marker to the end marker. `crates/xtask/src/links.rs`:
   `run` skips a link of `docs/adr/README.md` on those lines.
6. The usage text of `check-links` and `check-docs` in
   `crates/xtask/src/main.rs`; the `run-gates` skill's `check-links`
   line.
7. Add a paragraph to 3564's Context naming this case.
8. `cargo xtask check-docs`, `cargo xtask check-links`,
   `cargo xtask gates --fast`, clippy and the tests of `xtask`.

## Acceptance criteria

- [x] `docs/adr/` holds one file numbered 0183 (the pilots') and the
      flow's ADR as `0186-…`, headed `# ADR-0186:`.
- [x] No file outside `docs/adr/README.md`'s table names the flow's ADR
      as ADR-0183 or links `adr/0183-several-stages-…`.
- [x] `cargo xtask check-docs` and `cargo xtask check-links` pass on this
      branch while the table still has `main`'s two 0183 rows.
- [x] Two ADR files of one number still fail `check-docs`, naming both.
- [x] A broken link outside the index's table, in `docs/adr/README.md`,
      still fails `check-links`.
- [x] 3564's Context names this case.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ids.rs`): an ADR folder with one file a number and an index
  listing a number twice passes; two files of one number still fail.
- Unit (`links.rs`): a broken link inside the markers is skipped, and
  one above them in the same file is reported.

## Completion notes

- The flow's ADR (2503) is now
  `docs/adr/0186-several-stages-in-one-new-game-a-flow-that-holds-the-stage-moves-and-a-door.md`,
  and its mentions follow: ADR-0013's and ADR-0042's status lines,
  `docs/templates.md`, `crates/cli/src/template/stages.rs`'s doc
  comment, and 2503's ticket. 2164's ADR-0183 is untouched.
- `ids::duplicate_adrs` reads the files only; `check-links` leaves the
  table between the adr-index markers to the bot
  (`adr_index::block_lines`). Both were found while working this:
  `check-docs` and `check-links` failed on this branch on the table no PR
  may edit, so no PR that renames an ADR could pass. On `main`, the bot's
  run (`adr-index --check`) still fails a table that isn't the files'.
- The table of `docs/adr/README.md` still has two 0183 rows on this
  branch; the bot rewrites it after the merge (this PR changes
  `docs/adr/*.md` and `ids.rs`, both in its paths).
- 3564's Context now names this case.
- Guides: none, no direction, module or move changed.

Follow-ups: none

Guard: `ids::tests::the_renumbering_pr_passes_under_the_bots_stale_table` and `links::tests::run_leaves_the_adr_index_table_to_the_bot` fail if a check reads the bot's table on a PR again, so the PR that renumbers an ADR can pass; `ids::tests::two_adrs_with_one_number_are_named` and `real_repo_has_no_duplicate_adr` still fail two ADR files of one number. The race itself has no guard before the merge: `main` requires no check or up-to-date branch (decision of 2026-11-28). 3564's reservation removes the `next-id` window that let both PRs take 0183, and 3580 reports a red `main`.

No break: only `xtask`, which is not in the API catalog.

Book: none, no public item of an engine crate changed; the change is repository tooling and an ADR's number.

Skills: none, no schema, template, format or problem code changed; the `run-gates` skill's `check-links` line says what it skips.
