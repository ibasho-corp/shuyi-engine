---
id: "3608"
title: "Measure the delve server at sixty players: CPU, memory, disk writes and bytes a player, and whether it fits beside trails on trails' free VM"
type: research
milestone: "Engine: examples"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3606", "2791"]
nick_input: none
completed:
---

# 3608 — Measure the delve server

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): "probably dozens
  on launch/peak and 0-5 people on avg", on an always-free VM: trails'
  own if it fits ("we'll have to measure usage"), else another free one.
- 2791 measured trails at ten full rooms on the host 2618 chose
  (Oracle's E2.1.Micro or A1.Flex), with `/stats` and the process's own
  numbers. This ticket measures delve the same way, at **60 players**
  (twice the dozens of a peak), and answers one question for 3609: does
  delve fit beside trails on trails' VM?
- 2616 sized trails to "under 256 MB" for the Micro's 1 GB; delve adds a
  world, its views, the accounts, chat and files.

## Nick input

None.

## Scope

**In:**
- **Bot clients:** `examples/delve/examples/load.rs`, N scripted clients
  over real WebSockets: each signs in through `FakeProvider` (3606's dev
  config), makes a character, joins parties of one to six, walks,
  fights, chats a line every 30 seconds, and a tenth of them leave and
  come back each minute.
- **Runs:** on a Linux machine (a CI runner, or WSL on Nick's machine as
  the `wsl-tools-without-sudo` memory says; never a mutation run), 10,
  30 and 60 players for 15 minutes each; then, if 2791's numbers show
  the VM's spare room, a run of delve's 60 beside trails' 10 full rooms
  on one machine.
- **Numbers:** CPU (cycles, not process time, where the run is on
  Windows), resident memory at peak, `/stats`' view bytes and egress per
  player a second, the snapshot's size, the journal's bytes a minute,
  disk writes a minute, the steps skipped.
- **Report:** `docs/research/3608-delve-server-load.md` (research files
  are named by their ticket there), with a dated table in
  `examples/delve/README.md` as 2791 gives trails' README: the tables, the month's egress
  at a peak of 60 and at an average of 5, what the free disk (Oracle's
  Always Free block volume, as 2618 found it) holds in snapshots and
  backups, and the answer: **fits beside trails**, **needs its own free
  VM**, or **needs something that costs money** (then 3609 asks Nick
  first, the rule of 2026-11-23).

**Out (do not do):**
- Hosting (3609).
- Tuning the code beyond what a run shows as a clear fault (a leak, a
  step that takes longer than its 250 ms): such a fault gets a ticket.

## Implementation steps

1. Read 2791's report and scripts.
2. The load client.
3. The runs; the numbers.
4. The report and its answer.

## Acceptance criteria

- [ ] The report has the tables for 10, 30 and 60 players, and the
      beside-trails run or why it wasn't needed.
- [ ] It answers the question in one of the three words above, with the
      numbers that decide it.
- [ ] A fault found has its own ticket, named in the completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (a measurement). The load client builds in CI as an example.

## Completion notes
