---
id: "4084"
title: "`shuyi changes` puts every break, behaviour change and migration first and whole, and a week's answer fits in an issue"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/changes.rs", "crates/xtask/src/changes.rs", "crates/xtask/src/tickets.rs", "templates/shuyi-default/base/.github/workflows/engine-changes.yml"]
---

# 4084 — `shuyi changes` puts every break first and whole

## Context

Found by the system audit of 2026-12-21.

A new game's weekly workflow, `engine-changes.yml`, runs
`cargo shuyi changes` and keeps the answer in one GitHub issue. The
issue is how a game's author learns that an engine update breaks them.
Two things hide the breaks.

- **The cut.** `entry_text` (`crates/cli/src/contract/changes.rs:1137`)
  prints an entry's public API lines before its `Breaking:` and
  `Behaviour:` lines. The template's workflow
  (`templates/shuyi-default/base/.github/workflows/engine-changes.yml:109`)
  keeps the first 60,000 bytes. The audit ran it on the live feed from
  `026b929a7` (14 December). The answer was 736,050 bytes. Its first
  60,000 held 0 of 34 `Breaking:` lines and 0 of 148 `Behaviour:` lines.
- **Half a sentence.** `notes_lines` (`crates/xtask/src/tickets.rs:1851`)
  keeps only the physical line that starts with the mark. A ticket's
  notes wrap at about 70 characters, so the rest is lost. 2429's done
  notes have such a `Behaviour:` line: the feed holds its first line and
  drops the next two. About one feed line in five stops mid-sentence.

Of that answer's lines, 2,625 are derived or automatic impls (`Clone`,
`Debug`, `Send` and the like), which no game has to act on.

`breaking_lines`, `behaviour_lines`, the `Security:` reader,
`docs_rules.rs`, `guard.rs` and `size.rs` all read notes through
`notes_lines`. `crates/xtask/src/changes.rs` and `changelog.rs` use the
first two, so the changelog has the same half sentences.

## Nick input

None.

## Scope

**In:**
- **Breaks first.** The text form lists every entry's `Breaking:` lines,
  then the migrations with their call sites, then the `Behaviour:`
  lines, each with its PR's number and subject. One heading, `## API`,
  starts everything after them.
- **Whole lines.** A marked line in the notes is read to its end. It
  ends at a blank line, a list marker, a fence, a heading or the next
  mark. Every reader of `notes_lines` gets this, or the notes say why
  one doesn't.
- **The published feed.** The feed's old entries are kept as they were
  written (`crates/xtask/src/changes.rs`, its module doc), so the fix
  alone mends only new ones. Rewrite the marked lines of the published
  entries once, from the done tickets.
- **Quiet API lines.** In the text, derived and automatic impls and
  exact repeats become one count per crate. `--json` still has them all.
- **The workflow** cuts only below `## API`, and says how many lines it
  dropped and how to see them.
- **Either order with 3911:** if 3911 is done, the longer read is written
  in its `section_lines` reader and `notes_lines` stays as thin as 3911
  left it; if not, it is written in `notes_lines`, and 3911 moves it.

**Out (do not do):**
- Call sites for API lines, and the word-boundary fix: 3728.
- The upgrade skill, which reads this answer: 2523.
- Writing to a game's repository. A game that already copied the
  workflow takes the new one itself. The notes' `Behaviour:` line says so.

**Estimated size:** about 400 lines (code 200, tests 170, docs 30).

## Implementation steps

1. Write the tests below first and see them fail.
2. Read a marked line to its end, then look at each caller's own tests.
3. Reorder the text, count the quiet lines, and give a line its PR's
   subject (the feed's commits have it).
4. Change the workflow's cut, rewrite the published entries, and update
   `docs/change-feed.md` if a field's meaning changed.

## Acceptance criteria

- [ ] Over a feed as large as the week of 14 December's, every
      `Breaking:` line is in the first 60,000 bytes of the text.
- [ ] 2429's `Behaviour:` line is read whole, to its full stop.
- [ ] A marked line followed by a list item, a fence, a heading or
      another mark stops there.
- [ ] `--json` has the same API lines as before.
- [ ] A cut issue holds every break, migration and behaviour line, and
      says how many API lines it left out.
- [ ] The live feed's older entries hold whole lines, or the notes name
      the step after the merge that writes them and who checked it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader over each thing that ends a line, and over 2429's
  notes as they are.
- Unit: the order of the text over two entries that each have a break,
  a migration, a behaviour line and API lines.
- The guard: a made feed with hundreds of API lines before the last
  break, checked against the workflow's own limit read from its file, so
  the text and the cut can't drift apart.

## Completion notes

*(Filled in by the session that completes the ticket.)*
