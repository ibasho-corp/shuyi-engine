---
id: "4084"
title: "`shuyi changes` puts every break, behaviour change and migration first and whole, and a week's answer fits in an issue"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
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

**The breaks alone may not fit.** That week's 182 `Breaking:` and
`Behaviour:` lines leave 329 bytes each in 60,000 (60,000 / 182), before
any migration's code. Read whole, many lines of done tickets run to 200 to
500 characters, and each gains its PR's number and subject. The audit
estimates about 67 KB for such a week (182 lines of 370 bytes: from a
sample, not measured). A game several weeks behind has more. GitHub refuses
a body over 65,536 characters, so a cut that only drops API lines would
fail the run.

Amended 2026-12-22 (audit): the cut keeps whole lines in order of weight and always fits, even when the breaks alone pass the limit.

## Nick input

None.

## Scope

**In:**
- **Breaks first.** The text form lists every entry's `Breaking:` lines,
  then the migrations with a call site in this game, then the
  `Behaviour:` lines, then the migrations with none. Lines of one kind
  from one PR stand under one line with its number and subject. One
  heading, `## API`, starts everything after them.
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
- **The cut** moves from the workflow's shell into `changes`, which takes
  the most bytes its text may have (a flag, and a field of
  `ChangesInput`); the workflow passes its limit, less its own heading. The
  text keeps whole lines and whole migrations in the order above, stops at
  the limit, and ends by saying how many of each kind it left out and the
  command that prints them. So the body always fits, even when the breaks
  alone pass the limit.
- **Either order with 3911:** if 3911 is done, the longer read is written
  in its `section_lines` reader and `notes_lines` stays as thin as 3911
  left it; if not, it is written in `notes_lines`, and 3911 moves it.
- **Either order with 4571:** if 4571 is done, its listed lines and its
  counts go under `## API`, and this ticket's count of impls is one of
  them; if not, count the impls here, and 4571 builds on it.
- **Either order with 4572:** if 4572 is done, the cut is in `shuyi changes
  --issue`: change it there, and the guard test reads its constant; if not,
  change the workflow, and 4572 moves the cut.

**Out (do not do):**
- Call sites for API lines: 4571. The word-boundary fix: 3728.
- The upgrade skill, which reads this answer: 2523.
- Writing to a game's repository. A game that already copied the
  workflow takes the new one itself. The notes' `Behaviour:` line says so.

**Estimated size:** about 500 lines (code 250, tests 210, docs 40).

## Implementation steps

1. Write the tests below first and see them fail.
2. Read a marked line to its end, then look at each caller's own tests.
3. Reorder the text, count the quiet lines, and give a line its PR's
   subject (the feed's commits have it).
4. Add the limit to `changes` (its flag, input and usage, and
   `docs/contract.md`), and make the workflow pass it in place of
   `head -c`.
5. Rewrite the published entries, and update `docs/change-feed.md` if a
   field's meaning changed.

## Acceptance criteria

- [x] Over a feed as large as the week of 14 December's, every
      `Breaking:` line is in the first 60,000 bytes of the text.
- [x] 2429's `Behaviour:` line is read whole, to its full stop.
- [x] A marked line followed by a list item, a fence, a heading or
      another mark stops there.
- [x] `--json` has the same API lines as before.
- [x] A text with a limit is never over it and cuts no line or migration
      in half. It drops a line of one kind only when every kind after it
      is dropped, and says how many of each kind it left out.
- [x] A feed whose breaks alone pass the limit still gives a body GitHub
      takes, with a count of the breaks left out.
- [x] The live feed's older entries hold whole lines, or the notes name
      the step after the merge that writes them and who checked it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader over each thing that ends a line, and over 2429's
  notes as they are.
- Unit: the order of the text over two entries that each have a break,
  a migration, a behaviour line and API lines.
- The guard: two made feeds, each printed with the workflow's own limit
  read from its file, so the text and the cut can't drift apart. One has
  hundreds of API lines before the last break. The other has 60 breaks and
  400 behaviour lines of 400 characters each, which pass the limit before
  any API line.

## Completion notes

`shuyi changes` prints what a game must act on first, in whole lines, and
`--max-bytes N` keeps the text within a limit
([ADR-0338](../../docs/adr/0338-changes-says-breaks-first-in-a-limit.md)).

**Measured** on the live feed of 2027-01-02 (312 entries), mended by this
branch's `cargo xtask changes`, from `026b929a7` with this repository as the
game:

- The whole text is 743,558 bytes. Its `Breaking:` lines end at byte 17,435,
  and `## API` starts at 178,445, so all that is not API is under 179 KB.
- With `--max-bytes 60000` it is 59,507 bytes: every `Breaking:` line and 24
  of 26 migrations with call sites (the engine's own source holds many more
  than a game's), then the counts left out.
- 12,228 derived, automatic and repeated API lines are counts.
- 65 lines of 30 entries were cut in the feed and are whole; each starts
  with the words it had. A second run changes nothing.

**The live feed is not mended yet.** The first Pages build after the merge
writes it. I checked that step on a copy of the live feed, not on the site.

Decisions and deviations:

- **A missed default feature (3798) comes second**, right after `Breaking`:
  it has a site in this game and can turn a part of the engine off without a
  compile error, so it comes before the migrations.
- **The limit is a field of `ChangesInput` but not of its schema.** An MCP
  answer is JSON, which is never cut; the field there would do nothing.
  The least limit is 2,000 bytes, room for the counts.
- **Each build mends the feed**, not a script run once: a published line
  that is exactly the first physical line of a longer one in the done ticket
  becomes the whole line. Nothing else of an old entry changes.
- **An entry has `subjects`**, the commit's subject of each ticket it names.
  The text writes the pull request's number in backticks, so GitHub doesn't
  link the game's own issue of that number.
- **21 done tickets have a blank line more**, before the prose after a
  `Behaviour:` line that says how a game was searched, and 3049 names an app
  `<name>.app`: read whole, those words would have gone into the public feed
  and the changelog. No statement of theirs changed.
- "No break." also ends a marked line, as several notes put it right below
  one.
- 3911, 4571 and 4572 are open: the reader is in `notes_lines`, the impls
  are counted here, and the workflow passes the limit.

Behaviour: shuyi-cli: `changes`' text puts the breaking lines first, then default features the game misses, migrations with call sites, behaviour lines, the other migrations and, under `## API`, the API's lines, with derived impls and repeats as counts; a script that read the old order reads `--json`.

Behaviour: shuyi-cli: `changes --max-bytes N` keeps the text within N bytes, in whole lines, and says what it left out; a new game's `engine-changes.yml` uses it. A game that has the workflow already takes the new file itself, once its engine pin has this flag.

Guard: `a_games_issue_holds_every_break_or_says_how_many_it_leaves_out` (shuyi-cli) prints two made feeds with the limit read from the workflow's file; `a_done_tickets_wrapped_line_is_read_to_its_full_stop` (xtask) reads 2429's notes.

Book: `tools-for-agents.md` says the order and the limit.

Skills: `shuyi-new-game` says the order of the weekly issue.

Follow-ups: none.

Coordinated: no peers told (the conductor's instruction). Starts from 3798's branch (#1340), which starts from 3728's (#1334).
