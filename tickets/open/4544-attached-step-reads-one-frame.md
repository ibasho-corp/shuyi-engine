---
id: "4544"
title: "An attached step, scene and picture each describe one frame of the build, and a long script or load no longer ends the session"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/attach.rs", "crates/cli/src/mcp/attached.rs", "crates/platform/src/link.rs", "crates/platform/src/script.rs", "crates/platform/src/capture.rs"]
---

# 4544 — An attached answer describes one frame

## Context

Found by the audit of 2026-12-22, by reading the code (three auditors); not
seen on a running build. Two faults of one function, `attach::played`
(`crates/cli/src/contract/attach.rs`), which `attach` and the MCP session
over the link both use.

**The answer is put together from several frames.** `played` sends `Status`,
`Play`, `Status`, `Frame` and `Log`, each after it has read the last
answer. The build reads its socket before each frame (`LinkEnd::before_frame`,
`crates/app/src/link.rs`), so each request is answered on a later frame. A
play that ends on frame N is answered with the status of N, the frame's text
of about N+1 and the log of about N+2. In a game that steps in time, or when
a screen closes in between, `top_screen` and `frames` don't belong to the
text beside them. `Attached::frame_png` reads the log, the status and then
the picture, the same way.

The server can already do better. Requests that arrive behind a play wait
and are all answered in the frame the play ends on (`Server::after_frame`,
`crates/platform/src/link.rs`), a screenshot among them.

**A healthy build is given up.** `played` counts 2 frames for each step that
isn't a wait. But one `Keys` or `Pad` step holds many tokens, and the script
plays 2 frames for each (`key_frames`, `pad_frames`). 301 keys in one step
take 602 frames, 10.03 s at 60 a second, and the client waits 10 s
(`ANSWER`). At 30 frames a second 150 keys are enough. The client then
answers "the build didn't answer in 10 s" (`LINK_LOST`), and
`Attached::call` ends the session while the build plays on. A load of over
10 s does the same: `Server::input` answers nothing while the game loads,
and a load at once blocks the build's whole loop, the hello included.

No earlier ticket fixed either; 2521 and 2560 wrote the code.

## Nick input

None.

## Scope

**In:**
- **`Connection::ask_all(&[Request], wait)`**: writes every line with one
  `write_all`, then reads the answers in order. The first is waited for at
  most `wait`, each later one `ANSWER`. All are read even when one is an
  `Error`, so the link stays in step.
- **`played` sends one batch:** `Play` if there are steps, then `Status`,
  `Frame`, `Log`, and `Screenshot` when the caller wants the picture
  (`attach --screenshot`). The status before the play goes. An `Error` to
  the play with a status of `Phase::Failed` is today's "the steps weren't
  played" limit; any other `Error` is `WRONG_ARGUMENTS`, as now.
- **`frame_png` over the link** sends `Screenshot`, `Status`, `Log`. For
  that, `Server::after_frame`, when it is busy with a screenshot, answers
  the requests waiting behind it from the same frame and keeps those answers
  for the next call, so they are sent after the picture. No signature and
  no line of the wire changes, so `link::VERSION` stays.
- **One count of a step's frames:** `script::frames_of(step: &Step) -> u32`
  (public, an exhaustive `match`): 2 for each token of `Keys` and `Pad`, 2
  for `Act`, `wait_frames` for `Wait`, 0 for the steps the Harness plays
  itself. `capture::input_frames` uses it and keeps its refusals.
- **The time budget:** the hello and the first status wait at most 60 s, and
  a play 60 s plus its frames at 10 a second. A build that dies closes the
  connection, so this only delays the report of one that hangs. `ANSWER`
  stays for every other request. The waits are a value of `Connection`, so a
  test sets short ones.
- **Either order with 3474:** if 3474 is done, its scene, events and sounds
  requests join the batch; if not, 3474 adds them to it.
- **Either order with 4508:** if 4508 is done, the picture of an attached
  `step` is the batch's `Screenshot`; if not, 4508 uses it.
- `docs/contract.md` (*Attaching to a running build*): an answer describes
  one frame. Over the web bridge a read with no play may still span two,
  since each line is a message of its own: say so.

**Out (do not do):**
- `perf` reads and `--perf-follow`, which have their own cursors.
- Steps lost while the window has no focus (4607 does it).
- The list of steps the link refuses (2556 does it).
- Polling while a build is suspended: no window backend suspends.

**Estimated size:** about 650 lines (code 250, tests 330, docs 70).

## Implementation steps

1. Write the failing test first: a test host in `attach/tests.rs` whose
   screen draws the frame's number, and a play. Compare `status.frames` with
   the number in the text.
2. `frames_of`, used in `capture.rs`.
3. `ask_all` and `played`; then `attach`'s screenshot.
4. The server's change for what waits behind a screenshot, and `frame_png`.
5. The budgets, and the docs.

## Acceptance criteria

- [ ] On a host whose frame shows its number, a `step`, a `scene` and an
      `attach --screenshot` each answer a text, a status and a log of the
      same frame, 100 times out of 100.
- [ ] `frame_png` over the link answers `frames` and `top_screen` of the
      frame in the picture.
- [ ] A step of 400 keys on a host slower than the old budget is played and
      the session goes on.
- [ ] A host that loads for longer than `ANSWER` answers the play, with the
      limit that the steps waited.
- [ ] A step refused in the middle of a batch leaves the next call's answers
      in order.
- [ ] A failed load answers as today.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- **Guard, one frame:** the test of the numbered frames, over every
  attached tool that answers a state.
- **Guard, the budget:** a property test that the sum of `frames_of` over any
  script equals the frames `script::frames` plans, so a new step kind can't
  be miscounted.
- Unit: the server with a status and a log behind a screenshot.

## Completion notes
