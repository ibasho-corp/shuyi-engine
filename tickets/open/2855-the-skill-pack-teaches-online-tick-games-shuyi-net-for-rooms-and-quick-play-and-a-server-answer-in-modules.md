---
id: "2855"
title: "The skill pack teaches online tick games: shuyi-net rewritten for rooms and quick play, with a worked example"
type: feature
milestone: "Engine: networking"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2789", "2787", "2653"]
nick_input: none
completed:
---

# 2855 — The skill pack teaches online tick games

Unparked by Nick's decision of 2026-11-25 (`docs/decisions.md`): the
next example game, trails, is played online, in rooms a server keeps,
with bots in the empty seats.

## Context

The engine has online play for tick games since 2612–2617 (done), and
trails' server uses it (2789, done). Each of those code tickets left its
`Skills:` line to this ticket. An agent making a game reads the skill pack
(`skills/`, ADR-0043), and today the pack teaches lockstep alone and only
points at the rooms' docs.

What is there today:

- **`skills/shuyi-net/SKILL.md`**: **From 1140 (done):** it teaches
  lockstep for turn games (`LockstepSession`, its handshake, a desync, a
  peer that comes back, and commit-reveal), and its `metadata.waits_for`
  is `"2529 1145"`. It has no `example.ron`: its `## Worked example`
  section says it waits. This ticket adds rooms and quick play beside
  lockstep, and `Transport` and `MemoryNetwork`, which it names but
  doesn't teach.
  **From 3791 (done):** its description opens with `Use when`, within
  350 characters, which `check-skills` holds for the engine's pack; and a
  stopgap paragraph after the lockstep intro names `Room`, `RoomClient`,
  the `Director`, `crates/server` and the Trails example
  (`examples/trails`). This ticket's rewrite replaces that paragraph with
  the guidance, and keeps the description's form.
- **`cargo shuyi check-skills skills --tickets tickets/open`** fails a
  `waits_for` id that is no open ticket (`crates/cli/src/skills.rs`,
  check 5).
- **The worked examples** (`skills/<skill>/example.ron`, run by
  `crates/xtask/src/skills.rs` in CI's `skills` job, and by
  `cargo xtask skill-examples <skill>`) run on a game fresh from
  `shuyi new`. A real-time game comes from `--template arcade`, the
  template part 2787 adds. So this ticket is blocked by 2787 too.
- **`docs/modules.ron`**, concern `online` ("How do players play
  online?"), has the `server` answer already (2613 added it, `planned`:
  "a game server: rooms, bots in empty seats, quick play"), and
  `docs/modules.md` has rows for `shuyi-net` and `shuyi-server`. Only
  `docs/guides/README.md` line 23 still says "None, or lockstep, rollback
  or a referee server."
- **What is open, not parked:** the relay (1141), LAN play (1143),
  sessions and lobbies (1145), the referee (1146) and rollback (1147,
  2604) are `status: todo` since D-2026-11-28.28; only accounts and
  ratings (1148) are parked. The skill still calls the relay, LAN play and
  the referee parked.
- **The game** (`ibasho-corp/visions-of-shuyi`, pinned at engine revision
  `b69585eee640ba3ba4963bc62ca5f6ec3db189d7`) copies the skill pack at
  its pin (game ADR-0097). `gh search code --repo ibasho-corp/visions-of-shuyi
  'shuyi-net'` finds only that copy (`.claude/skills/shuyi-net/SKILL.md`,
  `.agents/skills/shuyi-net/SKILL.md`) and the tickets about copying it.
  The game gets the new text at its next pin bump, and nothing in it
  must change.

Amended 2026-12-22 (audit): hosting a server moves to 2856, 2653's client
is a blocker, unparked work is no longer called parked, and the catalog's
statuses are left to 3797.

## Nick input

None.

## Scope

**In:**

- **From 2612 (done):** the skill teaches that a step holds up to eight
  seats (`shuyi_core::tick::MAX_SEATS`), and the byte form of a step's
  input (`SeatInput::encode` and `decode`, `TickInput::encode` and
  `decode`, `TooManyActions`, in `crates/core/src/tick/bytes.rs`): 2612
  left both to it.
