---
id: "4297"
title: "The changelog lists no `Breaking: none` as a break, groups tickets by today's number blocks, and counts only pull requests as pull requests"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4297 — The changelog counts breaks, areas and pull requests right

## Context

From the audit of 2026-12-22; two auditors found the first part apart. Read
in the code, not run.

`cargo xtask changelog` (2804) writes the site's Changelog page and its
monthly posts on every Pages build (`pages.yml:61`), and a release's
`CHANGELOG.md` and notes (`release.yml:223-224`). So these three mistakes
are on the live site now:

1. **"None" is listed as a break.** Workers write `Breaking: none. The PR
   adds …` in the notes. `read_entry`
   (`crates/xtask/src/changelog.rs:250-257`) takes every such line, both
   formats print it under *Breaking changes*, and `breaking_count` (`:351`)
   puts it in the post's "N breaking changes". `tickets/done` holds 29
   `Breaking: none` and 15 `Behaviour: none` lines in 41 files (grep,
   2026-12-22).

   Two other readers drop them, each by its own rule. `changes::read_line`
   (`changes.rs:337-342`) splits the first word at a space, `,`, `.` or `:`
   alone, so 3803's `Behaviour: none; two new …` still gets into the change
   feed. `pr_body::says_none` (`pr_body.rs:658-663`) splits at anything that
   isn't a letter or a digit.
2. **Two in five tickets have no area.** `area()` (`:562-581`) knows blocks
   11 and 20 to 31. `tickets/README.md`'s *Numbering* table has continued
   the full blocks in 32 to 43 since 2026-11-03, and those get "Other
   tickets". `markdown_notes` (`:695-706`) starts a heading when the block's
   number changes, not its name. So one release gets the same heading up to
   11 times. 354 of the 839 done tickets are in those blocks (42 %).
3. **A bot's push is a pull request.** The last `else` of `build`
   (`:514-516`) counts any other commit as an "other pull request". The
   indexes bot pushes `Indexes: refresh after <sha>` straight to `main`
   after most merges.

The test `every_block_has_its_area` (`:1709`) lists the blocks by hand, so
the table moved on without it.

## Nick input

None.

## Scope

**In:**
- **One rule for "none", in `crates/xtask/src/tickets.rs`:** a pure
  `says_none(line, mark)`, `pr_body`'s rule made general. `breaking_lines`
  and `behaviour_lines` leave such a line out. `read_line`'s own check goes,
  and `pr_body` calls the shared function for the PR body's own lines.
- **`area()` follows the table.** Each continued block maps to its first
  one, for the order as well as the name: 32 and 41 to 23; 33 to 30; 34, 37
  and 40 to 25; 35, 39 and 42 to 20; 36 to 27; 38 to 22; 43 to 21. The rest
  stay as they are.
- **`other` counts a commit only when `subject_pr` finds its `(#N)`.**

**Out (do not do):**
- Filtering in `notes_lines`: other marks read through it (`docs_rules.rs`,
  `guard.rs`, `size.rs`).
- How far a marked line is read (4084 does it), and the merge of the section
  readers and of `subject_ticket` (3911 does it). Both keep the names used
  here.
- The words after a "none". A few lines go on ("none in the engine's crates.
  A game made from now on …", 2112). The change feed drops them already. If
  one says something a game needs, reword that line in its done ticket.
- `Security:` lines: none says "none".

## Implementation steps

1. Add the failing cases to the changelog's fixtures: a ticket whose only
   line says none, two tickets of blocks 20 and 35, and a bot's commit.
2. `says_none` and its callers. `api.rs` reads crate names from
   `breaking_lines` (`:1270`): check that a "none" line named no crate there.
3. `area()`, then the guard below in place of `every_block_has_its_area`.
4. `other`. Then run `cargo xtask changelog --site <a scratch folder>` on
   `main`'s checkout and on the branch, and put the count of *Breaking
   changes* lines and of headings, before and after, in the notes.

## Acceptance criteria

- [ ] A ticket whose notes say `Breaking: none.` gives no *Breaking changes*
      section, no `**Breaking:**` bullet in the Keep a Changelog form, and no
      number in the post's description.
- [ ] `Breaking: none`, `none.`, `None (why)`, `- Breaking: none: why` and
      `Behaviour: none; …` are left out. `Breaking: shuyi-ui: none_of: …` and
      `Breaking: nonexistent: …` stay.
- [ ] A release's notes have one heading for each area.
- [ ] **Guard:** a test reads the *Numbering* table of `tickets/README.md`.
      It fails on a `NNxx` row `area()` doesn't know, or names otherwise than
      the row's text up to ", continued". It passes over the `1119`–`1150`
      row and the `tools/moved-tickets.ron` row.
- [ ] `Indexes: refresh after 1234567` adds to no count, and a subject that
      ends in `(#12)` does.
- [ ] The notes give step 4's numbers, and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally, with and
      without `--no-default-features`.

## Tests required

- Unit: a table over `says_none`; the changelog's snapshots with the new
  fixtures, in both formats; `changes::read_line` on 3803's line.
- The guard over the real `tickets/README.md`, and one over a made table
  with an unknown `44xx` row, which fails.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
