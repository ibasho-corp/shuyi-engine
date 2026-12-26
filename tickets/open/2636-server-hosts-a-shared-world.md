---
id: "2636"
title: "shuyi-server hosts a shared world: signed-in players over WebSocket, the world's clock, chat beside it, and an operator's command to ban, delete and save"
type: feature
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2632", "2634", "2635"]
nick_input: none
completed:
---

# 2636 — shuyi-server hosts a shared world

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's one
  shared world on an always-free host, dozens of players at a peak.
- 2616 makes `shuyi-server` run a director's **rooms**
  (`pub fn run<G: RoomGame>(config, game)`). This ticket adds a second
  kind of server in the same crate: `run_world<R: WorldRules>`, over
  2631's `World`, 2632's views, 2634's sign-in and 2635's chat. The
  socket, limits, `/healthz`, `/stats`, the logs and SIGTERM handling are
  2616's, TLS and the cost guard 2640's, and all are reused, not copied.
- The decision keeps the operator able to act without reading reports:
  ban an account, delete a character. That needs a way in that isn't the
  public port.
- `grep -rnw` over `tickets/open` for `run_world`, `WorldServer`,
  `shuyi-server` and `operator`: 1146 (parked, a referee room kind, a
  third kind beside these), 2550 and 2606 (parked, read against the
  crate) and this set. 2637 adds the files; 3606 is delve's binary.

Amended 2026-12-22 (audit): a panic in the world's rules ends the
process, a deletion leaves a banned account and its ban in place, and the
world itself keeps the players who are away.

**Who uses it**: every game of 2631's list that runs on a server.

## Nick input

None.

## Scope

**In:** in `crates/server`, behind a feature `world` (off by default)
that turns on `accounts` (2634).

- **`pub fn run_world<R: WorldRules, P: ChatPlaces>(config: ServerConfig,
  rules: R, …) -> Result<(), ServerError>`**: the exact shape (how the
  game gives chat its `ChatPlaces` from the world, a trait on `R` or a
  function) is settled here and written in the crate's docs. It blocks
  until shutdown, as `run` does.
- **A connection's life:** `/play` upgrades as in 2616. Until it signs
  in or resumes (2634), a connection may send only `SignIn`, `Resume`
  and close; anything else closes it. Once signed in, its `AccountId` is
  the `JoinKey` of `World::join` (2631); the world itself keeps the state
  of players who are away (2631), and 2637 saves it with the world. One
  account has at most one connection: a second one takes over and the first is
  closed with a `Replaced` message.
- **The clock:** an interval at `R::STEPS_PER_SECOND`, as 2616's tick
  loop (at most 3 steps caught up, the rest counted as skipped). Each
  step: the connections' messages to the world and to chat, `advance`,
  then each player's part of the `Outbox` and chat lines sent.
- **A panic in the world's rules** (`WorldRules::apply` or `step`) ends
  the process; it is not caught and carried on from, because a world whose
  step stopped half way may be wrong and there is no other room to save.
  The step runs where a panic unwinds out of `run_world`, not in a spawned
  task, which would contain it. Nothing writes a snapshot of the panicked
  world. The log line names the step and never a player; the service's
  restart brings the world back from its files (2637 does them).
- **Silence and leaving:** a connection silent for `silent_secs`
  (default 60) or closed leaves the world (`World::leave`); the player's
  state is kept for their return.
- **Deleting an account** (`DeleteAccount` from 2634's wire): the world
  removes the player (`World::forget`), chat `forget`s them, `Accounts::delete`, then `Deleted` and close.
- **The operator's command:** a Unix socket at
  `<state_dir>/operator.sock` (mode 0600, the service's user only; on
  Windows, a named pipe or nothing, as the crate's docs say), and a
  small client in the game's binary (`<game>-server operator …`):
  - `stats`; `who` (a count and the characters' names, never an
    account's provider key); `ban <name> [days]` and `unban <name>`
    (closes the connection; 2633's `ban`); `delete <name>` (as deleting
    an account); `save` (2637's snapshot now); `say <text>` (a world
    line from "the operator").
  - `delete <name>` of a banned account removes the character and the
    chat lists, keeps the account and its ban (2633's `delete` answers
    `Banned`), and prints the account's number; `unban` takes a name or
    that number, since the name is gone.
  - Each command is logged by its name and its target's character name
    only.
- **`/stats`** gains the world's numbers: players connected, players
  kept, commands a second, bytes of views a second (2632's
  `WorldStats`), chat lines a second (a count only).
- **Limits:** `max_conns`, `per_ip` and `max_msg_bytes` from 2616;
  `max_players` (default 100): past it, `Busy` and close.
- **Either order with 2638:** if 2638 is done, `run_world` calls its
  `CountryGate` on `/play` as `run` does, and a refused connection gets
  `Refused(Region)` on the world wire before the close; if not, nothing
  to do here (2638 then adds the check and the message to `run_world`).
- **Tests:** over real sockets on 127.0.0.1 with 2634's `FakeProvider`
  and 2631's `Tag` world: sign in, play, chat, be banned, delete.

**Out (do not do):**
- Files: the snapshot, the journal, the backup (2637).
- Delve's binary and rules (3606, 3603).
- A panic in one room's rules on the room server, which closes that room
  alone (2655 does it).
- Several worlds in one process, zones, handing players between servers
  (1150, parked).
- An operator web page: the command is local only.

**Estimated size:** about 1,300 lines (code 650, tests 500, docs 150).

**Split:** past 1,000 lines, split off the operator's command (the
socket, the client, its commands and tests) into a new ticket that 3609
then also waits for.

## Implementation steps

1. Read `crates/server` (2616, 2634) whole.
2. Factor what `run` and `run_world` share (the listener, the
   connection tasks, the loop's timing, the guard) so neither copies the
   other; keep `run`'s behaviour and its tests unchanged.
3. `run_world`: sign-in gating, join and leave, the clock, sending.
4. Chat beside the world.
5. Deleting an account; replaced connections.
6. The operator's socket and client.
7. `/stats`, the limits, the docs.

## Acceptance criteria

- [ ] An unsigned connection that sends a world command is closed.
- [ ] Two signed-in test clients see each other in `Tag`'s view, chat
      on `Near` and `World`, and a whisper reaches only its target.
- [ ] A second connection of the same account replaces the first.
- [ ] `operator ban` closes the banned player's connection, and refuses
      both their `Resume` and a new sign-in through `FakeProvider` until
      `unban`, after an `operator delete` too; `operator delete` of an
      account that isn't banned removes its player, lists and account.
- [ ] A `Tag` world whose rules panic on one command ends `run_world`, and
      nothing is saved after the panic.
- [ ] `DeleteAccount` from the client does the same, then closes.
- [ ] `run`'s tests (2616) pass unchanged.
- [ ] No log line holds a chat line, a token or an address.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `crates/server/tests/world.rs` (each case above, over
  sockets).
- Integration: a `Tag` world whose rules panic on one command ends
  `run_world` without saving after the panic.
- Unit: the operator's command parsing and its answers.

## Completion notes
