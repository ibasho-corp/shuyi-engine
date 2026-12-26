---
id: "3467"
title: "The MCP session answers only what is new since the last answer: events, sounds and log by cursor, a run id and frame on every answer, a precondition, and a doorbell for new warnings"
type: feature
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3467 — The MCP session answers only what is new since the last answer

## Context

Nick put this ticket in the MVP on 2026-11-28 (`docs/decisions.md`,
*the analysis of other engines*): an agent pays for every call's size,
so the first strangers' agents get the cheap answers. 2005 waits for it.
The outside review's 2873 (contract.md's operations as one-line rows)
and 3427 (the MCP docs in step with the tools) are about the docs of the
same tools; this ticket is about what the tools send.

Every session `step` answers everything since `start`:
`mcp::host::step` (`crates/cli/src/mcp/host.rs`) returns
`run::run_output(game)`, the `RunOutput` of `crates/cli/src/contract/run.rs`:
the whole scene, the frame as text, every event and sound since the
start, the log's last 500 lines and the modules. `events` answers every
event since the start too, and the session's `scene` the whole log. An
agent that steps 50 times reads the first frame's events 50 times.

The field does better:

- godot-ai's `logs_read` polls by **run id and cursor**, and its write
  answers carry `diagnostics` and a "new error" doorbell.
- Vitric's `render/describe` answers a **diff since the last call**.
- ForgeAX's observations carry a **revision**, so an agent knows whether
  what it read is current; Solers refuses a change based on a **stale
  observation**.
- Shuyi's own live link has cursors already: `attach --log-since N` and
  `log_next` (2521, done), and the session's `perf` reads by `since` and
  `next` (contract.md *Perf traces*).

This ticket gives the headless session the same: answers that carry only
what is new, a run id that changes when the game starts again, the frame
as the revision, an optional precondition on the calls that play, and a
count of new warnings and errors on every answer.

The default stays as today, so no client breaks (ADR-0150): an input
field asks for the new shape. The skill pack and the server's
instructions tell agents to ask for it.

## Nick input

None.

## Scope

**In:**
- **`answer: "all" | "new"`** on the session's `step`, `scene` and
  `events` inputs (`StepInput`, `SceneInput` in `crates/cli/src/mcp.rs`;
  `events` gains an input type, `EventsInput`), `"all"` by default. With
  `"new"`:
  - `events`, `sounds`, `dropped` and the log hold only what came after
    the last answer that carried them (each kind has its own cursor in
    the host's `Live`: the number of events, sounds and log lines
    already answered), and the answer says `since` (the frame of that
    last answer);
  - `scene` is left out when its data and text are what the last answer
    with a scene carried, with `scene_unchanged: true`; otherwise
    `scene_patch`, the changes from that data as RFC 6902 operations with
    JSON values (`{"op": "replace", "path": "/hero/x", "value": 3}`;
    `add`, `remove`), and the scene's `text` only if it changed. The
    first `"new"` answer after `start` or `reset` carries the whole
    scene;
  - `frame` (the console as text) is left out when it is the last
    answer's, with `frame_unchanged: true`;
  - `modules` is left out (it doesn't change during a session; `start`
    answers it).
- **`run` and `frame` on every session answer** (the revision): `run` is
  a number that rises by one at each `start` and `reset` of the process's
  session (a `seek` of 2357 rises it too, if 2357 is done), and `frame`
  the frames run. The answers that have `frames` already keep it; `run`
  is a new field in each session answer's `result`.
