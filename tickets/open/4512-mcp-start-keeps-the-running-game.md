---
id: "4512"
title: "MCP `start` keeps the running game until the new one answers, so a compile error or a wrong argument loses no session"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp/server.rs", "crates/cli/src/mcp/server/tests.rs", "docs/contract.md"]
---

# 4512 — MCP `start` keeps the running game until the new one answers

## Context

Found by the audit of 2026-12-22, by reading the code (three auditors, each
on their own).

An agent's loop is `start`, `step`, edit the code, `start` again. The
second `start` stops the old game before it knows whether there will be a
new one. `start_prepared` (`crates/cli/src/mcp/server.rs:1857`) does, in
this order:

1. cancels a `start` still building (1869);
2. takes `self.game` and sends it `stop` (1875);
3. drops an attached build (1890);
4. refuses `link` given with start options (1893);
5. finds the project (1909) and checks that it has a `game` (1913);
6. launches `cargo run … mcp-host` (1920).

`finish` (1724) keeps the new host only when it answered `ok` or with a
result. So each of these leaves no session, though the old game was
healthy: an edit that doesn't compile (`SH3005`), a mistyped `project`,
`link` with start options, a start option the game refuses. The next
`scene` answers `SH0002`, "no game is running". The agent must fix the
code, start, and play its way back.

`end_session_elsewhere` (1638) does the same to a session that runs in
another workspace's server. It is called before the new `start` has
answered, at 1140, 1176, 1533, 1542 and 1620.

Nothing needs the early stop. On Windows a running host moves its program
aside, so cargo can relink while it runs (`crates/cli/src/mcp/aside.rs`,
ADR-0115). `docs/contract.md` states no rule that asks for it. 3726 keeps
the old session through a failed build, but only for `replay: true`.

No earlier ticket fixed this. 2599 (done) fixed a `start` that failed on
Windows, not what a failed `start` costs.

**Either order with 3726:** if 3726 is done, plain `start` takes the order
it wrote for `replay: true`, and both go through one function; if not,
nothing to do (3726 reuses this ticket's order).

## Nick input

None.

## Scope

**In:**
- **Check first.** `start_prepared` parses its input, refuses bad
  arguments, finds the project and checks its `game` before it touches
  anything that runs. Then it cancels an older `start` that is still
  building (that one holds cargo's lock on the target folder), and
  launches the new host.
- **Replace on success.** The old host, or the attached build, stays in
  the server while the new one builds. `finish` stops it when it keeps the
  new host, and adds today's limit ("the game that was running was stopped
  on frame N").
- **On failure the old game stays.** The failed answer gets a limit such
  as "the game started before still runs, on its old build, at frame N".
  Its `run` number doesn't change, so an `expect` the agent holds stays
  good.
- **`link` too.** A new link that can't be reached leaves the session as
  it was. When the new link is the address already attached, drop the old
  one first if the link's server takes one client at a time (read
  `shuyi-platform`'s link server to find out).
- **A cancelled `start`** (the client cancels its task or its call) leaves
  the old game too.
- **While the new build runs**, session calls are refused as today
  (`SH0002`, "`start` is building it"). `in_session_answer` (2027) must
  now ask that question first: `self.game` is no longer empty then. The
  text stops saying "no game is running yet" when one is.
- **Another workspace's server.** Split `end_session_elsewhere`: the part
  that cancels a building `start` stays early, and the part that stops a
  game runs after the new `start` was kept (`kept_a_game`). All five call
  sites follow. `session_at` changes only then.
- A `Behaviour:` line: a failed `start` no longer ends the session.

**Out (do not do):**
- Replaying the session on the new build: 3726.
- Building before `start` is called: 4586.
- Answering session calls from the old game while the new one builds.
- The engine moving under the server (`restart_to`, 1584): the old host
  speaks another contract, so it is stopped as today, and the answer says
  so.

## Implementation steps

1. Read `start_prepared`, `finish`, `new_task`, `away_task`,
   `forwarded_tool`, `completed`, `cancel`, `supersede` and
   `in_session_answer` in `server.rs`.
2. Write the failing tests below first, with the fake `Launch` the server's
   tests already use.
3. Reorder `start_prepared`. Move the stop of the old host into a function
   `replace_game(&mut self, new) -> Option<String>` that `finish` calls and
   that returns the limit.
4. `in_session_answer`: look for a working `start` task before `moved` and
   before `self.attached`.
5. Split `end_session_elsewhere`, then walk its five callers.
6. `tests.rs:212` pins the limit's place (`limits[0]`). Keep it first.
7. `docs/contract.md`, *The MCP server*: what a failed `start` leaves, in
   two sentences beside the lines that say to call `start` again.

## Acceptance criteria

- [ ] With a game running at frame 4, each of these answers its error and
      then `scene` answers the old game at frame 4 with the same `run`: a
      launch that fails, a host that stops before it answers, a `project`
      that isn't there, a project with no `game`, and `link` with start
      options.
- [ ] After a good `start`, exactly one host is left and the old one got
      one `stop` (the fake counts both), after the new one answered.
- [ ] A `step` sent while the new build runs is refused with `SH0002`, and
      plays nothing in the old game.
- [ ] A `start` cancelled while it builds leaves the old game answering.
- [ ] The same holds for a session in another workspace's server: a failed
      `start` in this one leaves it answering.
- [ ] **Guard:** one table test lists every way a `start` can fail and
      checks that the old game still answers after each, so a new early
      return that loses the session fails it.
- [ ] On Windows, `start` after an edit relinks while the old host runs
      (checked by hand on a `shuyi new` grid game, or by CI's `templates`
      job; the notes say which).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/cli/src/mcp/server/tests.rs`): the table above; the order
  of `stop` and the new answer; a building `start` replaced by another.
- Integration: a forwarded server's session kept through a failed `start`
  (the existing forward tests' fakes).

## Completion notes

*(Filled in by the session that completes the ticket.)*
