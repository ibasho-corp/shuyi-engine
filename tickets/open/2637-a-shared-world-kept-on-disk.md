---
id: "2637"
title: "A shared world kept on disk: a snapshot and a journal written so a crash loses at most a second, restored at start, and a daily backup"
type: feature
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2636"]
nick_input: none
completed:
---

# 2637 — A shared world kept on disk

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's world
  and its players' characters persist, and the world runs for a long
  time without updates.
- 2631 makes the world a pure state machine with a `Journal` that
  replays it exactly; 2633's `Accounts` and 2635's chat lists serialize;
  2636 runs it all in `shuyi-server`. This ticket writes them to disk and
  reads them back, in the server (the only layer that touches files,
  `AGENTS.md` rule 5).
- **The scheme:** a snapshot of the world, the kept players, the
  accounts and the chat lists every `snapshot_secs` (default 300), and
  between snapshots a journal of 2631's entries appended and flushed
  every second. A start loads the last good snapshot and replays the
  journal after it, so a crash loses at most the last second; a
  replayed world's hash is checked against the hashes the journal holds.
- The host (2618's VM) has one disk. A backup on the same disk guards
  against a bad write, not a lost VM; 3609 decides where an off-machine
  copy goes (a free place, or none: an example's world may start over).
- `grep -rnw` over `tickets/open` for `Snapshot`, `snapshot_secs`,
  `journal`: 1147 (parked) uses "snapshots" for network state sync, a
  different thing; 1150 (parked) sketches persistence for MMO scale and
  is amended to read this. 2607 (parked) syncs a game's local saves to a
  cloud, also different.

**Who uses it**: every game of 2631's list on a server.

## Nick input

None.

## Scope

**In:** in `crates/server`, under the `world` feature.

- **Files** in `state_dir` (2640's setting):
  - `world-<step>.snap`: a version byte, the engine version, the game's
    `Made`, then the world, the kept players, the accounts and the chat
    lists, in 2631's byte form, and a checksum (a 64-bit hash of the
    rest, `shuyi_core`'s);
  - `journal-<step>.log`: 2631's entries after that snapshot, each
    length-prefixed with its checksum, plus the world's hash every 20
    entries.
- **Writing:** a snapshot is written to `*.tmp`, flushed (`sync_all`),
  renamed, and the directory flushed (Unix), so a crash never leaves a
  half snapshot under the real name. The journal is appended and flushed
  once a second. The two newest snapshots and their journals are kept;
  older ones deleted.
- **Starting:** the newest snapshot whose checksum is good, then its
  journal's entries in order until the first bad one (a torn last write
  is expected after a crash: it is dropped, and the log says how many
  entries were replayed). A replayed hash that differs from the
  journal's stops the start with an error naming the step: the world is
  never run in a state that may be wrong. A snapshot of another game
  (`Made`) or a newer version refuses to start, with the reason.
- **The version of the rules:** the snapshot holds the game's
  `Made`; a game whose rules changed brings its own migration (a
  function `R::upgrade(old_bytes, old_made) -> Result<R, …>` with a
  default that refuses), written in the crate's docs. Delve's loop of
  floors (3603) is part of the rules, so a long run needs no migration.
- **Backup:** once a day, the newest snapshot and the secret file
  (2634) are copied to `state_dir/backup/` (seven kept). A command
  `operator backup <dir>` writes a copy elsewhere.
- **Shutdown:** SIGTERM writes a snapshot before exiting (2616's flush
  window grows to 5 s when a world is running).
- **Crash test:** a test runs the server binary of `Tag` (2631) as a
  child process, plays scripted clients, kills it without warning at
  random moments (`Child::kill`), starts it again, and checks that the
  world's hash equals a replay of what the clients saw acknowledged.

**Out (do not do):**
- A database (SQLite or other): plain files fit one process and dozens
  of players; the ADR of 2631 says so, and a later ticket may change it.
- Copies off the machine (3609 decides).
- Migrating a real game's old snapshots (each game's own work).

**Estimated size:** about 1,100 lines (code 500, tests 500, docs 100).

**Split:** past 1,000 lines, split off the daily backup and `operator
backup` into a new ticket that 3609 then also waits for.

## Implementation steps

1. Read 2631's `Journal` and 2636's `run_world`.
2. The snapshot's writer and reader, with the checksum and the atomic
   rename.
3. The journal's appender and reader.
4. Starting: load, replay, check.
5. The backup and its operator command.
6. The crash test.

## Acceptance criteria

- [ ] A world stopped with SIGTERM starts again with the same hash.
- [ ] The crash test kills the server 20 times at seeded random moments;
      each start replays to a hash equal to the replay of the
      acknowledged commands, and loses at most a second of them.
- [ ] A snapshot with a flipped byte is skipped for the older one; a
      journal with a torn last entry replays up to it.
- [ ] A replay whose hash differs from the journal's stops the start with
      an error naming the step.
- [ ] A snapshot of another game refuses to start.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the snapshot and journal formats round trip; every refusal.
- Property (proptest): random bytes never panic the readers.
- Integration: the crash test (`crates/server/tests/world_crash.rs`),
  on Linux and Windows in CI.

## Completion notes
