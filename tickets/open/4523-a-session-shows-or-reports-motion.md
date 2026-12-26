---
id: "4523"
title: "A session or a clip shows a game's fades, shakes and flashes, or its answer says which it dropped"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4523 — A session or a clip shows a game's fades, shakes and flashes, or its answer says which it dropped

## Context

Found by the audit of 2026-12-22, by reading the code.

A game asks for a transition look, a shake or a flash with
`ctx.transition_look`, `ctx.shake` and `ctx.flash`. They play only with
idle motion on (`Ctx::idle_motion`). With it off, `Game::start_look`
(`crates/ui/src/game.rs:1258`) returns at once and `Effects::play`
(`crates/ui/src/game/effects.rs:67`) drops every ask. Nothing is logged.

Which tools turn it on is a matter of chance today:

| Tool | Idle motion |
| --- | --- |
| A window; `run` and `scene --session`; MCP `start` with `session` or `link` | on (`Setup::ctx`, `crates/platform/src/app.rs:223`) |
| `frame-png` of `BasicTools`, the grid template and the toy | on |
| `frame-png` of Hello, Grid and the tic-tac-toe reference | off |
| `run`, `scene`, `clip`, `compare`, MCP `start` from options, with its `step` and `frame_png` | off |

So an agent that adds a 400 ms fade and looks at it through MCP sees a
hard cut, with nothing in the answer to say why, and "fixes" code that
works. The `shuyi-animate` skill sends it there: step 4 says a sheet from
`frame-png` or from the MCP `frame_png` with `every` and `count` shows the
motion (`skills/shuyi-animate/SKILL.md:230-235`).

What a press does differs as well. While a look plays, presses are dropped
([ADR-0230](../../docs/adr/0230-screen-transition-looks.md) §2). So
`Enter Right` can end in one state in the window and in `frame-png`, and in
another in `run` and `clip`.

**The earlier fix:** 4153 (done) found that the toy's `frames` and one-bit
frames left idle motion off and turned it on there. It fixed one game's
tools. The class is every tool that starts a game to look at it.

ADR-0230 §5 decides that a Harness has idle motion off, so that tests read
end states, and that the frame tools turn it on. This ticket keeps both and
settles the tools in between: what is made to be looked at has it on, what
reads an end state has it off and says what it dropped.

No example or template asks for a look, a shake or a flash today, only the
toy does, so what changes is what users' games show.

**Either order with 4521:** if 4521 is done, turn idle motion on in the one
start Hello, Grid's `frame` and `frames` share; if not, in its `frame`
(4521 then keeps it on in `frames`).

## Nick input

None.

## Scope

**In:**
- `clip` and `compare` play with idle motion on, as the window and
  `frame-png` do.
- `frame-png` of Hello, Grid and the tic-tac-toe reference turn it on, and
  label their shots with `Shot::of_game`.
- `run`, `scene`, `verify` and MCP `start` keep it off by default. `run`,
  `scene` and `start` take `motion` (`--motion` on the command line); a
  session started with it keeps it through `reset`.
- An answer says what was dropped: with motion off, the looks, shakes and
  flashes asked for; with it on, the presses a look dropped.
- ADR-0230 §5 amended with the table's new state.

**Out (do not do):**
- The hosted preview (`crates/cli/src/preview/worker.rs`). It answers one
  still picture after `settle`, whose `still_part` ignores veils and
  shakes, so with motion on a long fade could be photographed half way and
  swallow a visitor's next press.
- A test's own Harness: it stays off.
- What the effects do (4155), and new ones (4104).
- Tiles and idle units that hold still while idle motion is off: they
  follow `motion`, with nothing to report.

**Estimated size:** about 600 lines (code 230, tests 270, docs 100).

## Implementation steps

