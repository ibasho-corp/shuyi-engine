---
id: "4342"
title: "`Arena::retain` moves a game's shots and enemies and drops the finished ones in one pass"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4342 — `Arena::retain`

## Context

Found by the audit of 2026-12-22. The `shuyi-stage-field` skill, step 4
(`skills/shuyi-stage-field/SKILL.md:110`), and the book's *Many things at
once* (`site/content/learn/book/rules-as-commands.md:292`) tell a game to
keep its motes, enemies and shots in an `Arena<T>` (ticket 2170). The
commonest thing done to those in a step is: move each one, and drop the
ones that are finished.

`Arena` has `insert`, `remove`, `clear`, `iter`, `iter_mut` and `ids`
(`crates/core/src/arena.rs:276-381`). `iter_mut` borrows the arena, so
the obvious loop, `remove` inside `iter_mut`, doesn't compile. The game
collects the ids of the finished ones into a `Vec` and calls `remove` for
each. `Vec` and `BTreeMap` have `retain`, so a reader, or an agent, looks
for it here.

The order in which slots are freed decides which ids come next, and so the
state's hash. Today each game that writes the loop picks that order itself.

This is convenience, not speed: it saves one small `Vec` in a step that
removes something, and a round trip with the borrow checker. Nothing was
measured, and no example here uses `shuyi_core::Arena` yet.

## Nick input

None.

## Scope

**In:**
- `pub fn retain(&mut self, keep: impl FnMut(Id<T>, &mut T) -> bool)`.
- One private function that frees a slot, used by `remove`, `clear` and
  `retain`, which would otherwise write the same steps three times.
- An upper `size_hint` on `Iter`, `IterMut` and `Ids`: the slots left.
- The skill's step 4 and the book's paragraph name it, with a line of code.

**Out (do not do):**
- `insert_at` (2169 does it).
- A worked example of free movement in the skill (2899 does it).
- Changing the order `clear` frees in.

## Implementation steps

1. In `crates/core/src/arena.rs`, move the freeing (`len` down, the
   generation up by one and the index on the free list, or the slot
   retired at the last generation) out of `remove` (298-310) and `clear`
   (346-360) into one private function over a slot, the free list and
   `len`. The value is dropped after the books agree, as `clear`'s comment
   says.
2. Write `retain`: visit the live values in id order; when `keep` gives
   false, free the slot, then drop the value.
3. Its doc says: the values are visited in id order and may be changed;
   the slots are freed in that order, as calling `remove` on each in id
   order does, so the last one freed is the first reused, which is the
   other way round from `clear`; if `keep` or a drop panics, what was
   visited so far is done, the rest is kept, and the arena agrees with
   itself. Give it an example of shots that move and leave the screen.
4. Add the `size_hint`s. The lower bound stays 0.
5. The skill and the book.

## Acceptance criteria

- [ ] For any sequence of inserts and removes and any set to drop,
      `retain` leaves an arena equal to one where those ids were collected
      and removed in id order: the same serde form, free list included,
      and the same next five ids (property test).
- [ ] A value changed inside `keep` and kept holds the change.
- [ ] A slot at its last generation is retired by `retain`, not listed as
      free.
- [ ] A `keep` that panics on the third value, and a value whose drop
      panics, each leave an arena whose `len`, slots and free list agree:
      it saves and loads (`crates/core/src/arena/tests/unwind.rs`).
- [ ] `iter().size_hint()` never says fewer than `iter().count()`.
- [ ] Every existing test of the arena passes unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-core`'s clippy and tests pass locally.

## Tests required

- Unit: a change kept; a retired slot; an empty arena; keeping none and
  keeping all.
- Property: `retain` against collect and `remove`.
- Unwinding: the two panics.

## Completion notes

*(Filled in by the session that completes the ticket.)*
