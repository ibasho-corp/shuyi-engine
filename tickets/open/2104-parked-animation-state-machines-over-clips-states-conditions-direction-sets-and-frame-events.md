---
id: "2104"
title: "Animation state machines over clips: states, conditions on parameters, exits when a clip ends, direction sets and frame events, as data"
type: feature
milestone: "Engine: animation"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2231", "2005"]
nick_input: none
completed:
---

# 2104 — Animation state machines over clips

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.3): real-time work starts once 0.1.0 is out. It no longer waits for Shuyi Crew and Shuyi Studio. 2005 in `blocked_by` holds it until then.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): animation moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

> **From 2359 (done):** the grid kit's `UnitClips` (`crates/ui/src/grid/walk.rs`) is a unit's idle and walk clips as data, one clip each, facing no way. A clip per facing and which clip plays when are this ticket's; its machine may pick `UnitClips`' clips or replace them.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20 and Godot 4.6. 2231
gives clips: `AnimationClip` and `frame_at(clip, elapsed_ms)`. Which
clip plays is left to each game. Every character game then writes the
same code: idle until moving, walk while moving, jump on a press, back
to idle when the attack clip ends, and the walk clip that faces the
way the character moves.

Godot does this with `AnimationTree` (a `StateMachine` and a
`BlendSpace2D`), Unity with its Animator, Bevy with `AnimationGraph`.
For frame-by-frame sprites, "blending" two clips means nothing. What
sprite games use instead is picking the clip by a direction: a
`BlendSpace2D` whose points are clips, read without mixing. Here that is
a **direction set**. Mixing poses is for bones (2105).

The rule from [ADR-0004](../../docs/adr/0004-assets-standard-files-in-the-engines-own-data-out-and-a-deterministic-movement-kit.md)
§3 holds: the frame shown is a pure function of the data and the time.
A tick simulation (2137, done) stores a small `AnimState` per thing, so
replays are exact.

`AnimState` and `step` take a plain step number, which a game counts
from `FrameInput::ticks()`, and the toy needs no tick simulation.

Amended 2026-12-22 (audit): 2335 leaves `blocked_by`, as the `Angle` it
was wanted for came with 2139 (done).

## Nick input

None.

## Scope

**In:**
- **`shuyi_assets::anim::graph`**, beside 2231's `anim`:
  - `AnimGraph`, an asset kind (`AssetKind::NAME = "anim_graph"`), read
    by `AnimGraphRon` (ADR-0007, ADR-0019), registered in
    `Formats::register_standard`, with a property test that random
    bytes never panic it;
  - **parameters**, named, each `Bool`, `Int` (`i32`), `Trigger` (used
    up by the transition that reads it) or `Dir` (2139's
    `shuyi_core::Angle` (done), or none while still). The game sets them
    each step.
  - **states**, named, each one of:
    - `Clip(clip id)`;
    - `Dirs { param, clips: [(Angle, clip id)] }`: the clip whose angle
      is nearest the `Dir` parameter, the lower index on a tie, and the
      last pick kept while the parameter is none. Changing clip inside
      the state keeps the elapsed time, so a walk doesn't restart when
      it turns.
  - **transitions**, each `from` a state or `Any`, `to` a state, and
    `when`, a list of conditions that must all hold:
    `param == value`, `param > n`, `param < n`, `trigger param`, and
    `ended` (the clip finished, read from 2231's `AnimationClip::ended`;
    only for `Once` and `Times(n)` clips).
    They are tried in the order written. At most one fires per step.
  - **events**, per clip: `(frame index, name)`, such as a footstep on
    frames 2 and 6. Events between two steps follow one rule,
    `shuyi_core::timer::crossed` (2364): a mark at `m` is crossed when
    `prev < m <= now`, a backward jump or a seek crosses nothing, and a
    range longer than one loop crosses each mark once. Entering a state
    is the first call (`prev` is none), so an event on the first frame
    fires then. **Either order with 2364:** if it is done, use
    `crossed`; if not, write `crossed` in `shuyi_core::timer` with the
    rule and tests in 2364's Scope (the module exists),
    and 2364 uses it.
    **Either order with 2105:** if 2105 is done and 2364 isn't, 2105
    wrote `crossed` in `shuyi_core::timer`: use it, and don't write it
    again. If not, nothing more to do (2105 uses the `crossed` this
    ticket writes).
  - checks, with file and line: an unknown clip, parameter or state;
    `ended` on a looping clip (an error); a state nothing reaches (a
    warning); a parameter of the wrong type in a condition.
