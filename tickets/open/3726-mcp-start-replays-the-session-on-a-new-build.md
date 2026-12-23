---
id: "3726"
title: "MCP `start` with `replay: true` rebuilds the game and plays the steps of a session started from options again on the new build, saying where it first differs"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3726 — MCP `start` replays the session on a new build

## Context

[ADR-0177](../../docs/adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md)
makes code reload a rebuild that replays the session to the same moment,
playing on past the first difference (2905,
`docs/research/2905-code-reload.md`, *The MCP session*).

An agent's loop is: start a session, step it, change the game's code,
look again. The MCP server (ADR-0031) launches the game's tool program
with cargo at `start`, and every session tool talks to that program until
the next `start`. Calling `start` again starts over: the agent sends its
steps again, and can't tell where the new code first played differently.

It can join its scripts into one `step` today. What it can't get back
that way is a step that ran `until` a condition, the frames a filmstrip
ran, and the first frame that differs.

A session started from options needs little that isn't there. `reset`
already starts the game again from `Live::start`
(`crates/cli/src/mcp/host.rs`), and `App::hash_frames` hashes each frame.
What is missing is a list of what the session played. Three things that
move the game are easy to leave out of it:

- a `step` with `until` runs a number of frames that depends on the scene
  (`run_until`), so on changed rules the condition could stop elsewhere;
- `frame_png` with `every` and `count` idles the live session between its
  pictures (`frame_png_of`);
- a `step` that stops part way has played the steps before the one that
  can't play.

Amended 2026-12-22 (audit): narrowed to sessions started from options, so
it has no blocker; the kept steps count `until`, filmstrip and stopped
steps' frames.

## Nick input

None.

## Scope

**In:**
- **The trail.** `Live` keeps, in order, one entry for each call that
  moved the game or changed it with no frame:
  - the script played, and whether it stopped part way;
  - the number of frames run after it: `step`'s idle frames, the frames
    `until` ran (the number, never the condition), and `frame_png`'s
    `every * (count - 1)`;
  - the hash of every frame it played. A step can change the scene and
    change it back, so its end alone would hide a difference.
  A script's `debug` steps, which play no frame, stay in it.
- **The hashes.** `Session` gains two provided methods, and `Headless`
  implements them:
  - one turns the frames' hashes on alone. `set_long` won't do: it also
    turns the Harness's logs off, which the session's answers read;
  - one plays a script as `play` does and calls back after each new
    frame. `play` has no such hook, and `frame_hash` gives the last
    frame's only; `play_painting` does this already over
    `Script::try_play_each`.
  A session with neither (a game's own `Session`) replays, with a limit
  saying its frames weren't compared.
- **`start`'s input gains `replay: bool`** (false by default; its schema
  `session.start.input.json`, a line in
  `crates/cli/schemas/versions.json`). With `replay: true` and a session
  running:
  1. the server asks the running host for its start and its trail (a new
     request of the host), and keeps them until a replay succeeds, since
     that process ends;
  2. it builds the game's tool program again *before* it stops that host
     (the running host is moved aside, ADR-0115, so cargo can relink). A
     build that fails answers as `start`'s failed build does, and the old
     session runs on, untouched. A good build: it stops the old host and
     starts the new one with the same start. A new host that fails to
     start answers its error, and a later `start` with `replay: true`
     replays what the server kept on the next good build. From the
     capture to the replay's answer, every other session call is refused
     as during `start`'s build (`codes::NO_SESSION`, "`start` is
     replaying …; call this again once the task completed"). A failed
     build ends the refusal;
  3. it plays every entry in order on the new build and compares every
     frame's hash with the old one's. An entry that plays another number
     of frames than it did (a stop that moved) differs at the first frame
     one of them lacks;
  4. it answers as `start` does after those steps, plus `replayed`: the
     `steps` and `frames` played, and `first_difference` (the frame
     number, both hashes and the step it is in), or `null`. A difference
     never fails the answer (ADR-0177 §2).
- **What the replay can't promise is in `limits`:** the new build reads
  the game's data files as they are now (and a script's dropped files
  too), so a first difference may come from a changed file, not from the
  code.
- With `replay: true` and no session running, `start` starts as without
  it, with a limit saying there was nothing to replay. `replay` with
  `link` (a session over the live link) is refused with `SH0001`, as
  `reset` is there.
- On a session started from a record (`session`), `replay: true` is
  refused with `SH0001` before any build, and the session runs on.