- **`expect: { run, frame }`** (optional) on `step`, `frame_png` and
  `seek` (if 2357 is done): refused with a new usage code (the next
  `SH0nnn`, its row and page in `crates/cli/errors/`, "the session moved
  since you read it") when either differs from the session's, naming
  both, and nothing plays. It keeps an agent's plan from playing on a
  game that a `reset`, a second `start` or another tool call moved.
- **The doorbell:** every session answer gains `new_problems`, the count
  of the log's `warn` and `error` lines since the last answer that
  carried the log (whatever its `answer`), and `limits` gains a line
  naming the first of them when the count is over 0. An agent learns of
  a problem without reading the log.
- **The patch:** `shuyi_cli::contract::diff::json_patch(before: &Value,
  after: &Value) -> Vec<PatchOp>` (new `crates/cli/src/contract/diff.rs`):
  objects compared key by key, arrays index by index (a longer or
  shorter array adds or removes at its end), anything else replaced;
  keys escaped as RFC 6901 says (`~0`, `~1`). `PatchOp` is a closed enum
  of three variants (`tools/exhaustive.ron`, kind `closed`), serialized
  as RFC 6902 objects.
- **The docs:** `docs/contract.md` (*The MCP server*'s session table:
  the inputs, `run`, `expect`, `new_problems`), the server's
  `INSTRUCTIONS` (one line: step with `answer: "new"`), the
  `shuyi-test` and `shuyi-debug-replay` skills (the loop: `step` with
  `answer: "new"` and `expect`), and the book's *Tools for agents*.
- The schemas regenerated, their line in `versions.json`.

- **Either order with 3473** (A scene names its things and their places, and answers each thing's direction and distance from the one in focus, for games of sprites as well as grids; written 2026-11-28 from the analysis of other engines): 3473 builds beside this ticket and its scope says what it takes from here. If 3473 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3473 does its part when it lands).

**Out (do not do):**
- Changing the default to `"new"`: that changes what an answer holds, a
  break; write it in the next break's batch (ADR-0150 says to gather
  them).
- The one-off `run` and `scene`: each starts a game afresh, so there is
  no last answer.
- Over the link: `attach` has its cursors; the attached session's
  `step` gets `answer: "new"` for its log only (the link carries no
  scene or events until 3474). **Either order with 3474:** if 3474
  is done, the attached session's scene and events take `"new"` too;
  if not, nothing to do (3474 adds it).
- Frame-exact game events: 3469.
- **Either order with 2357:** if 2357 is done, `seek` (and its `try`,
  `mark`) take `expect`, a `seek` rises `run` and resets the cursors to
  the frame sought (the next `"new"` answer carries the whole scene);
  if not, nothing to do (2357 adds it, as its clause below says).

**Estimated size:** about 1,100 lines (code 450, tests 450, docs 200).

**Split:** past 1,000 lines, split off the patch (`diff.rs` and
`scene_patch`; the answer carries the whole scene when it changed) into
a ticket of its own.

## Implementation steps

1. Read `crates/cli/src/mcp/host.rs` (`Live`, `Host::call`, `step`,
   `frame_png`), `crates/cli/src/mcp.rs` (the inputs and answers),
   `crates/cli/src/contract/run.rs` (`run_output`, `scene_answer`),
   `crates/cli/src/contract/session.rs` (`Session`, `LogEntry`),
   `crates/cli/src/contract/perf.rs` (the `since`/`next` pattern) and
   ADR-0150.
2. Add the cursors, the last scene, the last frame text and `run` to
   `Live`; reset them at `start` and `reset`.
3. Add `diff.rs` with its unit tests.
4. Add `answer`, `expect`, `run` and `new_problems` to the inputs and
   answers, and the new problem code with its page.
5. Regenerate the schemas (`cargo shuyi schema --out crates/cli/schemas`),
   add the `versions.json` line, run `cargo xtask contract`.
6. Docs and skills as the Scope says (`cargo xtask docs-rules`).
7. Gates.

## Acceptance criteria

- [x] On Hello, Grid from `--stage --seed 0`, two `step`s of one move
      each with `answer: "new"`: the second answer's events are only the
      second move's, and it has no `modules` (they are empty: see the
      notes).
- [ ] ~~The second answer's `scene_patch` moves the hero by one tile.~~
      (not done: the patch is 3723's; its whole scene has the hero one
      tile on)
- [x] A `step` of no frames after a `step` answers `scene_unchanged:
      true` and `frame_unchanged: true`.
- [ ] ~~Applying each answer's `scene_patch` to the data of the first
      answer, in order, gives the data a `scene` with `answer: "all"`
      answers (a test over 20 seeded steps).~~ (not done: moved to 3723
      with the patch)
- [x] A `step` with `expect.run` from before a `reset` is refused with
      the new code and plays nothing (the next `scene` has the same
      frame).
- [x] A game that logs a warning in a step answers `new_problems: 1` and
      a limit naming it; the next answer `new_problems: 0`.
- [x] Without `answer`, every answer is byte-equal to today's but for
      the new `run` and `new_problems` fields (the snapshot tests show
      only those).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `json_patch` (equal values; a key added, removed, replaced; a
  longer and a shorter array; keys with `/` and `~`; a property test
  that applying the patch to `before` gives `after`, with `proptest` as
  the workspace uses it).
- Unit: the cursors across `start`, `reset` and a refused `expect`.
- Integration: the criteria above in `crates/cli/tests/it/mcp.rs`'s
  scripted client, on Hello, Grid.
- Snapshot: the regenerated schemas.

## Completion notes

**Done.** The headless session's `step`, `scene` and `events` take
`answer: "all" | "new"` (`"all"` by default). With `"new"` an answer
carries only what came after the last answer that carried it: each
kind has its own cursor in the host's `Live` (`Carried`,
`crates/cli/src/mcp/news.rs`; the events of frames and the game's own
apart, the sounds, the dropped plays, the log's lines with the dropped
ones counted), `since` says the frames at that last answer, the scene is
left out with `scene_unchanged` when it is the last one carried, the
frame is `""` with `frame_unchanged`, and `modules` is empty. Every
session answer but `stop`'s has `run` and `new_problems` (the log's new
warnings and errors since the last answer that carried the log, the
first named in `limits`). `step` and `frame_png` take `expect: { run,
frame }`, refused with the new `SH0009` (`session-moved`, its row and
page) naming both, nothing played. The attached session's `step` and
`scene` take `answer: "new"` for the log. Docs: `docs/contract.md`
(*What is new since the last answer*, the session table), the server's
instructions, the tools' descriptions, the `shuyi-test` and
`shuyi-debug-replay` skills, the book's *Tools for agents*. The schemas
regenerated, their line in `versions.json`; `cargo xtask contract` finds
no break, so the contract stays 62.