- **The runner**, pure:
  - `AnimState { state: StateId, entered_step: u32, dir_pick: u8 }`,
    `Copy` and serde: all a simulation stores;
  - `AnimGraph::step(&self, state, &Params, step) -> Stepped { state,
    events: Vec<&str>, used_triggers }`. Events are every frame entered
    since the previous step, by `crossed`, in order, even when a step
    is longer than a frame;
  - `AnimGraph::frame(&self, state, step) -> FrameRef`, through 2231's
    `frame_at`;
  - a state's time is `ms_from_steps(step - entered_step)` ms (the
    subtraction saturating), 2115's one rule from steps to ms in
    `shuyi_core::timer`, for `frame_at`, `ended` and events alike. No
    `ms_per_step` is passed: a whole one (16 or 17) drifts from 60
    steps a second.
- **The toy and the example:** a test graph on 2231's fixture set (its
  own clips over the fixture's picture, since that set holds only
  `splash`, `waves` and `wind`) with idle, walk in four directions, and
  a one-shot action that returns to idle when it ends.
- **The debug readout. From 2316 (done):** screens hand in readout
  lines from `Screen::debug_readout` (ADR-0153). Add a helper beside
  the runner that a screen's `debug_readout` calls to show an
  `AnimState` as `state name, clip, frame`, with a unit test.
- **The graph panel:** **either order with 2508** (parked): if 2508 is
  done, its panel also shows `*.anim_graph.ron`, read only: states as
  boxes and transitions as wires, each with its conditions. If not,
  nothing here; 2508 does it when it is worked (its scope says so).

**Out (do not do):**
- mixing two poses or cross-fading (bones, 2105), and driving 2105's
  bone clips by this graph's states with a cross-fade on a transition
  (2134, parked);
- layers (upper and lower body on separate graphs): a follow-up if a
  game needs one;
- tweens on sprites (`shuyi_core::ease::Tween`, 2109);
- editing the graph as boxes and wires: the graph panel part above only
  shows it (a follow-up if a game asks).

**Estimated size:** about 1,500 lines (code 700, tests 550, docs 250).

**Split:** past 1,000 lines, split off the direction sets and the frame events into a new ticket; the states and transitions stay.

## Implementation steps

1. Read ADR-0004 §3, 2231's `anim` module, 2139's `shuyi_core::Angle`
   (done) and 2364's rule for marks between two times. Check whether
   2364 and 2105 are done.
2. Write the types and the checks, with fixtures.
3. Write `step` and `frame`, with unit and property tests. If neither
   2364 nor 2105 is done, write `crossed` first, with its tests.
4. Add the test graph and its snapshot tests.
5. Run the gates.

## Acceptance criteria

- [ ] A recorded list of parameters played twice gives the same states
      and events (a property test over random parameter lists).
- [ ] `ended` fires on the step a `Once` clip finishes, never earlier.
- [ ] A trigger fires one transition and is then used up.
- [ ] A direction set turning from right to down switches clip without
      restarting the elapsed time.
- [ ] Events fire once per frame entered, in order, at any step length;
      a step longer than one loop fires each event once (`crossed`).
- [ ] Bad fixtures give errors with file and line; random bytes never
      panic the format.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each condition; `Any` transitions; transition order; the
  direction pick at ties and when still; events across a long step
  and on entering a state; `crossed`'s tests from 2364 if this ticket
  writes it.
- Property: replay of random parameter lists; `step` is pure (same
  input, same output).
- Snapshot / integration: the test graph through a scripted walk,
  frames listed per step.

## Completion notes

*(Filled in by the session that completes the ticket.)*
