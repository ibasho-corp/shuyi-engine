---
id: "3728"
title: "`shuyi changes` says when a migration has no find strings, and matches a find string at word boundaries"
type: feature
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3728 — `shuyi changes` says when a migration has no find strings, and matches a find string at word boundaries

## Context

1. **The game ticket:** game#1446
   ([`tickets/done/1446-the-pin-move-reads-the-engines-migrations-from-cargo-shuyi-changes.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/done/1446-the-pin-move-reads-the-engines-migrations-from-cargo-shuyi-changes.md),
   game PR #954). Its pin-move skill now runs `shuyi changes` before
   the pin moves and starts each break's fixes from the migrations'
   call sites. It is not a blocker: the game reads the answer as it is,
   and its gates find what the answer misses.
2. **The job:** tell a game's agent, from the answer alone, which
   migrations it must search for by hand, and don't name call sites
   that are another item whose name ends the same way.
3. **No friction review:** two gaps found by testing the op (3456) on a
   real pin move.
4. **What was found.** game#1446 ran `cargo shuyi changes --from
   4a7b556f --to 81ff016f` (the game's move of 2026-12-01, game PR
   #952) and searched each migration's `find` strings in the game's
   code from before that move (game commit `e378d3ac^`):
   - **No `find`, reads as none.** 3520's five migrations (the kits
     behind default features) have no `find`, which
     `tickets/README.md` allows. The text answer says "Call sites:
     none in this game." (`crates/cli/src/contract/changes.rs`,
     `render`, where `migration.found` is empty) whatever the game
     holds, and the game's root `Cargo.toml` needed the change: its
     four engine lines had `default-features = false`. Only the build
     after the pin moved found it.
   - **Substring matches.** `walk::call_sites` matches a `find` string
     anywhere in a line (`match_indices`), so 2503's `Plan {` named 16
     sites in the game, among them `AttackPlan {` and `StrikePlan {`,
     items of the game's own whose names end in `Plan`.
5. **Generic shape:** a changelog reader that lists each migration's
   call sites in a project's code, and says when it couldn't search.
   A farming game moving its engine pin reads the same answer: a
   migration of `Timer::new` with `find: ["Timer::new("]` mustn't name
   its `CropTimer::new(`.

2523 (open) builds the `shuyi-upgrade` skill on this answer.
**Either order with 2523:** if 2523 is done, its skill says a migration
"with no find strings" is searched by hand, in this ticket's words; if
not, nothing to do (2523 reads the answer as this ticket leaves it).

## Nick input

None.

## Scope

**In:**
- The text answer of a migration whose `find` is absent or empty says
  `Call sites: not searched (this migration has no find strings): look
  for its "before" by hand.` in place of `Call sites: none in this
  game.`. A migration with `find` strings and none found keeps `Call
  sites: none in this game.`.
- `walk::call_sites` matches a `find` string at word boundaries: when
  its first character is an identifier character (`_` or alphanumeric),
  the character before the match isn't one; when its last character is
  one, the character after the match isn't one. A `find` string that
  starts or ends with punctuation matches there as before.
- The JSON answer is unchanged in shape: a migration's `find` and
  `found` already tell the two cases apart. No public type changes.
- Two `Behaviour:` lines in the completion notes (shuyi-cli): the new
  text, and the word-boundary match.

**Out (do not do):**
- Adding `find` strings to done tickets' migration blocks, or requiring
  one (`find` stays optional: `tickets/README.md`).
- Matching by syntax (a Rust parser, `syn`): a substring at word
  boundaries is the whole change. The same name for a different item
  (a game's own `struct Plan`) still matches; that is the reader's call.
- The `shuyi-upgrade` skill (2523).

## Implementation steps

1. `crates/cli/src/contract/changes/walk.rs`, `call_sites`: skip a
   match whose neighbours break the word-boundary rule above. Columns
   stay 1-based in characters.
2. `crates/cli/src/contract/changes.rs`, the text render: when
   `migration.find` holds no non-empty string, write the "not searched"
   line.
3. The op's help and the MCP tool's description, if either says what
   "none" means, say it once more in the new words.

## Acceptance criteria

- [ ] A migration with no `find` (absent, or `[""]`) renders `Call
      sites: not searched …`; one with `find` and no site renders
      `Call sites: none in this game.`.
- [ ] `call_sites("Plan {", …)` finds `let p = Plan {`, `Plan {` at a
      line's start and `Plan {x` (the `find` ends in `{`, punctuation),
      and not `AttackPlan {` or `my_Plan {`.
- [ ] `call_sites("Timer::new(", …)` finds `Timer::new(60)` and not
      `CropTimer::new(60)`.
- [ ] A `find` string starting with punctuation (`.entry(`) matches
      `agent.entry(` as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cases above, in `crates/cli/src/contract/changes/tests.rs`.
- Property: none.
- Snapshot / integration: none.

## Completion notes

