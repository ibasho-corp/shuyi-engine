---
id: "3009"
title: "Bots think in slices: spread a bot's search over frames by work units, so the frame rate holds and the decision is the same on every device"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["game#1131", "3008", "2112"]
nick_input: none
completed:
---

# 3009 — Bots think in slices

## Context

[ADR-0008](../../docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
§6. A bot decides in one call today (`Bot::choose`,
`crates/core/src/bots.rs`). The carve brought only `Bot`, `play` and
`RandomBot` into the engine (`docs/carve.md`, the game's 1116); the
game's enemy AI stayed in the game. The engine's first search is 2112's
level solver, and 2113's minimax and MCTS bots come after this ticket.
On a desktop one call is fine. On a 168 MHz Playdate, a turn with many
enemies could freeze the screen for seconds. The game's 1025 names "the
enemy AI's thinking time" as the first thing to measure.

Two rules hold together:

- **The frame rate holds.** The Playdate budget is 30 fps while a bot
  thinks.
- **The decision never depends on the device.** A bot that stopped
  "when time ran out" would choose differently on a slow device, and
  replays, lockstep and bug reports would break (ADR-0002 §2). So
  slicing counts work units, never time. A slow device reaches the same
  decision, only later.

**What stands in a screen's way today** (read in the code). The searches
already run in slices, but a screen can't keep one across frames:
`RolloutSearch<'a, ..>` holds `bot: &'a mut Rollout`
(`crates/core/src/bots/rollout.rs:247`) and `PlanSearch` borrows its bot
the same way, and safe Rust has no way to store a bot beside a search
that borrows it. Nothing lets a screen hand a search to `App` either. And
the frame a decision is handed over depends on the device, so a session
recorded on one plays back with other frame hashes on another, unless the
record says which frame it was. A load has the same problem and takes no
slice when it is recorded (`App::load`, `crates/platform/src/app.rs`).

**Its first real user is the game's enemy AI on the Playdate**
(game#1051, `github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1051-enemy-ai-plans-once-per-phase.md`;
noted 2026-10-21). On Nick's Playdate a 14-enemy phase thinks for
1.2 s in all (game#1026). game#1051 plans the phase once in the game
and doesn't wait for this ticket; when this lands, the game's PR that
moves the pin implements `Think` for its enemy AI (as Scope says). The
game's playtest bots don't need slicing: they run on a PC, on 2128's
turn planner (ADR-0029; they began on 2125's rollout bot).

Amended 2026-12-22 (audit): the ticket now says how a screen hands a
search to `App` and keeps it across frames, records the frame a decision
is handed over, and pins the bots' choices in a golden table first.

## Nick input

None.

## Scope

**In (the core):**
- **A golden table of the bots' choices, first**, written on the code
  before any of it changes: `crates/core/tests/golden/bots.ron`, through
  `shuyi_assets::golden!` in `crates/core/tests/golden.rs`. A record holds
  commands, not the bot that chose them, so no replay shows that a bot now
  chooses otherwise, and today's tests compare a bot with itself or check
  a share. Its rows are what no test pins today:
  - the commands of 20 decisions in a row by a `Rollout` and by a
    `TurnPlan`, each at a temperature above 0;
  - 40 inputs of a `LookaheadPilot` whose moves tie, on the toy `Dot`.

  The crate's turn-game fixtures are private to its unit tests, so the
  file needs a small turn game of its own with two sides. CI's
  `determinism` job checks the table on wasm32 too.
- **`shuyi_core::think`:**
  - `trait Think { type Decision; fn step(&mut self, units: u32) ->
    Progress<Self::Decision> }`, where `Progress` is `Working` or
    `Done(decision)`;
  - a "unit" is whatever the bot counts: a node visited or a move scored.
    The bot defines it, and it never depends on time.
  - `crates/core/src/bots/rollout.rs` already has a `pub(super) enum
    Progress<C> { Working, Chosen(C) }`, which the rollout bot and the
    turn planner step with. `think::Progress` replaces it: one type, not
    two of the same name.
  - Keep `Think` free of anything that assumes one decision per turn: the
    real-time strategy AI will use it for decisions that recur every few
    steps (ADR-0015 §8).
  - The module comment names the load's `Progress::Of { done, of }`
    (`crates/platform/src/app.rs`, 3316 and ADR-0128 §4) as the other
    count of work. It is a type of its own and asks nothing of `Think`.
- **The engine's searches implement `Think`**, each with a slicing test
  on its fixtures:
  - 2112's `shuyi_core::search::Solver`, which already runs in
    `step(units)` with its state in the value; a unit is one state
    expanded, and its total work is fixed by its `Limits`;
  - `RolloutSearch<'_, R, O, P, E>` (`Decision = R::Command`;
    `step(units)` is its `advance(units)`) and `PlanSearch<'_, R, O, E>`,
    a few lines each;
  - `bots::tick::LookaheadPilot`'s decision (each move's clone rolled
    `horizon` steps, then the best kept), as a value whose `step(units)`
    advances the clones, with no second copy of it. `App` never slices a
    pilot: `Pilot::input` answers in the step that asks, and an input that
    came some frames later would land on another step on each device.
- **Owned searches.** `Rollout::into_search(self, &rules)` and
  `TurnPlan::into_search(self, &rules)` move the bot into the search, so a
  screen or a job can keep it across frames. Their `Decision` holds the
  command and the bot, its luck where `Bot::choose` would leave it. The
  borrowed forms stay (ADR-0027 §7). `Solver` needs none: it owns what it
  searches.

**In (the platform):**
- **`ctx.jobs`**, a mailbox in `shuyi-ui` (`crates/ui/src/jobs.rs`) shaped
  like the system keyboard's (`crates/ui/src/system_keyboard.rs`):
  - `start(job) -> JobTicket` for `J: Think + Send + 'static` with `J::
    Decision: Send + 'static`, boxed behind an object-safe trait so `App`
    never sees the game's types. `Send` is asked for from the start: added
    later, it would break games;
  - `take::<D>(ticket) -> Option<D>`: the decision, once handed over. A
    wrong `D` panics, naming the ticket;
  - `cancel(ticket)`: the job is dropped;
  - `JobTicket` is a `Copy` number that counts up from 0 a run, so a
    recorded run and its playback number jobs alike.
- **`App` steps the jobs**, the oldest first, within the target profile's
  new `budgets.think_units_per_frame`, and hands each finished one to the
  mailbox before the next update, in ticket order. The backend passes the
  number through a provided method of `Platform`, as `load_slice` is
  passed. The screen keeps animating meanwhile: the cursor blinks, and a
  "thinking" sign appears after 0.5 s.
- **Units a frame, not time a frame** (decided here, and written in the
  ADR). A unit's cost is the search's own: a rollout's unit applies one
  command, a solver's clones a state and applies and hashes each of its
  legal commands. So the profile's number is set from the solver scenario
  below, the dear one, and a game may start a job at a share of it
  (`start_at(job, percent)`): over 100 for a cheap unit, under it for a
  dearer one. A slice of time, as a load has (`LoadSlice`), would need no
  calibration, but the bench would lose its repeatable count, and one unit
  longer than the slice would overrun it all the same.
- **Sessions.** `FrameRecord` (`crates/platform/src/session.rs`) gains
  `jobs_done: Vec<u32>`, the tickets handed over in that frame, left out
  when empty (additive: `FORMAT_VERSION` stays). A playback runs each job
  to its end and hands it over in the frame the record names. The Harness
  runs a job to its end in one call, so tests stay fast; the headless
  backend can be given a number of units a frame instead, for the tests
  and the bench.
- **The profiles' numbers.**
  - **Either order with 3011** (the Playdate measured): if 3011 is done,
    set `playdate`'s value from its report in `docs/targets/playdate.md`,
    as it set `frame_instructions`; if not, give it a provisional value,
    and 3011 sets it from its measurements.
  - **Either order with 3013** (the Steam Deck measured): if 3013 is
    done, set `steam-deck`'s value from its report in
    `docs/targets/steam-deck.md` as it set `frame_instructions`, against
    16.7 ms; if not, 3013 sets it.
  - **Either order with 3022 and 3026 (parked):** if one is done, set
    `think_units_per_frame` in its profiles (3022's `gba`; 3026's `nds`,
    and `dsi` if measured) as it set `frame_cycles`: the search scenario
    below, counted in the emulator, scaled by the worst device ratio in
    its report (`docs/targets/gba.md`, `docs/targets/nds.md`), with 20 %
    headroom; if not, nothing to do (each sets it from its own numbers).
- **A bench scenario** (3008): a search with the most units (2112's
  `Solver` on the grid template's stage, or a fixture as big), measured
  per frame against the `playdate` budget.
- **An ADR** (`write-adr`), extending ADR-0008 §6 and ADR-0027: the
  mailbox, the owned searches, the recorded frame, and units over time
  with the reasons above.

**Out (do not do):**
- threads and a worker pool (3344 does it, as a second way to run a job of
  this mailbox);
- making a search or a bot smarter or cheaper (2113, and game tickets
  for the game's enemy AI). 2113's searches implement `Think` when they
  land. The game's own enemy AI implements it in the game, in the PR that
  moves the pin;
- a limit in time on a decision;
- the real-time strategy AI (parked 2710, 2714, 2715, ADR-0015 §8).

**Estimated size:** about 1,600 lines (code 700, tests 700, docs 200).

**Split:** past 900 lines, split off *In (the platform)* (steps 5 to 7)
into a new ticket blocked by this one. The core half is all 2113 needs;
the new ticket goes in 3344's `blocked_by`.

## Implementation steps

1. Write the golden table and commit it before anything else.
2. Add `Think` and `Progress` with docs and an example.
3. Implement `Think` for `Solver`, `RolloutSearch`, `PlanSearch` and the
   pilot's decision, with the slicing property test.
4. Add the owned searches.
5. Write the ADR. Add `ctx.jobs`, the profile field and the routing in
   `App`.
6. Add `jobs_done`, noted while recording and followed in playback.
7. Add the bench scenario, and the book's passage on bots: a screen that
   starts a search, draws while it runs and applies its command.

## Acceptance criteria

- [ ] `tests/golden/bots.ron` is unchanged after its first commit, and the
      `determinism` job passes it on wasm32.
- [ ] On every solver fixture (2112), slicing by 1, 7, 100 and unlimited
      units gives the same decision (property test with random slice
      sizes).
- [ ] The rollout bot (2125) and the turn planner (2128) give the same
      decision sliced by 1 unit as unsliced, on their fixtures, borrowed
      and owned, and the owned form gives back a bot whose next decision
      is the same too.
- [ ] A headless test: a screen starts a rollout decision that takes at
      least 10 frames, each of those frames is presented and steps the
      screen, and the command it takes equals `Bot::choose`'s.
- [ ] The record of that run plays back on the headless backend with the
      same hash every frame.
- [ ] Session records made before the change play back the same.
- [ ] The search bench scenario stays under the `playdate`
      instruction budget per frame.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Golden: the bots' table.
- Property: slice-size independence.
- Unit: the mailbox (start, take, cancel, a wrong type).
- Integration: the ten-frame decision and its playback; old session
  fixtures; the bench scenario.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
