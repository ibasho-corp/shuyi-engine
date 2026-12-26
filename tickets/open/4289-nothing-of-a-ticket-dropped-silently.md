---
id: "4289"
title: "Nothing of a ticket is dropped without a word: nested acceptance cases reach the worker, and the ticket lint fails a blank field, an unknown field and a `completed:` that is no date"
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

# 4289 — Nothing of a ticket is dropped without a word

## Context

The audit of 2026-12-22 found two readers in `crates/xtask/src/tickets*`
that skip part of a ticket and say nothing.

**Nested acceptance cases are lost.** `criteria()`
(`crates/xtask/src/tickets/criteria.rs:42`) joins the more indented lines
after a box to its criterion, but a line starting `- ` closes the
criterion (`:78`, then `open = None`), and so does a blank line. That
line and all that follow it are dropped. `tickets show --json` leaves
`## Acceptance criteria` out of `text` on purpose, because `acceptance`
carries it (`show.rs:21-31`, `:102`), so the lost lines are nowhere in the
answer. Shuyi Crew hands that answer to a worker (`shuyi-crew.ron:24`,
`context.item`). A worker can still open the file, but nothing tells it to.

A search of `tickets/open` found:

- 3204: "Tests cover:", then four cases, all lost;
- 3341: the expected quads, draw calls and uploads of the stress example;
- 3970: the embedded files `check-siblings` must fail;
- 2376: a blank line, then a table of sizes and a sentence.

A nested `* ` or `1. ` line is kept today: only `- ` and the blank line
drop text. The done-ticket lint reads the same function, so a
`(not done: …)` in a nested bullet isn't seen either.

**A broken field passes the lint.** In `parse_ticket`
(`crates/xtask/src/tickets.rs:548`):

- the required keys are only looked up with `contains_key` (`:574`), and
  `check_enum` (`:1084`) returns without an error when the value isn't a
  plain one. So `status:` with nothing after it passes, and the ticket is
  never ready, since `ready.rs:68` wants `todo`. The same goes for a blank
  `title`, `type`, `milestone`, `model`, `effort` or `nick_input`, and for
  `model: [x]`;
- no check looks for a key it doesn't know, so a misspelt `touches:` or `rnk:` loses
  the ticket's footprint or rank;
- in `done/`, `completed:` takes any text (`:620`), and the changelog
  sorts and dates its entries by it (`changelog.rs:240`, `:521`).

No ticket has one of these three faults today (searched on 2026-12-22), so
this half is a missing guard. Many agents write tickets, and the fault
shows only as a ticket nobody picks.

No done ticket fixed either problem before (`tickets/done` searched for
criteria and front matter): 4046 wrote `tickets show` on the reader 3554
wrote for the lint.

## Nick input

None.

## Scope

**In:**
- **`criteria()`** keeps every line indented deeper than the open box,
  whatever it starts with, with its marker, joined by one space as today.
  A blank line doesn't close a criterion; the next line at the box's
  indentation or less does. A nested `- [ ]` stays a criterion of its own.
- **A blank or list value** in a required key is an error: "`status` is
  blank or not a plain value". `blocked_by` keeps its own check, and
  `id`'s message stays.
- **An unknown key** is an error naming the known ones. The list is
  `REQUIRED_KEYS` and a new `OPTIONAL_KEYS`: `completed`, `touches`,
  `rank`, `tier`, and any key `TicketFields` reads by the time this lands.
  The error for an unknown key says to add a new field there.
- **`completed:`** in `done/` is `YYYY-MM-DD` with a real month and day.
  Blank stays right in `open/`: the template writes it so.
- `read_blocked_by`'s test for an empty list goes: `string_list` already
  gives `Some` for `[]`, so it never decides anything.

**Out (do not do):**
- Reading fences and `## ` sections one way in `criteria()` (4032 and 3911
  do it).
- Requiring `tier` (3563 does it), or adding the fields other tickets plan
  (`fixes`, 3912; `release`, 3913; `agents`, 3733; `verified_against`,
  3515): each adds its own key to the list.
- Rewriting the four tickets: the reader is wrong, not they.
- The `show.v1` schema: `acceptance` stays a list of strings.

**Estimated size:** about 230 lines (code 80, tests 130, docs 20).

## Implementation steps

1. Write the tests of *Tests required* first and watch them fail.
2. `criteria()`: drop the `!text.starts_with("- ")` condition, and skip a
   blank line without closing. A blank line adds nothing to the text.
3. Run `cargo xtask ticket-lint` over the whole of `tickets/`. The done
   tickets 2519, 3364 and 3735 have nested bullets in their criteria and
   2333 and 3364 a blank line in one, so their texts grow. Fix what newly
   fails in the ticket, not in the reader.
4. The three field checks in `parse_ticket`. Run the lint again: a key
   found in a done ticket that is right there joins the list with a
   comment.
5. `docs/ticket-commands.md`'s `show` bullet, the doc of
   `Item::acceptance`, and `cargo xtask ticket-commands --write` (a
   changed description breaks nothing). `tickets/README.md`,
   *Frontmatter*: an unknown key fails.

## Acceptance criteria

- [ ] `cargo xtask tickets show 3204 --json` has the four cases in the
      fifth criterion, and 2376's table criterion has its rows and the
      sentence after them (if either ticket is done by then, the unit
      test's copy of its shape is enough).
- [ ] **Guard:** a test reads every ticket in `tickets/open/` and fails
      when a line indented deeper than the last box above it, outside a
      fence and under `## Acceptance criteria`, is in no criterion's
      text. Prose at the margin (2357's "Part 1:") is not such a line.
- [ ] **Guard:** a table test of a field and a bad value, one row each:
      every required key blank, `model: [x]`, a misspelt `touches`, and in
      `done/` `completed: yes`, `2026-13-01` and `2026-02-30`. Each fails
      with an error that names the field.
- [ ] `completed:` left blank passes in `open/`.
- [ ] `cargo xtask ticket-lint` passes on the repository, and
      `cargo xtask ticket-commands --check` with `show` at v1.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`criteria.rs`): nested `- `, `* ` and `1. ` lines; a wrapped
  nested line; a nested `- [ ]`; a blank line then deeper text; a blank
  line then the next box; prose at the margin; `(not done: dropped, x)` in
  a nested bullet.
- Unit (`tickets.rs`): the table above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
