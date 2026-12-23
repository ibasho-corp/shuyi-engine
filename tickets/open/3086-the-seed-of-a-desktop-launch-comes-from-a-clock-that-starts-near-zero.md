---
id: "3086"
title: "A new game's luck differs on every launch, and a record still replays it"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3086 — A new game's luck differs on every launch

## Context

Found while working 2519. `Setup::seed` is documented as "a seed from the clock,
different each launch" (`crates/platform/src/app.rs`, `App::setup`: `seed:
mix(now.0)`), and Hello, Grid seeds its stages' luck from it.

Since 3067, `shuyi_app::run` hands `App::frame` the loop's one clock,
`pacing::seconds()` (`crates/app/src/pacing.rs`). On native that is an `Instant`
from its first read, so the load's frame is a few milliseconds after 0 on every
launch: the first frame is at 0 ms, and the load runs one frame later. `mix`
spreads what it is given, but it is given only a handful of values, so launches
on one machine draw from a few seeds and often repeat. The web reads `Date.now()`
and is fine until 3068, which waits for this ticket: it moves the web's frame
time to a clock that also starts near 0.

The Playdate has the same fault in the making. Its `Driver::update` hands
`App::frame` the SDK's `getCurrentTimeMilliseconds`, "milliseconds from a
fixed start" (`crates/playdate/src/sdk.rs`), and the `Sdk` trait has no call
for the time of day. Where that counter stands at a launch isn't measured,
but nothing there promises a different seed each time. So this ticket covers
every backend.

**Most games don't use the seed at all** (the audit of 2026-12-21, read in the
code). The grid template starts at `seed: 0`
(`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid.rs:110`),
and Snake and Trails at `seed: 1` (`examples/snake/src/lib.rs`,
`examples/trails/src/lib.rs`). `next_seed` only counts up from there, so every
launch plays the same luck in the same order. Only Hello, Grid takes the
launch's seed, by copying `ctx.music_seed`. That field's doc speaks of music
alone, and no template, skill or book page names it. Mending one half alone
leaves the repeat in view, so both are here.

A session record must keep playing the same: the seed reaches the game from the
platform, so ADR-0072's rule holds (a value from the platform gets a field in the
record and its playback).

Amended 2026-12-22 (audit): the Playdate is in the scope, a backend with no
entropy has to say so, and `app.rs`'s copy of `mix64` goes.

## Nick input

None.

## Scope

**In:**

- The seed differs from launch to launch on the desktop, the web and the
  Playdate, while the frames' times stay on the monotonic clock (the pacer
  needs a clock that can't jump). Likely shape:
  - a backend gives `App` the launch's entropy through the `Platform` trait:
    `launch_seed(&self) -> Option<u64>`, `None` by default. `None` means the
    backend has none, and the seed comes from the frame's time as today,
    which only the headless backend relies on. The method's doc and the
    checklist in `docs/platform-backends.md` say a real backend answers it;
  - `shuyi-app` answers it from the system's time on native and on the web
    (there `Date.now()` keeps its clippy allow, as a wall-time stamp);
  - `shuyi-playdate` answers it from a new `Sdk` call over the SDK's
    wall-clock call (`getSecondsSinceEpoch`, which gives the milliseconds
    too; check it in the SDK's header): `shim/shim.c`, the device and the
    fake, whose wall time is fixed, so today's tests don't move;
  - `App::setup` mixes it, and `SessionRecord` gains an optional `seed`
    field that `HeadlessPlatform::from_session` answers with. An optional
    field leaves `FORMAT_VERSION` alone (ADR-0072).
- `mix` in `crates/platform/src/app.rs` goes: it is
  `shuyi_core::rng::mix64` written again. The pinned values in
  `app/tests.rs` stay and prove it.
- The docs of `Setup::seed` and `docs/platform-backends.md`.
- **A game can ask for it.** `Ctx` offers the launch's seed under a name that
  isn't about music. `music_seed` keeps working.
- **A new game uses it.** The grid template, Snake and Trails start their first
  run from it, and Hello, Grid takes it by the new name. The tools, the Harness
  and `--seed` keep their fixed seeds, so tests, goldens and `check`'s proof
  don't change.
- The book's passage on seeds (`site/content/learn/book/rules-as-commands.md`)
  and the `shuyi-stage-grid` skill show the call.

**Estimated size:** about 700 lines (code 280, tests 310, docs 110).

**Split:** past 1,000 lines, split off the examples (Snake, Trails and Hello,
Grid) into a new ticket, never the template.

**Out:**

- Anything about the frames' clock itself (3067 chose it).
- The web's frame clock (3068).
- A seed the player types or shares, and what a game does between runs.

## Implementation steps

1. Read `App::setup`, `pacing::seconds`, `Recorder::handed_over`,
   `HeadlessPlatform::from_session` and `Driver::update`.
2. Add the platform's seed, with the headless backend keeping today's value from
   the frame's time so existing records and goldens play unchanged. Answer it
   in `shuyi-app` and in `shuyi-playdate`.
3. Record it and play it back.
4. Give `Ctx` the seed, then the template, then the examples, each with its test.
5. Bless Hello, Grid's golden session if its bytes move (`cargo xtask golden
   --bless`).

## Acceptance criteria

- [ ] Two desktop launches of Hello, Grid with the same frame timing get different
      `Setup::seed`s (a unit test over the pure part, with a fake time).
- [ ] Two `Driver`s on fake SDKs with the same `millis` and different wall
      times give two different `Setup::seed`s.
- [ ] A record made with a platform seed plays back with no difference, and its
      game sees the same seed (a test on the toy, as `crates/platform/src/session/tests.rs`'s
      `Seen` checks).
- [ ] A record with no `seed` field still plays.
- [ ] The grid template, Snake and Trails, each started with two launch seeds,
      play two different first runs, and a session record of either plays the
      same run again.
- [ ] The tools and the Harness start on the same seeds as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the seed's pure part. Integration: the session round trip above.
- The guard: the two-seed test runs over the grid template and every example
  that draws luck, through the real start (`Setup`), not a `Ctx` built by hand.

## Completion notes

*(Filled in by the session that completes the ticket.)*
