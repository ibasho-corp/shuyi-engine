---
id: "3472"
title: "The script holds and lets go of keys, buttons and actions, and moves, clicks and scrolls the pointer, in run, scene, frame-png, MCP and the live link"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3472 — Holds, pointer and wheel steps in the script

## Context

The contract's script (`shuyi_platform::script::Step`,
`crates/platform/src/script.rs`, 2566) presses each key, button or
action in one frame and lets it go in the next. A platformer's long
jump (hold Jump for 20 frames), running while jumping (hold Right, tap
Jump at frame 10), charging an attack, or dragging a slider can't be
played through `run`, `step` or the link. Mouse and touch work in
menus and grid maps (2405, 2413, done), and the Harness drives them
(`Harness::point`, `click`, `click_text`, `wheel` in
`crates/platform/src/harness/pointer.rs`; `Harness::hold`, `hold_pad`),
but the script can't.

- **godot-ai's `input_sequence`** plays a frame-timed timeline of
  actions, keys, mouse and gamepad in one call.
- **Arcane's `inputSequence()`** has `.hold(key, n)`, `.combo()`,
  `.holdCombo()`, `.click()`.
- **Bevy's `bevy_brp_extras`** sends keys, typing, mouse and gamepad;
  **bevy_mcp_harness** has `mouse_input` and `click_node`.

The script compiles to `Planned` frames of `RawInputEvent`s
(`script::frames`), and `RawInputEvent` already has `Down`, `Up`,
`PadDown`, `PadUp`, `PointerMoved`, `PointerDown`, `PointerUp` and
`Wheel` (`crates/ui/src/game.rs`). So every new step is a plan of
events, played the same headless and over the link.

## Nick input

None.

## Scope

**In:**
- New `Step` variants (`Step` is matched by `script::frames` and
  `Script::play`; step 1 checks whether it is `#[non_exhaustive]`, and a
  `Breaking:` line goes in if `cargo xtask api` says so):
  - `Down(String)` and `Up(String)`: key chords down in one frame and
    staying down, or let go (`{"down": "Right"}`, `{"up": "Right"}`);
    `PadDown`/`PadUp` (`{"pad_down": "South"}`); `ActDown`/`ActUp`
    (`{"act_down": "Jump"}`, the action's primary key or button, as
    `Act`). Each takes no frame of its own: it adds its events to the
    next frame played, so `down Right`, `wait 0.5`, `act Jump`,
    `wait 0.2`, `up Right` holds Right across the jump.
  - `Hold { keys | pad | act, seconds }` (`{"hold": "Right", "seconds":
    0.5}`): down, that many seconds of frames, up in the next, as
    `Harness::hold` does.
  - `Point { x, y }` (console pixels), `Click { x, y }`, `ClickText(String)`
    (the visible text, as `Harness::click_text`), `Wheel(i32)`,
    `LeavePointer`.
  - At the script's end every key, button and pointer press still down
    is let go in one more frame, so a script can't leave input stuck;
    a limit says which.
- The CLI flags: `--down`, `--up`, `--hold Right:0.5`, `--act-down`,
  `--act-up`, `--pad-down`, `--pad-up`, `--point X,Y`, `--click X,Y`,
  `--click-text "Start"`, `--wheel N`, in `frame-png`, `run` and
  `scene` (`frame_png::parse_args`, `run::parse_args`, the usage texts).
- `Step::check`: names known (`Chord::parse`, `Button::parse`), an
  action the game has, a point inside the console (`ClickText` checked
  when it plays: not found is `SH0001` naming the text and the frame).
- **The live link** plays them through its plan (`link::check_play`):
  every new step but `ClickText`, which needs the frame's text and is
  refused over the link with a limit. **Either order with 2583:** both
  touch `check_play`; whichever lands second keeps the other's arm.
- **Either order with 1121:** if 1121 is done, add `Stick { pad, stick,
  x, y }` (deflection in thousandths) and its `--stick` flag the same
  way; if not, nothing to do (1121 adds it: tell 1121 in the same PR).
- Docs: `docs/contract.md` (the step list after *The operations*), the
  `shuyi-input` and `shuyi-test` skills, the book's *Testing*.

- **From 3475 (done):** a game's `play.ron` scenarios play steps of
  this `Step` (`crates/cli/src/contract/verify.rs`), so a new step plays
  in a scenario with nothing more to do; its words in `verify --guide`
  are `step_words`'s, which a new variant gives an arm. Five steps'
  schema descriptions are short `schemars(description)`s, for the MCP
  tool list's budget: a new step's keeps to a line too.
- **Either order with 3476** (`shuyi solve`; written 2026-11-28 from the analysis of other engines): 3476 builds beside this ticket and its scope says what it takes from here. If 3476 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3476 does its part when it lands).
- **Either order with 3477** (Wins; written 2026-11-28 from the analysis of other engines): 3477 builds beside this ticket and its scope says what it takes from here. If 3477 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3477 does its part when it lands).
- **Either order with 4029:** if 4029 is done, add this ticket's step
  kinds to its MCP session state machine's generator; if not, nothing to
  do (4029 generates them when it lands).
- **Either order with 4031:** if 4031 is done, add this ticket's steps
  to its `Step` strategy (its exhaustive `match` fails to compile until
  you do); if not, nothing to do (4031 generates them when it lands).
- **Either order with 4058:** if 4058 is done, the ship bar's `menus`,
  `pause` and `restart` (`crates/cli/src/contract/verify/ship.rs`) take
  this ticket's `ClickText` and `Click` steps as well as actions, and a
  `play` route holding a click needs no `act("Confirm")`; if not,
  nothing to do (4058 adds those arms when it lands).

**Out (do not do):**
- Touch gestures beyond one pointer (swipes, pinches: 2407, parked).
- Typing text (`Harness::type_text`): write a ticket with the name box
  in mind (2346).
- Keys named in a game's code (rule 8): these are test inputs, read by
  `check-keys` as the Harness's are.

**Estimated size:** about 650 lines (code 300, tests 250, docs 100).

## Implementation steps

1. Read `crates/platform/src/script.rs` (`Step`, `step_frames`,
   `plain_frames`, `frames`, `Script::play`), `harness.rs` (`hold`,
   `hold_pad`, `play_planned`), `harness/pointer.rs`, `link.rs`
   (`check_play`), `crates/cli/src/frame_png.rs` and `contract/run.rs`.
2. Add the variants, their plans and checks, the release at the end.
3. The flags and usage texts.
4. The link's plan.
5. Schemas, `versions.json`, docs and skills. Gates.

## Acceptance criteria

- [ ] On the toy game (`crates/ui/src/toy.rs`) or Hello, Grid, a script
      `down Right, wait 0.5, up Right` plays 30 frames with Right held
      (a test reads the held input each frame).
- [ ] `--click-text "Start"` on Hello, Grid's title opens the stage, as
      `--act Confirm` does.
- [ ] A script ending with a key down lets it go in one more frame and
      the answer has the limit.
- [ ] Over the link (the link's test build), `hold` plays; `click-text`
      is refused with the limit.
- [ ] `check-keys` passes; the skill pack's examples build.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each variant's plan (`script::frames`), checks, JSON form.
- Integration: the criteria above; the playthrough test in
  `examples/hello-grid/tests/it/playthrough.rs` by pointer.

## Completion notes