Checked on Hello, Grid through this session's MCP tools (`start
--stage --seed 0`, two `step`s with `answer: "new"`): the second answered
only its own sound, `since: 2` and an empty log. The integration test
(`answer_only_whats_new`, `crates/cli/tests/it/mcp.rs`) moves the hero
twice: the second answer's events are the second move's alone (the
`events` tool's `all` count is the sum), its scene has the hero one tile
up, a step of no frames answers both unchanged, and a step expecting the
run before a `reset` answers `SH0009`, the frame still 0.

**Deviations:**

- **The patch is split off to 3723**, at the ticket's own split valve:
  the PR passed 2,000 counted lines with it. A changed scene is answered
  whole here; `diff.rs` and `scene_patch` (and the criterion of 20
  patched steps) are 3723's, its draft in this PR's first commit.
- **`run` is the server's** (`Server::run`, `crates/cli/src/mcp/server.rs`):
  each `start` launches a fresh game tool program, so a count in the host
  would start at 1 each time. The server stamps every session answer's
  `result` with it and checks `expect.run`; the host checks
  `expect.frame`. Sending the host a run would have broken a game tool
  program of an older engine (its inputs refuse unknown fields). For a
  session that another workspace's server runs, the server the client
  talks to counts the runs, stamps that server's answers with them and
  sends it the call without `expect.run`: each server counts from 1, so a
  run of the session before could pass there (review of #710).
- **Over the link, `expect` checks the `run` only:** the build runs on in
  its window, so its frame moves between any two calls (and between a
  check and the play's start, review of #710).
- **`frame` and `modules` are not left out:** with `answer: "new"`,
  `frame` is `""` beside `frame_unchanged: true`, and `modules` is `[]`.
  Leaving them out makes the step's answer schema say they may be absent
  or null, a break of every client (`cargo xtask contract`, ADR-0150),
  which the ticket rules out. The ticket's "`start` answers it" was wrong
  too: `start` answers no modules, an `all` step does.
- **`stop` answers neither `run` nor `new_problems`:** the session is
  over, and a one-field answer gaining fields reads to the contract
  check as its variant gone (a break).
- **`since` of a `step`** is the earlier of the frames at the last answer
  that carried the events and the last that carried the log (a `scene`
  carries only the log).
- Over the link, `scene` takes `answer: "new"` too, for its log.
- The scene as a session answer shows it is `mcp::ShownScene` (left out,
  null, whole), a closed enum: clippy refuses an `Option<Option<_>>`.
- `StepInput`, `FramePngInput`, `EventsOutput` and `FramePngOutput` grew,
  so they moved under ADR-0039 (`#[non_exhaustive]`, out of
  `tools/exhaustive.ron`'s `open` list): the `Breaking:` line below.
- No ADR: the ticket sets the design, and the deviations are above.

Follow-ups: 3723

Size: 1,685 counted lines, after the ticket's own valve split the patch off (3723) at 2,034. What is left is one change to the same answers: the cursors, `run`, `expect` and the doorbell each add fields to the same five session answers, their schemas and the same paths of `host.rs`, `attached.rs` and `server.rs`, and `new_problems` is moved on by the log cursor itself.

Book: `site/content/learn/book/tools-for-agents.md` says how an agent
steps with `answer: "new"` and `expect`, and what `new_problems` is.

Skills: `shuyi-test` and `shuyi-debug-replay` step with `answer: "new"`
and `expect`.

Breaking: shuyi-cli: `mcp::{StepInput, FramePngInput, EventsOutput, FramePngOutput}`: `#[non_exhaustive]`; build an input with `default()` and assign its fields, read an answer field by field

```migration
since: 0.1.0
what: The MCP session's step and frame_png inputs are built from default() and grow fields, and its events and frame_png answers are read field by field.
old: StepInput { script, frames }
new: StepInput::default(), then script and frames assigned
before: |
  let input = StepInput { script, frames: 10 };
after: |
  let mut input = StepInput::default();
  input.script = script;
  input.frames = 10;
find: ["StepInput {"]
```

Behaviour: shuyi-cli: every MCP session answer but `stop`'s has `run` and `new_problems` in its `result`, and its `limits` gain a line naming the first new warning or error of the log when there is one

Nothing in the game builds these types: `gh search code --repo
Zafnok/visions-of-shuyi` for `StepInput`, `FramePngInput` and
`EventsOutput` finds only `docs/engine/pins.md` saying the game builds
no `EventsOutput`.

Game: nothing to adopt, the game builds none of the session's types and reads no session answer.
