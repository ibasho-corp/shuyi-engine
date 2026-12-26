---
id: "4615"
title: "After a crash, a new game's title says so once and opens the folder with the report"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4083"]
nick_input: none
completed:
---

# 4615 — After a crash, the title says so once

## Context

Found by the audit of 2026-12-22, by reading the code.

A panic writes a crash report beside the saves and ends the program
(3046, [ADR-0079](../../docs/adr/0079-crash-reports-one-panic-hook-per-backend-writing-through-the-games-storage-offered-once-and-the-games-record-added-on-native.md)).
The player is told at the next start, if the game tells them:
`Setup::last_crash` holds the report, offered once.

A game on the short path, which is every game `shuyi new` makes, can't
even ask. `BasicGame::start`'s load keeps only `setup.ctx(ctx)`
(`crates/platform/src/basic.rs:465-468`), and `Setup::ctx` drops
`last_crash` (`crates/platform/src/app.rs:222-235`). `App::setup` still
calls `offer_last_crash` (`app.rs:1464`), which marks the report as
offered. So it is used up with nobody seeing it. No template, example or
field of `Ctx` reads it (searched on 2026-12-22), and
`docs/crash-reports.md`, *Telling the player*, shows only the
`Start::new` way without saying that the short path lacks one.

So a game crashes in silence twice. The player never hears that a report
exists and sends none, and `shuyi crash` and `replay --crash` have nothing
to read.

ADR-0079 leaves the words and the look to the game. The engine's title
screen (4083) is where a new game's words and look already are.

## Nick input

None.

## Scope

**In:**
- **`Ctx::crashed_last_time: bool`** (`crates/ui/src/ctx.rs`), `false` by
  default, set by `Setup::ctx` from `last_crash.is_some()`. It is a plain
  fact, as `key_prompt` is, so `shuyi-ui` learns nothing of reports. A
  session record's playback offers the crash again, so it sees the same
  value.
- **The engine's title screen (4083's)** shows one line over its menu
  while it is set, from a text key: "The game closed unexpectedly last
  time. It saved a report." Where `ctx.platform.storage_place` is a
  folder, the menu gets a last row, "Show the report", which calls
  `ctx.open_storage_folder(Folder::Storage)`. Play stays in focus.
- **Once.** The next start doesn't show it. In the same run, it goes when
  the player leaves the title.
- **Its texts** go where 4083 put the title's other keys. A game without
  them shows nothing and logs one line that names them.
- `docs/crash-reports.md`, *Telling the player*: the short path, first.
  The book's *Targets and export* (its sentence on `last_crash`), and the
  `shuyi-ship` skill.
- A `Behaviour:` line: a game on the engine's title shows the line after a
  crash.

**Out (do not do):**
- Sending the report anywhere (3047, parked). Its text or the panic's
  message on the screen: that is the developer's.
- A game with a title of its own: it reads the field and draws what it
  likes. The docs show how.
- A message at the moment of the crash.
- What a failed read does to the marker of the offered report (4107).
- Any line in the template's `title.rs`: its line budget is full
  (`tools/line-budget.ron`).

## Implementation steps

1. The field and `Setup::ctx`, with a test in `crates/platform`.
2. The line and the row in the title screen's plain-data view, then its
   glyph painter. The row uses the menu's own code for keys and pointer.
3. The text keys in the places 4083 used, and their `check-text` entries.
4. The template's test, the docs, the book and the skill.

## Acceptance criteria

- [ ] A game on `BasicGame`, started over a `MemoryStorage` holding a
      fatal report, has `crashed_last_time` set; started again over the
      same storage it is not. With a report that isn't fatal it is not.
- [ ] A game fresh from `shuyi new --template grid`, started so, shows the
      line on its title and starts a stage with one Confirm. After the
      stage is left, the line is gone.
- [ ] The row is there where `storage_place` is a folder, and pressing it
      asks for `Folder::Storage`. On the web's facts there is no row.
- [ ] With no crash, the title's snapshot is byte for byte 4083's.
- [ ] A recorded session of the start after a crash plays back to the same
      frames.
- [ ] `cargo xtask template-lines --check` passes with no number raised.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Setup::ctx`; the title's view with and without the fact, and
  with and without a folder.
- Snapshot: the title with the line, on the template's console.
- Integration: the template's test of the start after a crash.

## Completion notes

*(Filled in by the session that completes the ticket.)*