- The server's `run` (3467) rises as after a `start`, and the host's
  cursors start fresh, so the next `"new"` answer carries the whole
  scene.
- **Either order with 2357:** if 2357 is done, `Live` already keeps the
  session's steps for `seek`: extend that list with what the trail needs
  and write no second one, and replay the branch the session is on, to
  the step it stands on; if not, write the trail, and 2357 builds `seek`
  on it.
- **Either order with 4512:** if 4512 is done, `replay: true` uses the
  order plain `start` has (check, build, then replace the old host in
  `finish`) and writes no second one; if not, write that order here, and
  4512 gives it to plain `start`.
- **Either order with 3414:** if 3414 is done, the trail also keeps the
  files the session started on and, for each step, the changed files it
  applied (path and bytes), the replay applies them at the same steps,
  and the stale limit names `start` with `replay: true`; if not, nothing
  to do beyond the limit above, and 3414 adds all three.
- **ADR-0177 §5** says "after 3414 and 2357": a one-line amendment says
  that the session from options comes first, on the host's own start and
  step, which is no second replay (the `write-adr` skill).
- **Docs:** `docs/contract.md`, *The MCP server*'s table (`start`'s
  `replay`) and a paragraph on what it answers;
  `site/content/learn/book/tools-for-agents.md` says it in a sentence.

**Out (do not do):**
- a session started from a record: it needs a replay that plays on past a
  difference in the record (`Check::PlayOn`, 3724 does it). Step 6 writes
  its ticket;
- the desktop's window: 3724; the web: 3725;
- replaying the session's other branches: only the one it is on;
- a rebuild started by the server on its own when it finds the build
  stale: the agent asks, with `replay: true`.

**Estimated size:** about 800 lines (code 330, tests 350, docs and
schemas 120).

## Implementation steps

1. Read ADR-0177, `crates/cli/src/mcp/server.rs` (`start`, `answer_of`),
   `host.rs` (`start`, `step`, `run_until`, `frame_png_of`) and
   `crates/cli/src/contract/session.rs` (`Session`, `Headless`).
2. The two `Session` methods. Time a long `step` with the hashes on and
   off, and write both numbers in the notes: they are on in every session.
3. The trail in `Live`, and the host's answer of its start and trail.
4. `replay` in `start`'s input; the server's sequence; the `replayed`
   answer and its limits.
5. Schemas, `versions.json`, `docs/contract.md`, the book's sentence, the
   ADR's amendment.
6. Write the ticket for a session from a record (the `write-ticket`
   skill), blocked by 3724: its record replayed first, then its steps,
   and after a `seek` into the record only up to that frame.

## Acceptance criteria

- [ ] An MCP session test (`crates/cli/src/mcp/tests.rs`, the `InProcess`
      host, two builds faked by two `GameTools` that differ in one rule):
      `start`, three `step`s, then `start` with `replay: true` on the
      second build plays the three steps and answers `replayed` with the
      first step that differs; on the same build it answers
      `first_difference: null` and the scene the third step answered.
- [ ] A step with `until`, a `frame_png` with `every` and `count`, a step
      that stops part way, then a plain step: replayed on the same build,
      the frame count is the same and `first_difference` is `null`.
- [ ] On a build where the `until`'s condition is met earlier, the replay
      still runs the recorded number of frames.
- [ ] A step whose scene changes on one frame and changes back on the
      next, on a build that doesn't change it: `first_difference` names
      that frame and its step, though the step's end is the same.
- [ ] The session's `events`, `sounds` and log answers are the same with
      the hashes on as before this ticket.
- [ ] A rebuild that fails to compile leaves the old session running and
      answering; one whose new host fails to start answers its error; in
      both, a later `start` with `replay: true` on a fixed build replays
      the captured steps.
- [ ] A `step` sent while `start` with `replay: true` builds is refused
      with `NO_SESSION`, and the replay answers the captured moment.
- [ ] `replay: true` with no session running starts as without it, with
      the limit. Over the link it is `SH0001`. On a session from a record
      it is refused, and the session still answers.
- [ ] The schemas have their line in `versions.json`, and
      `contract::VERSION` rose only for a break (`cargo xtask contract`
      passes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the trail after each kind of call; `start`'s input with and
  without `replay`; the two `Session` methods on `Headless`.
- Snapshot / integration: the MCP session tests above; the schema
  snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
