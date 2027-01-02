---
id: "4905"
title: "A game's own rule trims a RON file by its entries, and asks a cut list which entries it keeps"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 4905 — A game's own rule trims a RON file by its entries

> **For 0.2.0** (Nick, 2026-12-31): asked whether to write this ticket for the game's demo, Nick answered "yes".

## Context

A request from the game.

1. **The game ticket:** game#1401
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1401-the-demo-cut-on-the-engines-cut-list.md`).
   It is not a blocker of this one: it waits for this.
2. **The job in one sentence:** a build that makes a smaller edition trims a
   data file by a rule of the game's own, and that rule can ask the
   edition's cut list what it keeps of another file.
3. **The friction numbers:** 3444's row, in that ticket. 3444 (done) built
   the cut list
   ([ADR-0279](../../docs/adr/0279-a-cut-list-trims-what-an-edition-embeds.md));
   its completion notes name these two as left out until Nick was asked.
   Without them a game that needs such a rule keeps a RON scanner of its own
   beside the engine's.
4. **The generic shape,** in `crates/embed/src/cut.rs`:
   - A list's `keep` line names the entries one by one. A `cut::Rule` gets a
     file's text and may cut it further, but the function that finds the
     entries, `ron::keep_entries`, is private to the module, so the rule
     must find the brackets, strings and keys itself.
   - A rule is handed the list as a `&Plan`. It can ask `Plan::left_out`
     about another file, which answers for the list alone. It can't ask
     what the list's `keep` lines keep: `Plan::keeps` is private.
5. **An example from a game that isn't tactics:** a farming game's demo keeps
   two crops of `data/crops.ron` by a `keep` line. Its table of descriptions,
   `text/crops.ron`, has an entry for each crop, keyed by a field `crop`. One
   rule of the game's keeps the descriptions of the crops the list keeps, and
   the list doesn't name them twice.

## Nick input

None.

## Scope

**In:**
- **`cut::keep_entries(text, field, key, keep)`**, public: the function
  `cut/ron.rs` has, with its signature. `field` is the field of the file's
  top-level struct that holds the map or list (`None`: the top level), `key`
  the field that names an entry which is a struct (`"id"` for a list's own
  lines), and `keep` the game's test of an entry's key. Its error stays a
  `String`, which is what `Rule::rewrite` answers.
- **`Plan::keeps_entry(&self, path: &str, key: &str) -> Option<bool>`**:
  whether the list's `keep` lines for the file at `path` keep the entry
  `key`, by the rule those lines follow (`turnip` keeps `turnip.plural`),
  whichever field a line names. `None` when no `keep` line names the file,
  so it is whole. It counts no line as used, on any plan, so
  `Plan::unused` still finds a stale line.
- Both documented with an example that runs, the second one inside a `Rule`.
- The cut list's paragraph in the book's export chapter and in the
  `shuyi-ship` skill: a clause on a game's own rule.
- ADR-0279 gets a line under its §5.
- **What changes for the game:** nothing breaks; both are additions.
  game#1401 follows with the pin.

**Out (do not do):**
- A new kind of line in the list, and a list's own rule for unknown lines.
- A way to list every key a `keep` line names, or to ask whether a list cuts
  anything: a game can read its own list file for that.
- One RON scanner for this crate and `shuyi-assets`: `shuyi-embed` has no
  dependency (ADR-0138).
- Any change to what `Table::cut` writes.

## Implementation steps

1. Read ADR-0279, `cut.rs`, `cut/ron.rs` and `cut/tests.rs`.
2. Make `keep_entries` public through `cut`, beside `strip_comments`, and
   write its documentation for a caller outside: what counts as an entry's
   key, what happens to the text around it, each error.
3. Add `Plan::keeps_entry` over the `Does::Keep` lines and `dotted`. Don't go
   through `keeps`, which marks lines used.
4. The tests, then the docs. The skill is within 24 bytes of its cap
   (`tools/context-budget.ron`, `cargo xtask check-context`): make room in it,
   don't raise the cap.

Expected size: about 200 lines (code 40, tests 120, docs 40).

## Acceptance criteria

- [x] From outside the crate (the documentation's example, or
      `crates/embed/fixture`), a `Rule` keeps the entries of a list of
      structs by a key field that isn't `id`, and the text of each entry
      kept is byte for byte the file's.
- [x] With `keep data/crops.ron: turnip`, `keeps_entry` answers `Some(true)`
      for `turnip` and `turnip.plural`, `Some(false)` for `turnips` and
      `melon`, and `None` for a file with no `keep` line.
- [x] Two `keep` lines for two fields of one file: a key of either is kept.
- [x] Asking `keeps_entry` leaves `Plan::unused` as it was, on a plan and on
      the list a rule is handed.
- [x] The fixture's table, built with its list, is the same as before.
- [x] `cargo xtask api` lists two additions and no break.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and `shuyi-embed`'s clippy and tests pass locally.

## Tests required

- Unit: the cases above; `keep_entries` with a field, on a text that isn't
  RON, and on an entry with no such key.
- Property: `any_text_is_cut_or_refused_without_a_panic` covers
  `keep_entries` with a key other than `id`.
- Integration: a rule through `Table::cut_with`, using both.

## Completion notes

- `shuyi_embed::cut::keep_entries` is public, with the signature it had, and
  `Plan::keeps_entry` asks the list's `keep` lines. Both have an example that
  runs. Nothing `Table::cut` writes changed.
- The examples are the evidence for a rule outside the crate; the integration
  test runs one through `Table::cut_with`, in `crates/embed/src/tests.rs`, so
  the fixture and its table are untouched.
- Documented for a caller: `keep` is exact, so a rule that wants the dotted
  keys too asks for them, or asks `keeps_entry`.
- Coordinated: no peers told (the conductor's instruction)

Follow-ups: none
Game: game#1401
