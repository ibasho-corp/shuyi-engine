# ADR-0186: Several stages in one new game: a flow screen that holds the stage, declared moves, and a door

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 2503 (several perspectives in one game), 2501
  (the composer), 2502 (the wizard), 1125 (the first real move), 1122,
  1126, 1127, 2771 (perspective parts to come)
- **Extends:** ADR-0013 §4 (several perspectives make several stages and a
  flow; the flow, declared moves and the door, as built), ADR-0042 §1 (RON
  merge) and §2 (the generated list of stages) (a list's structs merge by
  `id`; several stages, their moves and a door)
- **Governs:** `templates/shuyi-default/`, `crates/cli/src/template.rs`

## Context

ADR-0013 §4 says a game made with several perspectives gets a stage for
each, a flow screen that moves between them, a declared move part where
a move guide exists, and a door on an action named `travel` where none
does, with a Harness test that crosses each move. ADR-0042 §2 generated
`stages.rs` for one stage, and refused a second until ticket 2503.

Four forces shape how:

- **A stage is written by its own part, generic over the game.** It
  can't know which stages sit beside it, nor which moves leave it.
- **Only the top screen is updated** (`ScreenStack::update`). A flow
  pushed under the stage never sees the input that should open a door.
- **A game with one stage must not change**: no `Travel`, no flow moves,
  no `tests/moves.rs` (the ticket's criteria), and the base's tests hold
  for every game the template makes.
- **The game's actions are one type.** The short path's games played
  with `UiAction`; a door needs `Travel` beside the six moves, and the
  keymap file must bind it (AGENTS.md rule 8: never a hard-coded key).

## Decision

### 1. The flow holds the stage

A game with two stages or more gets a flow: the first picked part with
a `flow` folder (the built-in template's base, `templates/shuyi-default/
flow/`) writes `crates/game/src/stages/flow.rs`, a screen, `Flow`, that
holds the stage's top screen and passes everything to it:
its `name`, `actions`, `draw`, `debug_draw`, `state_hash`, `as_any`,
`covered` and `uncovered`. So the stack, the tools and the tests see the
stage as if it were on the stack itself (`["title", "stage"]`,
`find::<StageScreen>()`). The title pushes `stages::start`: the flow,
in the first stage. A game with one stage or none has no flow: `start`
is its stage's first screen, or none. So the blank game, whose code a
cap holds (`tools/line-budget.ron`), carries none of it.

- Before the stage's update, the flow takes the door
  (`stages::door(at)`, the action `Travel` where one leads out); after
  it, a declared move (`stages::leaves(at, screen, ctx)`), on a frame
  the stage returned no transition of its own, so its Cancel or what it
  pops with is never lost to a move. Either
  replaces the flow with a new one in the next stage
  (`Transition::Replace`), so the stack releases the old stage's sounds.
- A stage that replaces itself is held in a new flow in its place; its
  push goes above the flow, its pop leaves the flow (back to the title).
- The flow keeps what crosses, `Carry { from: StageId }`, never a stage.
  The game grows it.

### 2. `stages.rs` names every stage, each move and the game's actions

The composer writes `crates/game/src/stages.rs` from the stages in the
order the answers picked them (a part's place is the first place, in its
question's list, of an answer its `when` names):

- `names()`; `Own`, a struct with each stage's part as the field of its
  module's name (`own.top_down_grid`), which the stage's module reaches;
  `own(bundle)`, every stage's errors together;
- `play(ctx)`, the title's play line (with several stages it lists
  them, the flow's text `title.play.stages`), and `start(ctx)`;
- `screens(ctx)`, `crash_record()` (the first stage's record that has
  one), `tools()` (the first stage's `Tools`: a game has one
  `GameTools`);
- with two stages or more, `first(ctx, stage)`, `door(stage)` and
  `leaves(stage, screen, ctx)`, from the moves;
- `Action`: `UiAction` when no door leads anywhere, else the door's.

A stage's module uses `crate::Action` and its variants, which both types
share (`Action::Confirm`), so it builds in either game. Items whose text
depends on the stages' ids that rustfmt would lay out by width are laid
out as rustfmt does (a struct literal) or kept as written
(`#[rustfmt::skip]` on `names`).

### 3. Moves: the pair walk, declared moves, and a door

The flow moves from each stage to the next, and from the last back to
the first (`template::crossings`). For each move:

- a picked part may declare it: `moves: [Move(from, to, files)]` in
  `template.ron`. Its files are written when the game has the move, and
  must give `crates/game/src/stages/moves/<from>_to_<to>.rs` (`leaves`)
  and `crates/game/tests/moves/<from>-to-<to>.rs` (`cross`, its steps).
  Two picked parts declaring one move fail with
  `ComposeError::SameMove`, naming both;
- else it is a door. The first picked part with a `door` (the built-in
  template's base, `templates/shuyi-default/door/`) writes its files once:
  `stages/door.rs` (the `Action` enum with `Travel`), its binding in
  `files/keymap.ron`, and `check_keys`' `key_files` in `shuyi.ron`. No
  door and no declared move fails with `ComposeError::Stage`.

`flow`, `door` and `moves` are no stage's id: `stages/flow.rs`,
`stages/door.rs` and `stages/moves/` are the flow's.

The composer also writes `crates/game/tests/moves.rs`, a Harness test
that starts at the title and crosses each move in order (a door with
`h.act(Action::Travel)`, a declared move with its `cross`), checking the
top screen after each, and a "Stages and moves" section of the README
that says of each door that it has no guide yet, linking the engine's
`docs/guides/README.md`.

### 4. A list's structs merge by `id`

ADR-0042 §1's RON merge gains one rule: an item of a list that is a
struct with an `id` field merges into the first text's struct of the
same `id`, as a field would, instead of being added beside it. The door's
keymap piece adds `Travel` to the layout `Arrows` this way. Any other
list item is added if the first lacks it, as before.

### 5. CI builds the games

`shuyi-cli`'s `perspectives` test makes the engine template's game for
every pair of its ready perspectives, or, while it has fewer than two,
the fixture template's (`crates/cli/tests/fixtures/templates/
perspectives`: `a,b`, `a,b,c`, `c,a`) in `target/tmp/perspectives/`.
CI's `perspectives` job, on every PR, runs each game's gates and its
`tests/moves.rs`.

## Consequences

- A perspective's part stays generic: it writes its stage, maybe a move,
  and nothing about its neighbours. A new perspective's pairs are built
  by CI as soon as it is ready.
- A one-stage game is the same game as before, but for `own.<stage>`
  and `stages::Action`.
- The flow passes every `Screen` method on: a method the trait gains
  later must be passed on too, or a held stage loses it.
- The game's tools are the first stage's; a second stage's own tools
  (scene, records, bots) aren't reachable from the tool program until a
  game writes tools of its own over both.
- `stages.rs` is generated Rust that must pass the game's fmt and
  pedantic clippy for any set of stages; CI checks the fixture's and the
  template's, not every combination.

## Alternatives considered

- **The flow under the stage on the stack, the stage popping to it** —
  the stage would have to know the door's action, and a stage part can't
  know which game it is in.
- **A `Travel` action in every game** — the ticket's one-perspective game
  has none, and a player of a one-stage game would see a key that does
  nothing.
- **The flow in the base part, in every game** — 111 code lines in a
  blank game with no stage to move between, over the cap the blank game's
  code keeps (ticket 2512).
- **The `Action` enum written by the composer as text** — the door's
  file is real Rust in the template, formatted and read like the base's;
  only the choice between it and `UiAction` is generated.
- **The keymap's `Travel` line inserted by text search** — brittle for a
  template from anywhere (2505); a merge rule by `id` is the format's own
  and documented.
- **One `GameTools` forwarding to every stage's tools** — the trait is
  wide, and a generated forwarder would be most of a file for a game
  that hasn't asked for it.
