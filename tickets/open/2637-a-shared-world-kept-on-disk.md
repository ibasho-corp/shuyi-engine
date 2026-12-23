---
id: "2637"
title: "A shared world and its accounts kept on disk: a crash loses at most a second of play, sign-ins, bans or deletions, a start restores the rest, and a daily backup"
type: feature
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2636"]
nick_input: none
completed:
---

# 2637 — A shared world and its accounts kept on disk

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's world
  and its players' characters persist, and the world runs for a long
  time without updates.
- 2631 makes the world a pure state machine with `World::save` and
  `restore`, and a `Journal` that replays it exactly; 2633's `Accounts`
  and 2635's chat lists serialize; 2636 runs it all in `shuyi-server`.
  This ticket writes them to disk and reads them back, in the server (the
  only layer that touches files, `AGENTS.md` rule 5).
- **The scheme:** a snapshot of the world every `snapshot_secs` (default
  300), and between snapshots a journal of 2631's entries appended and
  flushed every second. The accounts and the chat lists are a small file
  of their own, written whole in that same flush when they changed. A
  start loads the last good snapshot and replays the journal after it, so
  a crash loses at most the last second; a replayed world's hash is
  checked against the hashes the journal holds.
- **Why the accounts aren't in the snapshot:** the journal holds only
  the world's joins, leaves and commands. With the accounts in the
  snapshot alone, a crash would undo up to 300 s of sign-ins, bans,
  mutes and deletions. It would also hand out again the `AccountId` of an
  account made since the snapshot, and as 2636 uses that id as the
  world's `JoinKey`, a stranger could get the first player's character
  from the replayed world.
