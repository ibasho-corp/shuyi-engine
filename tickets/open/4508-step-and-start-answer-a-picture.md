---
id: "4508"
title: "MCP's step and start answer the picture of the frame they end on, and start plays a first line of keys: a look at a screen is one call"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp.rs", "crates/cli/src/mcp/host.rs", "crates/cli/src/mcp/attached.rs", "crates/cli/src/mcp/server.rs"]
---

# 4508 — A picture with step and start

## Context

Found by the audit of 2026-12-22, by reading the code.

To look at a menu over MCP, an agent calls `start`, which plays nothing
(`StartInput` has no script, `crates/cli/src/mcp.rs`), then `step` with the
keys, then `frame_png`, which takes no script. After each change of the code
it does all three again, since `start` begins at the title. Every look
during play is a pair, `step` and `frame_png`. On the command line one call
does it: `cargo shuyi frame-png x.png --keys "Enter"`.

Counted in calls: a menu after an edit goes from 3 to 1, and ten looks
during play from 20 to 10. A client may send several calls in one turn, so
the saving in turns can be less.

The way there exists. The host's `Reply` holds an `answer` and a `png`
(`mcp/host.rs`), and `tool_result` adds the image to any answer that comes
with one (`mcp/server.rs`). Only `frame_png` sets it.

What to watch is the tool list, whose size only goes down
(`TOOLS_LIST_BUDGET`). A script's definition is 3 to 4 KB in each tool that
takes one (3789), so `start` gets a line of keys and not a script.

## Nick input

None.

## Scope

**In:**
- **`PictureInput { scale: Option<u32> }`** (1 to 8, as `frame_png`'s), an
  input that may grow (`#[non_exhaustive]`, `default()`).
- **`StepInput::picture: Option<PictureInput>`.** The answer comes with the
  image of the frame the step ends on, after `until` and the idle frames.
  `StepOutput` gains `picture`, its `width` and `height`, left out when none
  was asked.
- **`StartInput` gains `keys: Option<String>`** (key chords, as a `keys`
  step reads them: `"Enter Down"`) **and `picture`.** The keys play right
  after the game starts, each a press and a release. The answer's `frames`,
  `screens` and `top_screen` are those after them, and it comes with the
  image. `reset` starts as `start` did, its keys included, and answers no
  image.
- **What can go wrong:**
  - a picture that can't be painted never hides what was played: the answer
    keeps its `ok` and its result, and a limit says why there is none;
  - an unknown key in `start`'s `keys` is `SH0001`, found before the game is
    built;
  - a step that stopped part way still answers the picture of where it
    stands;
  - `keys` or `picture` with `link` is `SH0001`: attaching plays nothing on
    a running build, and its picture is one `step` or `frame_png` away.
    With `session`, the keys play after the record's end, and not when the
    record parted.
- **One painter:** the body of `frame_png_of` that paints one picture
  becomes a function that `frame_png`, `step` and `start` call.
- **An attached session** (`mcp/attached.rs`): `step` with `picture` answers
  the window's picture; `scale` is refused, as in its `frame_png`.
  **Either order with 4544:** if 4544 is done, the picture is the
  `Screenshot` of its batch, so it is the frame the step ended on; if not,
  read it after the step as `frame_png` does, and 4544 moves it into the
  batch.
- **`start` as a task:** a client that lets `start` run as a task gets the
  image in the task's result, and a call forwarded to another workspace's
  server passes it on.
- **Either order with 4505** (a result with an image carries its answer as
  text, and a tool that can answer an image lists no `outputSchema`): if
  4505 is done, `step` and `start` follow both rules, which takes their
  schemas out of the tool list; if not, nothing to do (4505 covers them).
- **Either order with 3468:** if 3468 is done, `PictureInput` takes its
  `crop` and `max_side`; if not, 3468 adds them to `PictureInput` too.
- `STEP`'s, `START`'s and `INSTRUCTIONS`' words, `docs/contract.md` (the
  session's table), the `shuyi-test` skill's session steps, the schemas and
  `versions.json`.

**Out (do not do):**
- Frames over time (`every`, `count`) on a step: `frame_png` runs the game
  on for them, and a step's answer describes one frame.
- A script on `start` or `reset`.
- A picture from the one-off `run`, whose answer is a JSON value with no
  way for an image.
- Removing `frame_png`: it looks without playing.
- Playing a whole session again after a rebuild (3726 does it).

## Implementation steps

1. Measure the tool list's size (the test beside `TOOLS_LIST_BUDGET`'s)
   before and after. If it goes over, shorten the words of `START` and
   `STEP`; never raise the budget.
2. Split `frame_png_of`, with no change in what `frame_png` answers.
3. `picture` on `step`, headless. `Host::call` builds the `Reply` of `step`
   with a `png`.
4. `keys` and `picture` on `start`; keep the keys in `Live` for `reset`.
5. The attached session.
6. Follow the `png` through `server.rs` for a task and a forwarded call.
7. Docs, skill, schemas, `cargo xtask contract`.

## Acceptance criteria

- [ ] On Hello, Grid, `start` with `keys: "Enter"` and `picture: {}` answers
      the PNG bytes, screens and frame count that `start`, `step` and
      `frame_png` give in three calls.
- [ ] `step` with `picture` gives the bytes of a `frame_png` right after it,
      with `until`, and with `answer: "new"` too.
- [ ] A session whose game offers no picture answers the step with a limit,
      `ok` as without one, and no image.
- [ ] `reset` after such a `start` stands on the same screen.
- [ ] A `start` answered as a task has the image in its finished result.
- [ ] The tool list is within its budget, and `cargo xtask contract` finds no
      break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Host and server: the cases above, in `mcp/host/tests.rs` and
  `mcp/server/tests.rs`.
- Integration: `crates/cli/tests/it/mcp.rs`, one `start` with keys and a
  picture over stdio.
- The attached session's tests: `step` with `picture`; `start` with `link`
  refusing `keys` and `picture`.

## Completion notes
