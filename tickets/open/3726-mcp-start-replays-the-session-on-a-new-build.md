---
id: "3726"
title: "MCP `start` with `replay: true` rebuilds the game and plays the session's steps again on the new build, saying where it first differs"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2357", "3414", "3724"]
nick_input: none
completed:
---

# 3726 — MCP `start` replays the session on a new build

## Context

[ADR-0177](../../docs/adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md)
makes code reload a rebuild that replays the session to the same moment,
playing on past the first difference (2905,
`docs/research/2905-code-reload.md`, *The MCP session*). 3724 builds it
for the desktop's window.

An agent's loop is: start a session, step it, change the game's code,
look again. The MCP server (ADR-0031) launches the game's tool program
with cargo at `start`, and every session tool talks to that program until
the next `start`. Two open tickets bring the pieces:

- **3414** records a fingerprint of the game's code at `start` and marks
  a later answer `stale: true`, with a limit naming the changed files and
  telling the agent to call `start` again. Its Out leaves rebuilding and
  replaying to 2905's option 1, which is this ticket.
- **2357** makes the host keep the steps the session ran, in order, in
  `Live` (`crates/cli/src/mcp/host.rs`): each `step`'s script and idle
  frames, as a tree of branches, for `seek`, and `steps { branch }`
  answers a branch's steps as one `Script`.

Calling `start` again today starts over: the agent steps back to where it
was by hand, and can't tell where the new code first played differently.

## Nick input

None.

## Scope

**In:**
- **`start`'s input gains `replay: bool`** (false by default; its
  schema `session.start.input.json`, a line in
  `crates/cli/schemas/versions.json`). With `replay: true` and a session
  running:
  1. the server asks the running host for what it played: the session's
     start (its options or its record, `Live::start` and
     `Live::session`), where the session is now (for a session from a
     record that a `seek` put inside the record, the record's frame, with
     no step after it), and the steps of the branch the session is on,
     from its start to the step the last answer ended on (after a `seek`,
     the branch may keep steps past that point: they aren't replayed),
     with
     each step's frames and the hash of every frame it played (`App`'s
     frame hash, `App::hash_frames`, which 2518's records use; a new
     answer of the host, which keeps them beside each step it keeps for
     2357). A step can change the scene and change it back, so its end
     alone would hide a difference. With 3414's disk layer, it also takes
     the files the session started on and, for each step, the changed
     files it applied before that step (path and bytes; 3414 keeps each
     file's last loaded bytes), so the replay sees the data each step
     saw. The server keeps what it got until a replay succeeds;
  2. it builds the game's tool program again *before* it stops that host
     (the running host is moved aside, ADR-0115, so cargo can relink). A
     build that fails answers as `start`'s failed build does, and the old
     session runs on, untouched. A good build: it stops the old host and
     starts the new one with the same start, as `start` does. A new host
     that fails to start answers its error, and the server still holds
     the start and the steps, so a later `start` with `replay: true`
     replays them on the next good build. From the capture to the
     replay's answer, every other session call is refused as during
     `start`'s build (`codes::NO_SESSION`, "`start` is replaying …; call
     this again once the task completed"), so no step runs on the old
     host after its capture, and the replay restores the captured moment.
     A failed build ends the refusal, and the old session answers again;
  3. it plays the same steps in order on the new build, all of them, and
     compares every frame's hash with the old one's;
  4. it answers as `start` does after those steps, plus `replayed`: the
     `steps` and `frames` played, and `first_difference`, the first frame
     whose hash differs (its frame number, both hashes, and the step it
     is in, or `null` for a frame of the starting record), or `null`. A difference never fails the answer
     (ADR-0177 §2).
- With `replay: true` and no session running, `start` starts as without
  it, with a limit saying there was nothing to replay. `replay` with
  `link` (a session over the live link) is refused with `SH0001`, as
  `reset` is there.
- **The stale limit says it.** 3414's limit ("call `start` again") names
  `start` with `replay: true`.
- The new host starts on the captured files, not the disk's, and the
  captured changes are applied before their steps; the first `step`
  after the replay then scans the disk as 3414's does, so the data
  changed since reaches the game there, listed in its `reloads`.
- A session started from a record (2519's `session`) replays its record
  first with `Check::PlayOn` (3724), to the record's frame the session
  was on (its end, unless a `seek` put it inside), then the steps; the record's first
  difference, if it has one, comes before any step's in
  `first_difference`.
- The server's `run` (3467) rises as after a `start`, and the host's
  cursors start fresh, so the next `"new"` answer carries the whole
  scene.
- **Docs:** `docs/contract.md`, *The MCP server*'s table (`start`'s
  `replay`) and a paragraph on what it answers;
  `site/content/learn/book/tools-for-agents.md` says it in a sentence.

**Out (do not do):**
- the desktop's window: 3724; the web: 3725;
- replaying the session's other branches: only the one it is on;
- a rebuild started by the server on its own when it finds the build
  stale: the agent asks, with `replay: true`.

**Estimated size:** about 900 lines (code 350, tests 400, docs and
schemas 150).

## Implementation steps

1. Read ADR-0177, 3414's fingerprint and stale limit, 2357's kept steps
   in `Live` and its `steps`, `crates/cli/src/mcp/server.rs` (`start`,
   `answer_of`) and `host.rs` (`start`, `step`).
2. The host's new answer: the start, the branch's steps, each with its
   end frame and hash.
3. `replay` in `start`'s input; the server's sequence; the `replayed`
   answer.
4. The record's replay with `Check::PlayOn` for a session from a record.
5. Schemas, `versions.json`, `docs/contract.md`, the book's sentence.

## Acceptance criteria

- [ ] An MCP session test (`crates/cli/src/mcp/tests.rs`, the `InProcess`
      host, two builds faked by two `GameTools` that differ in one rule):
      `start`, three `step`s, then `start` with `replay: true` on the
      second build plays the three steps and answers `replayed` with the
      first step that differs; on the same build it answers
      `first_difference: null` and the scene the third step answered.
- [ ] A step whose scene changes on one frame and changes back on the
      next, on a build that doesn't change it: `first_difference` names
      that frame and its step, though the step's end is the same.
- [ ] A rebuild that fails to compile leaves the old session running and
      answering; one whose new host fails to start answers its error; in
      both, a later `start` with `replay: true` on a fixed build replays
      the captured steps.
- [ ] After a `seek` back to an earlier step's end, `replay: true` replays
      the steps to that step only, and answers its scene.
- [ ] A session from a 1,000-frame record, `seek` to frame 300: `replay:
      true` replays the record to frame 300 only, and answers frame 300's
      scene.
- [ ] A session that steps, then has a data file changed (3414's reload),
      then steps again: `replay: true` on the same build replays with the
      file as it was for the first step and changed for the second, and
      answers `first_difference: null`.
- [ ] A session from a record that differs at a frame of the record, with
      steps after it that don't: `first_difference` names that frame,
      with `step: null`.
- [ ] A `step` sent while `start` with `replay: true` builds is refused
      with `NO_SESSION`, and the replay answers the captured moment.
- [ ] `replay: true` with no session running starts as without it, with
      the limit.
- [ ] `replay: true` over the link is `SH0001`.
- [ ] 3414's stale limit names `start` with `replay: true`.
- [ ] The schemas have their line in `versions.json`, and
      `contract::VERSION` rose only for a break (`cargo xtask contract`
      passes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the host's answer of its steps and hashes; `start`'s input with
  and without `replay`.
- Snapshot / integration: the MCP session tests above; the schema
  snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