- The host (2618's VM) has one disk. A backup on the same disk guards
  against a bad write, not a lost VM; 3609 decides where an off-machine
  copy goes (a free place, or none: an example's world may start over).
- `grep -rnw` over `tickets/open` for `Snapshot`, `snapshot_secs`,
  `journal`: 1147 (parked) uses "snapshots" for network state sync, a
  different thing; 1150 (parked) sketches persistence for MMO scale and
  is amended to read this. 2607 (parked) syncs a game's local saves to a
  cloud, also different.

**Who uses it**: every game of 2631's list on a server.

Amended 2026-12-22 (audit): accounts and chat lists move out of the
300-second snapshot into their own file, flushed each second, and a start
opens a fresh journal instead of appending to the one it replayed.

## Nick input

None.

## Scope

**In:** in `crates/server`, under the `world` feature.

- **Files** in `state_dir` (2640's setting):
  - `world-<step>.snap`: a version byte, the engine version, the game's
    `Made`, then `World::save`'s bytes (2631: the rules, the rng, the
    step, the key table and the kept players), and a checksum (a 64-bit
    hash of the rest, `shuyi_core`'s);
  - `journal-<step>.log`: 2631's entries after that snapshot, each
    length-prefixed with its checksum, plus the world's hash every 20
    entries;
  - `accounts.bin`: a version byte, 2633's `Accounts` and 2635's lists,
    and a checksum; `accounts.prev.bin` is the good copy before it.
- **Writing:** a snapshot is written to `*.tmp`, flushed (`sync_all`),
  renamed, and the directory flushed (Unix), so a crash never leaves a
  half snapshot under the real name. The two newest snapshots and their
  journals are kept; older ones deleted.
- **The flush, once a second:** first `accounts.bin`, if an account or a
  list changed, written as a snapshot is, with the old file renamed to
  `accounts.prev.bin`; then the journal, appended and flushed. In this
  order no journal entry on disk names an account the disk lacks. An
  answer that an account was deleted (`Deleted`) is sent after the flush
  that holds the deletion.
- **Starting,** before the port accepts a player:
  1. the newest snapshot whose checksum is good, then its journal and any
     later one, in order. A bad entry ends its journal (a torn last write
     is expected after a crash: it is dropped), and the log says how many
     entries were replayed. A replayed hash that differs from the
     journal's stops the start with an error naming the step: the world
     is never run in a state that may be wrong. A snapshot of another
     game (`Made`) or a newer version refuses to start, with the reason;
  2. `accounts.bin`, or `accounts.prev.bin` when it is missing or its
     checksum is bad, with a log line. A world on disk with neither good
     refuses to start: an empty table would hand out used ids;
  3. `World::forget` for each key of the world whose account is gone: the
     accounts may be newer than the last entry replayed, or be the older
     copy;
  4. a new snapshot, and its empty journal. A journal that was replayed
     is never appended to: the next start would stop at its torn entry
     and lose everything after it.
- **The version of the rules:** the snapshot holds the game's
  `Made`; a game whose rules changed brings its own migration (a
  function `R::upgrade(old_bytes, old_made) -> Result<R, …>` with a
  default that refuses), written in the crate's docs. Delve's loop of
  floors (3603) is part of the rules, so a long run needs no migration.
- **Backup:** once a day, the newest snapshot, `accounts.bin` and the
  secret file (2634) are copied to `state_dir/backup/` (seven kept). A
  command `operator backup <dir>` writes a copy elsewhere. The crate's
  docs say that a deleted account and its character stay in the older
  copies until those are replaced: seven days for the backups, about two
  `snapshot_secs` for the snapshots.
- **Shutdown:** SIGTERM writes a snapshot and `accounts.bin` before
  exiting (2616's flush window grows to 5 s when a world is running).
- **Crash test:** a test runs the server binary of `Tag` (2631) as a
  child process, plays scripted clients, kills it without warning at
  random moments (`Child::kill`), starts it again, and checks the world
  and the accounts against what the clients saw acknowledged. A kill
  keeps what the system has cached, so it seldom tears an entry: the torn
  journal is a case of its own, with bytes appended by hand.

**Out (do not do):**
- A database (SQLite or other): plain files fit one process and dozens
  of players; the ADR of 2631 says so, and a later ticket may change it.
- Copies off the machine (3609 decides).
- Migrating a real game's old snapshots (each game's own work).

**Estimated size:** about 1,300 lines (code 600, tests 600, docs 100).

**Split:** past 1,000 lines, split off the daily backup and `operator
backup` into a new ticket that 3609 then also waits for.

## Implementation steps

1. Read 2631's `Journal` and 2636's `run_world`.
2. The snapshot's writer and reader, with the checksum and the atomic
   rename; `accounts.bin` through the same writer.
3. The journal's appender and reader, and the flush's order.
4. Starting: load, replay, check, forget, the new snapshot and journal.
5. The backup and its operator command.
6. The crash test.

## Acceptance criteria

- [ ] A world stopped with SIGTERM starts again with the same hash.
- [ ] The crash test kills the server 20 times at seeded random moments;
      each start's hash equals the replay of a prefix of the acknowledged
      commands, and the missing tail is at most one second of them.
- [ ] Between two snapshots, a test signs in a new account, bans one,
      mutes one and deletes one, kills the server 2 s later and starts
      it: the new account resumes its own character, the ban and the mute
      hold, the deleted account and its character are gone, and the next
      new account gets an id never given before.
- [ ] A snapshot with a flipped byte is skipped for the older one, whose
      journal and the later one are both replayed. `accounts.bin` with a
      flipped byte is skipped for `accounts.prev.bin`; with both bad the
      start is refused.
- [ ] A journal with a torn last entry replays up to it; after that
      start, 5 s of play and another kill, the next start still has the
      play from after the first one (all but its last second).
- [ ] A replay whose hash differs from the journal's stops the start with
      an error naming the step.
- [ ] A snapshot of another game refuses to start.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the snapshot, journal and accounts formats round trip; every
  refusal.
- Property (proptest): random bytes never panic the readers.
- Integration: the crash test (`crates/server/tests/world_crash.rs`),
  on Linux and Windows in CI.

## Completion notes
