---
id: "4541"
title: "A session's scene_patch says a shifted list in two changes, and is never much longer than the scene it replaces"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/diff.rs", "crates/cli/src/contract/diff/tests.rs", "crates/cli/src/mcp/news.rs"]
---

# 4541 — A scene patch for lists that shift

## Context

Found by the audit of 2026-12-22, by reading the code.

With `answer: "new"`, a session's `step` answers the scene as a JSON Patch
(3723). `diff` in `crates/cli/src/contract/diff.rs` compares arrays index by
index. When an item is added or removed at the front or in the middle (the
first enemy dies, a card is played, a queue moves on), every later item is
compared with its neighbour, and each field that differs is an operation
with its whole pointer. `Carried::take_scene` (`mcp/news.rs`) sends the
patch without comparing its size with the scene's.

The engine's own Snake does this on every move: `body` is a list with the
head first, and a move inserts at 0 and pops the end
(`examples/snake/src/rules.rs`). A straight snake of 20 tiles gives 20
operations such as `{"op":"replace","path":"/body/7/x","value":12}`, about
46 bytes each in compact JSON: 920 bytes, where the whole list is about 300
and one `add` with one `remove` about 86 (counted by hand). In the
pretty-printed text the ratio to the whole list is nearer 1.4 than 3.

3723 chose index by index because it is simple. Today only a client that
asks for `new` pays. 3788 makes `new` the default.

## Nick input

None.

## Scope

**In:**
- **Lists are aligned.** For two arrays, `diff`:
  1. skips the equal items at the start and at the end;
  2. finds a longest common subsequence of equal items in the middle, when
     each side has at most 256 there; past that, it pairs by index as today;
  3. between two kept items, pairs the leftover old and new items by
     position and compares each pair field by field, as today, then removes
     the old ones left or adds the new ones left.

  So a list whose items each moved a little keeps its small changes, and a
  list that shifted by one is one `add` and one `remove`. Operations are
  written from left to right, with the index each has when it is applied.
- **A bound on the size.** After an object or an array is compared, if its
  operations serialize to more than its new value in one `replace` plus 128
  bytes, that one `replace` is answered instead. The 128 bytes keep today's
  readable small patches: one `replace` of a whole small object tells a
  reader less than the field that changed. Lengths are counted with a
  writer that only counts, not by building text.
- The module doc of `diff.rs` and `docs/contract.md` (*What is new since the
  last answer*), which both say "index by index, a longer one adding at its
  end". A `Behaviour:` line. `apply` and the wire don't change: RFC 6902 has
  `add` and `remove` at an index.

**Out (do not do):**
- `move` and `copy` operations.
- Naming a list's items by a key of the game's (3473 names a scene's
  things).
- Changing the default of `answer` (3788 does it).

## Implementation steps

1. Write the test of the 20-tile snake first and record what today's code
   gives: the operations and the bytes.
2. Split the array arm of `diff` into its own function: trim, align, walk.
   Keep a running index into the array as it is while the patch is applied.
3. Add the length count and the bound. Compute each container's new length
   once, bottom-up.
4. Run the existing tests of `diff/tests.rs` unchanged. They are small
   enough to stay under the 128 bytes. A longer or shorter array still adds
   and removes at its end when its first items pair.
5. Docs.

## Acceptance criteria

- [ ] A straight 20-tile snake's move gives at most 2 operations under
      `/body`, on Snake's real scene; the notes have the patch's bytes
      before and after.
- [ ] Removing the first of 30 structs of 4 fields is one operation.
- [ ] A list in which one item stayed and every other changed one field
      gives one operation for each changed field, or one `replace`.
- [ ] For any two values, the patch in compact JSON is at most the length of
      one `replace` of the whole plus 128 bytes.
- [ ] The existing tests of `contract/diff/tests.rs` and the `/hero/y`
      expectation in `crates/cli/tests/it/mcp.rs` pass unchanged.
- [ ] Two lists of 5,000 different numbers are paired by index (the cap
      holds: a unit test), and the notes have the time that takes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `the_patch_makes_before_into_after` also draws `after` from
  `before` by inserting, removing and changing items of lists of up to 40,
  which today's strategy (two independent values, lists of at most 3) never
  does.
- **Guard:** a property test of the size bound above, so no later change
  sends a patch far longer than the scene.
- Unit: the cap's edge at 256 and 257 items; a list emptied and one filled.

## Completion notes
