---
id: "3728"
title: "`shuyi changes` says when a migration has no find strings, matches a find string at word boundaries, and searches a game's scripts and data too"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 3728 — `shuyi changes` says when a migration has no find strings, matches a find string at word boundaries, and searches a game's scripts and data too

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

6. **Files the search never opens.** `walk::visit` reads only `*.rs`
   and `Cargo.toml`, and skips every folder whose name starts with a
   dot, `.github/` too
   (`crates/cli/src/contract/changes/walk.rs:37-75`). A migration isn't
   limited to those files: 3361's `find` is a line of a shell script
   (`program="$out/$folder/$bin"`), and 2576's is text of `en.ron`
   (`{CursorLeft}/{CursorRight}`). Both answer "Call sites: none in this
   game." whatever the game holds, which reads as a finished search.
   The game's `scripts/check-release-package.sh` needed such a fix
   (row #808 of its `docs/engine/pins.md`, as the audit read it).

Amended 2026-12-22 (audit): the search also reads a game's scripts,
workflows and data files, and "none" says what was searched.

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
  game.`. A migration with `find` strings and none found says `Call
  sites: none in this game's code, data, scripts and workflows.`.
- `walk::visit` reads every UTF-8 file of up to 1 MB with one of these
  extensions: `rs`, `toml`, `ron`, `dlg`, `map`, `sh`, `ps1`, `yml`,
  `yaml`, `js`, `html`. It enters `.github/` and `.cargo/`. It still
  skips `target/`, `.git`, every other dot folder (so the copied
  `.claude/skills/shuyi-*` stay out) and nested workspaces. `md`, `json`
  and `txt` stay out: ledgers, tickets and lock-like files that quote
  engine names would bury the hits.
- A hit outside `*.rs` and `*.toml` is listed after the code hits.
- The places that say `*.rs` and `Cargo.toml` say the new set:
  `walk.rs`'s module docs, `changes.rs` (lines 13 and 150),
  `docs/contract.md` (line 1470) and ADR-0171 §1, which fixes the
  searched files and is amended (the `write-adr` skill).
- `walk::call_sites` matches a `find` string at word boundaries: when
  its first character is an identifier character (`_` or alphanumeric),
  the character before the match isn't one; when its last character is
  one, the character after the match isn't one. A `find` string that
  starts or ends with punctuation matches there as before.
- The JSON answer is unchanged in shape: a migration's `find` and
  `found` already tell the two cases apart. No public type changes.
- Three `Behaviour:` lines in the completion notes (shuyi-cli): the new
  text, the word-boundary match, and the wider search.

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
4. `walk::visit`: the extensions, the size limit and the two dot
   folders; the code hits first. Then the docs and ADR-0171.
5. Read the `find` strings of the done tickets' migration blocks once,
   and name in the notes any that looks to sit in a file kind the walk
   still leaves out.

## Acceptance criteria

- [x] A migration with no `find` (absent, or `[""]`) renders `Call
      sites: not searched …`; one with `find` and no site renders
      `Call sites: none in this game's code, data, scripts and
      workflows.`.
- [x] In a fixture game with `scripts/check.sh` holding 3361's string and
      `files/en.ron` holding 2576's, each is found with its line, as is
      a string in `.github/workflows/`. A string only in a `.md` file or
      under `.claude/` isn't.
- [x] `call_sites("Plan {", …)` finds `let p = Plan {`, `Plan {` at a
      line's start and `Plan {x` (the `find` ends in `{`, punctuation),
      and not `AttackPlan {` or `my_Plan {`.
- [x] `call_sites("Timer::new(", …)` finds `Timer::new(60)` and not
      `CropTimer::new(60)`.
- [x] A `find` string starting with punctuation (`.entry(`) matches
      `agent.entry(` as before.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cases above, in `crates/cli/src/contract/changes/tests.rs`.
- Property: none.
- Snapshot / integration: the fixture game above, read by
  `walk::sources`.

## Completion notes

`shuyi changes` now says a migration with no `find` string wasn't
searched, matches a `find` string at word boundaries, and searches the
game's scripts, data and workflows too. ADR-0334 amends ADR-0171 §1.

"Up to 1 MB" is 1,000,000 bytes. Code sites (`*.rs`, `*.toml`) come
before the others across all of a migration's `find` strings.

The done tickets' `find` strings were read once: none looks to sit in a
file kind the walk leaves out. One of 2262's spans two lines, which the
line-by-line search never matches: ticket 4926.

Behaviour: shuyi-cli: `changes`'s text says a migration with no `find` string was not searched, and one with no site names what was searched (code, data, scripts and workflows).
Behaviour: shuyi-cli: `changes` matches a `find` string at word boundaries, so it no longer names an item whose name only ends or starts the same way.
Behaviour: shuyi-cli: `changes` also searches `ron`, `dlg`, `map`, `sh`, `ps1`, `yml`, `yaml`, `js`, `html` and every `toml` file up to 1 MB, in `.github/` and `.cargo/` too, code sites first.

Book: none, the book doesn't describe `changes`'s search.

Skills: none, no schema's shape, template, format or problem code changes, and no shipped skill quotes this answer.

Game: nothing to adopt, the game reads the answer as text and gets the new lines at its next pin move.

Follow-ups: 4926
