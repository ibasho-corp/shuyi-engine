---
id: "4919"
title: "A new moving game can come with online rooms for up to eight, its server and quick play ready"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2790", "3628"]
nick_input: none
completed:
---

# 4919 — A new moving game can come with online rooms for up to eight, its server and quick play ready

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

On the streams behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md), playing with others was asked for within
minutes of the first play, and six of the evening's games were meant for it.
Trails gets it in 0.2.0 (2653, 2790, 2618), by work of its own. A new game
would start that work again.

## Nick input

`None.`

## Scope

**In:**
- `shuyi add online` for a game with a `TickSim`, and `--set online=yes` for the
  arena start: the server program over `shuyi-server`, *Play online* on the
  title, computer players in the empty seats, and the wait when a server is
  full or gone.
- The steps to run it on the developer's own machine or account.

**Out (do not do):**
- More than eight seats, or a shared world (0.4.0).
- Running a server for anyone: it costs Nick nothing, and the book says what it
  costs the developer before they start one.
- Accounts, lobbies, invite codes (1141, 1145).

**Estimated size:** about 1,000 lines (code 550, tests 300, docs 150). **Split:** past 1,000, step 3 goes to a new ticket.

## Implementation steps

1. Move what 2790 wrote for Trails and any game needs into `shuyi-net` and the template part. Trails then uses the same code.
2. `crates/cli/src/contract/add/online.rs`, modelled on `add/rules.rs`: never overwrites, and a second run says nothing changed.
3. `shuyi web --serve` starts the local server beside the page, so two tabs play each other.
4. `skills/shuyi-net/SKILL.md`: from one command to two tabs.
5. CI: the arena start with `online=yes`, its server and two headless clients for 60 s.

## Acceptance criteria

- [ ] From the arena start, one command and no edited line: two tabs play in one room.
- [ ] Closing the server leaves each client on the title with a line that says so, and a game alone still works.
- [ ] The two clients' states are equal after 60 s, with 5 % of packets lost.
- [ ] `add online` on an edited game changes none of its rules.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `add online` twice, and over an edited title.
- Integration: the CI step of two clients.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
