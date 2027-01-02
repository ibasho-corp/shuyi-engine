---
id: "4926"
title: "`shuyi changes` finds a migration's find string that spans two lines"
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

# 4926 — `shuyi changes` finds a migration's find string that spans two lines

## Context

`walk::call_sites` (`crates/cli/src/contract/changes/walk.rs`) searches
each line on its own, so a `find` string holding a newline never matches.
The answer then says `Call sites: none in this game's code, data, scripts
and workflows.` although it couldn't have found one. Ticket 2262's
migration has such a string
(`"-> Option<&'static [u8]> {\n    install().bytes(path)"`). Found while
working 3728 (ADR-0334).

## Nick input

None.

## Scope

**In:**
- A `find` string with a newline is searched over the file's whole text,
  its line ends read as `\n`, at the same word boundaries; a site's
  `line`, `column` and `text` are those of its first line.
- A `Behaviour:` line in the completion notes (shuyi-cli).

**Out (do not do):**
- Matching by syntax, or ignoring differences of indentation.
- Rewriting done tickets' migration blocks.

## Implementation steps

1. `walk::call_sites`: search the file's text, not each line, and work
   out the line and column from the match's place.

## Acceptance criteria

- [ ] A two-line `find` string is found with its first line's number and
      column, in a file with `\n` and in one with `\r\n` line ends.
- [ ] A one-line `find` string answers as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases above, in `crates/cli/src/contract/changes/tests.rs`.
- Property: none.
- Snapshot / integration: none.

## Completion notes