- **Rewrite `skills/shuyi-net/SKILL.md`** for what exists, and set its
  `version` to `"2.0"`. Its description names online play for real-time
  games through rooms and quick play. It teaches, with the names that
  landed in 2613–2617 and 2789:
  - when to use it: a tick game (`TickSim`) played online with others,
    with bots in empty seats; and when not to (a turn game, which uses
    lockstep, below; local play, `shuyi-stage-arcade` or
    `shuyi-stage-grid`);
  - the model in a paragraph: the server decides, and broadcasts each
    step's inputs; clients step the same rules (ADR-0155);
  - the steps: `impl RoomGame` beside the game's `TickSim`, with the bot
    hook kept pure in the rules (no floats, a seeded `SimRng`); a server
    binary behind a `server` feature calling `shuyi_server::run`; the
    client's `net` feature and its connection screen; the director's
    config (rooms, warm rooms, seats);
  - joining from the client with 2653's type (done:
    `shuyi_net::room::RoomSession`, stepped by `shuyi_ui::tick::InputSteps`),
    and drawing its states;
  - the client transports behind `net`, and the bytes each adds to a
    shipped game, copied from 2617's and 1142's completion notes;
  - testing over `MemoryNetwork` with seeded faults, and finding a
    desync from a hash check;
  - the rules a game keeps: no floats in the rules, never a key named,
    no chat, names or accounts without Nick (moderation duties,
    ADR-0006), and the server logs no addresses;
  - lockstep's sections as 1140 left them, with "parked" taken out of
    them, and rollback and the referee as short "not built yet" notes,
    each with its ticket.
- **`metadata.waits_for`** lists only the still-open ids the skill
  names as not built yet (1145, 1146, 1147 and 2529, as many as are open
  when this lands), so `check-skills` passes.
- **`skills/shuyi-net/example.ron`**, its worked example, on
  `template: "arcade"`: it turns on the `shuyi` front door's `net`
  feature, writes a small `RoomGame` and bot for the template's rules
  (files under `skills/shuyi-net/example/`), writes a test that runs a
  room with two clients of 2653's type over `MemoryNetwork`, drops one
  and checks a bot takes its seat, then runs `cargo test`, `cargo fmt --all --check`
  and `cargo clippy --workspace --all-targets -- -D warnings`, as the
  other examples do. It never opens a socket.
- **Cross-links**: one line each from `skills/shuyi-stage-grid`,
  `skills/shuyi-stage-arcade` (2787), `skills/shuyi-test` (testing a
  room over `MemoryNetwork`) and `skills/shuyi-ship` (shipping the
  server binary and a client with `net`) to `shuyi-net`. The row in
  `skills/README.md` (line 72, "online play") says rooms and quick play.
- **The guides' words:** `docs/guides/README.md`'s *Online play* line
  (line 23) says "a game server" too.
- **The docs map, `docs/README.md`**: the `26xx` row's "read first" gains
  ADR-0155.

**Out (do not do):**

- The book's chapter. 2854 writes it.
- Putting a server online: the page and the skill's *Hosting* section
  (2856 does it), from a deployment that exists by then.
- The statuses in `docs/modules.ron` and `docs/modules.md` (3797 does it).
- An online template part (2551 does it).
- The two-peer `hello-grid` worked example that 1145 and 2529 plan for
  this skill (1140 wrote lockstep's steps, not an example). When one of
  them lands, it adds its example beside this one as
  `skills/shuyi-net/example-lockstep.ron` (the runner reads every
  `example-<what>.ron`, `crates/xtask/src/skills.rs`), not in place of
  `example.ron`.
- `.claude/skills/` and `.agents/skills/`. This ticket changes the
  shipped pack in `skills/`, not this repository's own workflows, so
  `pwsh -File scripts/sync-agent-skills.ps1` has nothing to do.

**Estimated size:** about 500 lines (the skill 200, the worked example
and its files 250, the cross-links, the guides and the docs map 50).

## Implementation steps

1. Read ADR-0155, the completion notes of 2613–2617, 1142, 2621, 2653
   and 2789, and `examples/trails`. Note the names that landed and the
   byte costs of the `net` feature.
2. Rewrite `skills/shuyi-net/SKILL.md` and set `version` and
   `waits_for`.
3. Write `skills/shuyi-net/example.ron` and its files in
   `skills/shuyi-net/example/`. Run
   `cargo xtask skill-examples shuyi-net`.
4. Add the cross-links and the `skills/README.md` row.
5. Update the guides' line. Run
   `cargo xtask check-modules` and `cargo run -p shuyi-cli -- modules`.
6. Update `docs/README.md`. Run `cargo xtask check-docs`.
7. Run `cargo shuyi check-skills skills --tickets tickets/open` and the
   `run-gates` skill.

## Acceptance criteria

- [ ] `skills/shuyi-net/SKILL.md` calls nothing parked but accounts and
      ratings, if it names them; each thing it says isn't built yet names
      an open ticket; and every type, function and feature it teaches
      exists in the code.
- [ ] `cargo xtask skill-examples shuyi-net` passes, and CI's `skills`
      job runs it.
- [ ] The worked example's test shows a bot taking a dropped player's
      seat.
- [ ] `cargo shuyi check-skills skills --tickets tickets/open` passes.
- [ ] `shuyi modules` lists the `server` answer under *Online play*.
- [ ] `cargo xtask check-modules` and `cargo xtask check-docs` pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code: this is that update.
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the worked example through the skills runner (CI's
  `skills` job), with its own test of a room over `MemoryNetwork`.
- `cargo xtask check-modules`, `cargo xtask check-docs` and
  `check-skills`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
