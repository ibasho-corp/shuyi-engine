---
id: "2641"
title: "shuyi-server keeps a few sockets for /healthz and /stats when players fill max_conns"
type: feature
milestone: "Engine: networking"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2616"]
nick_input: none
completed:
---

# 2641 — shuyi-server: probes keep a place past `max_conns`

## Context

- 2616 (done) counts every open socket against `max_conns` (200) and
  `per_ip` (4) as it is accepted, before its head is read
  (`crates/server/src/limits.rs`, `conn::serve`): a socket past a cap is
  answered `503` or `429` and closed at once, so a refused socket never
  holds a task.
- So a server whose sockets are all players' answers no `/healthz` and
  no `/stats`: 2618's deploy polls `/healthz` after a restart, and 2619's
  watch reads both from outside. A full server reads as a down one.
  CodeRabbit raised it twice on 2616's PR (#796).
- How likely: a restart starts with no socket, and 10 rooms of 8 seats
  hold 80 players and 80 watchers, so play alone rarely fills 200. But
  clients refused `Busy` keep their links open (2615) and count too.

## Nick input

None.

## Scope

**In:**

- **A spare for requests:** a socket is admitted up to `max_conns` plus
  a small fixed spare (8), and a `/play` upgrade only while fewer than
  `max_conns` players are linked: past that it is answered `503` and
  closed. `/healthz`, `/stats` and the rest use the spare when the
  players hold `max_conns`.
- `limits::Admission` counts players apart from sockets (`Slot` becomes
  a player's at its upgrade, as it is counted by address for a proxy's
  sockets today).
- `ServerConfig::max_conns`' docs, the crate docs' *The limits* and
  `/stats`' `connections` say what is counted; `/stats` gains
  `players`, the sockets past their upgrade (a field the crate docs'
  table lists).

**Out (do not do):**

- A separate port or address for probes, or exempting an address from
  the caps: the spare serves every probe source alike.
- Per-address limits for requests apart from players.

**Estimated size:** about 300 lines (code 100, tests 150, docs 50).

## Implementation steps

1. `limits.rs`: the spare, and players counted at their upgrade.
2. `conn::route`: the upgrade asks for a player's place.
3. `/stats`' `players`; the docs.
4. The tests.

## Acceptance criteria

- [ ] With `max_conns` 3 and three players linked, `/healthz` answers
      `200 ok` and `/stats` parses, and a fourth `/play` is answered `503`.
- [ ] Past `max_conns` plus the spare, a socket is answered `503` before
      its head is read, as now.
- [ ] 2616's tests pass unchanged, but those whose numbers the spare
      moves, each saying why.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Admission`'s spare and its count of players (in
  `crates/server/src/limits/tests.rs`).
- Integration, in `crates/server/tests/it/limits.rs`: the criteria above,
  on `127.0.0.1:0`.

## Completion notes
