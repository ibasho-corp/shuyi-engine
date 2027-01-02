---
id: "4571"
title: "`shuyi changes` lists the API lines the game's code names, with where, and counts the rest"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/changes.rs", "crates/cli/src/contract/changes/walk.rs", "docs/contract.md"]
---

# 4571 — `shuyi changes` lists the API lines the game's code names

## Context

From the audit of 2026-12-22.

`shuyi changes` is an agent's plan for moving a game to a newer engine, as
a command and as an MCP tool
([ADR-0171](../../docs/adr/0171-a-game-reads-the-change-feed-with-curl-from-its-pin.md)).
The plan is too big to read. 4084 measured the text for a pin about one
week old: 736,050 bytes, about 184,000 tokens at 4 bytes a token. `range`
(`crates/cli/src/contract/changes.rs:1039`) copies each entry's whole API
listing into the answer, and most of those lines are about items the game
never names. 2,625 of them are derived or automatic impls (4084's count).

4084 puts the breaks first in the text, and counts the quiet impls there.
It keeps `--json` whole, so the MCP answer stays as large. 4084 sends "call
sites for API lines" to 3728, whose scope doesn't have them. So no ticket
does this.

The op has what it needs: `walk::sources` already reads the game's code,
data, scripts and workflows (ADR-0334), and uses them only for the
migrations' `find` strings.

**This changes a decision.** ADR-0171 §5 says API lines carry no call
sites, since a search for a removed item's name "would guess", and leaves
the idea "until real entries show which searches are worth it". The 736 KB
is that entry. The answer to the objection is to say what was guessed: each
line says how strong its match is, and what is left out is always counted.

## Nick input

None.

## Scope

**In:**
- **An index of the game's names**, built once per call in `walk.rs`: each
  identifier of the `*.rs` files, with its places. Comments and strings are
  skipped where that is cheap (`rust_lines` splits them).
- **Which lines are listed.** An API line's item has a name, its path's last
  segment, and for a method, a field or a variant also a parent type.
  - A `removed` or `changed` line is listed when its name occurs in the
    game. It carries up to 3 places, and `named: true` when the parent
    occurs in the same package, else `false`: a method called on an inferred
    value never names its type, so that match is weaker but not dropped.
  - A name that nearly every file holds (`new`, `default`, `from`) is listed
    only when its parent occurs in the package.
  - An `impl` line is listed when its type and its trait both occur.
  - `added` lines break nothing: counted, not listed.
- **What is left out is counted**, per crate: removed, changed and added.
- **`all: true` (`--all`)** gives every line, as today.
- `Breaking:` and `Behaviour:` lines and migrations stay whole.
- **`ok` doesn't change.** It is worked out from the whole entries, so a
  game with an unlisted API change is still not current, and the weekly
  workflow keeps its issue.
- One limit says that the match is by name: a glob import or a macro can
  hide a use, and the compiler has the last word.
- The new fields are additive, so `contract::VERSION` stays (ADR-0150). What
  `removed` and `changed` hold by default changes: a `Behaviour:` line.
- An ADR that amends ADR-0171 §5 and its rejected alternative, with the
  numbers of step 1.
- **Either order with 4574** (tags that say which lines can reach a game):
  if 4574 is done, its `[find …]` reads this index for the `*.rs` files
  alone (3728's walk still searches the others), and both amend one
  paragraph of ADR-0171 §5; if not, nothing to do (4574 reads it).
- **Either order with 4084:** if 4084 is done, the listed lines and the
  counts go under its `## API` heading, and its count of impls becomes part
  of these; if not, this ticket prints them where API lines are printed
  today, and 4084 moves them.

**Out (do not do):**
- Which `Breaking:` and `Behaviour:` lines can reach the game (4574 does
  it).
- How a migration's `find` strings are matched (3728 does it).
- The upgrade skill (2523 does it), which reads this answer.
- A budget and a ref for large answers (3707 does it).
- A Rust parser, or asking the compiler.

**Estimated size:** about 750 lines (code 330, tests 320, docs 100).

## Implementation steps

1. **Measure first.** Run `shuyi changes --json --from 026b929a7` on the
   live feed in Hello, Grid and in Snake, and note the bytes of each part:
   API lines, breaks, behaviour lines, migrations. If the API lines are
   under half of the answer, stop, write the numbers down and close the
   ticket.
2. Read an item's name and parent from a listing line. `Changed` has its
   `path`. For a removed line, write a small reader beside `walk.rs`, and
   hold it to the cases `xtask`'s `api_text::listed_path` is tested on
   (`crates/xtask/src/api_text/tests.rs`), since `shuyi-cli` can't call
   `xtask`.
3. The index and the match, as pure functions over `&[walk::Source]`.
4. `CrateApi` gains `left_out` (three counts) and `used` (path, `removed` or
   `changed`, `named`, places); `ChangesInput` gains `all`. Then the flag,
   the usage, the text and the schemas.
5. Measure again, and prove nothing is lost: take a range that breaks an
   example, move the example over it, and check that each item the compiler
   names was listed.
6. The ADR, `docs/contract.md`, `docs/change-feed.md`.

## Acceptance criteria

- [ ] The notes give the answer's bytes before and after, for step 1's
      range and both games. The target is a quarter of the size or less. If
      it is missed, the notes say which part holds the rest.
- [ ] Every item whose removal or change broke the example of step 5 is in
      the default answer.
- [ ] A method called on an inferred value (`list.iter().count_all()`, its
      type never named) is listed with `named: false`.
- [ ] Listed and left-out lines add up to the feed's, for each crate (a
      property over the fixture feed and made sources).
- [ ] `--all` gives the API lines as before, and `ok` is the same with and
      without it.
- [ ] A game that uses none of the changed items gets counts, no lines, and
      `ok: false`.
- [ ] `cargo xtask contract` finds no break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the reader of a line (a function, a method, a generic type, a
  field, an `impl`, a macro); the match on each rule above; the counts.
- Property: listed plus left out is all.
- Snapshot: the text and the JSON over the fixture feed.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