1. `crates/ui`: a `#[non_exhaustive]` plain struct `MotionCounts { looks,
   shakes, flashes, presses }`, all `u32` counted from the start. `Game`
   adds to the first three where an ask is dropped because idle motion is
   off (a cut isn't an ask, and `Motion::Reduced` is the player's choice,
   not a drop), and to `presses` in `step` for each `Down`, `PadDown` and
   `PointerDown` heard while a look plays (`looking`, line 773) and in `act`
   (line 1056). `Game::motion_counts()` reads it. It is never part of a
   frame's hash.
2. `contract::session::Session`: `fn set_motion(&mut self, on: bool) ->
   bool`, `false` by default (not offered), and `fn motion_counts(&self) ->
   MotionCounts`, zero by default. `Headless` implements both once, through
   `harness.ctx_mut().idle_motion`, only when `loaded()`. No game and no
   template changes.
3. `contract/clip.rs`: `clip` and `compared` call `set_motion(true)` right
   after `session` and `session_edited`.
4. `RunInput::motion` and `StartInput::motion`, `false` by default. With
   `session` or `link` the game has motion on already: `motion` is then
   accepted and changes nothing. `Live` keeps it, and `Op::Reset` hands it
   back (`crates/cli/src/mcp/host.rs:135-142`).
5. The limits, worded once in `contract/session.rs`:
   - motion off: `dropped because motion is off: 1 fade or other
     transition look, 2 shakes: ask with motion: true to see them` (the
     command line's text says `--motion`);
   - motion on: `3 presses came while a transition look played and were
     dropped, as in the game's window`.

   `run`, `scene`, `clip` and `compare` give the run's counts. `step` and
   `frame_png` give what is new since the last answer, so `Carried`
   (`crates/cli/src/mcp/news.rs`) keeps the last counts. `verify` gives
   none.
6. `Shot::of_game` (`crates/cli/src/frame_png.rs:571`) puts the
   motion-off text in `warning` when the game dropped an ask. Then Hello,
   Grid (`examples/hello-grid/src/tools.rs:226`) and
   `evals/references/tic-tac-toe` (its `tools.rs:198-207`) turn idle motion
   on and use it. Their previews and shots must stay the same pictures, as
   neither game asks for an effect.
7. ADR-0230 §5, `docs/contract.md` (`run`, `scene`, `clip`, `compare`, the
   session tools), the book's chapter on tools for agents, and the
   `shuyi-animate` (lines 69-76 and step 4) and `shuyi-test` skills.
   Regenerate the schemas and add their line to `versions.json`. The tool
   list's budget only goes down, so keep each field's description short.

## Acceptance criteria

- [ ] **Guard:** on the toy from `--lobby` with `--keys f --wait 0.2`, the
      picture of `frame-png`, the picture of an MCP session started with
      `motion: true`, and the clip's picture of the same frame are equal,
      and each differs from the picture without motion.
- [ ] The same steps in a session without `motion` answer with a limit
      that names one look; the next `step` that drops nothing has no such
      limit.
- [ ] The toy's `--dot` stop reports its shake and its flash.
- [ ] A press made during the lobby's fade is counted in `clip`'s limit,
      and the clip ends on the screen `frame-png` ends on.
- [ ] After `reset`, a session started with `motion: true` still plays the
      fade.
- [ ] **Guard:** for tools this ticket doesn't know: a game whose `frame`
      leaves idle motion off and labels its shot with `Shot::of_game` gets
      the dropped look in the shot's `warning`, which `frame-png` prints.
- [ ] `verify`'s answers, and `run`'s for a game that asks for no effect,
      are unchanged.
- [ ] The checked-in previews and shots of the examples are unchanged.
- [ ] The completion notes have `Behaviour:` lines for `clip` and
      `compare`: looks, shakes and flashes show, and a press during a look
      is dropped.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/ui`): the counts with motion off, on and `Reduced`; a cut;
  a press before, during and after a look; the frame's hash unmoved by
  them.
- Unit (`crates/cli`): the limits' words; `Carried` across two steps; a
  session that doesn't offer `set_motion`.
- Integration: the criteria above in `crates/cli/tests/it/toy.rs` and
  `mcp.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
