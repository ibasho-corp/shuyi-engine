---
id: "4347"
title: "A playtest names the dull and the unfair stretches: the first thing that happens, the longest quiet and how long a life lasts"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3628", "4042"]
nick_input: none
completed:
---

# 4347 — A playtest names the dull and the unfair stretches: the first thing that happens, the longest quiet and how long a life lasts

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

Four times in the video a person found by playing what a bot could have
counted: nothing left to eat [22:27], a start that is too hard [30:34], an
empty map [49:01], power-ups too strong [55:35]. Both trials wrote such a
count by hand, or shipped the fault.

`playtest` has bots, seeds and bands. What it lacks for a game in real time
are the measures. 4042 makes a tick game's playtest from parts, and this
adds three of them.

## Nick input

`None.`

## Scope

**In:**
- `Pace`, a `TickMeasure` in `crates/core/src/bots/playtest/ticks.rs`, built
  from a function that says which events count. It gives `first_at`,
  `longest_quiet` and `events`.
- `life`, the steps until the player is out.
- `reign`, the longest time one player stays the largest. Taking the bombs out
  of the car game left nothing that could beat a giant, and only playing it
  showed that (`docs/research/first-hour.md`).
- `goals`: for each goal, how many runs reach it and the middle time.
- A late, clumsy player: `LatePilot` gives a pilot's input some steps late and
  drops a share of its presses.
- The arena start's `playtest.ron` checks them, and CI runs it.

**Out (do not do):**
- Judging whether a game is fun. The skill says a person must play.

## Implementation steps

1. `Pace`, `life`, `reign` and `goals`, with unit tests on exact numbers. `goals` names a goal that under half the runs reach, or that takes three times as long as the one before. Then `crates/core/src/bots/tick.rs`: `LatePilot::new(inner, late_steps, miss_percent, seed)`.
2. `examples/snake/src/tools.rs`: add `Pace` beside what it measures.
3. The arena start's `tools.rs` and `playtest.ron`, over 20 seeds with its pilot, each in at least 80 % of tries: the first mote within 180 steps, no quiet stretch over 600, alive at step 600, also for a pilot that presses nothing; the same pilot made late and clumsy gets a first mote within 360 steps; the largest stays largest for at most 120 s; the top of the list is reached within 120 s in at least 1 of 20 seeds. These limits are first guesses: set them once on the finished start.
4. The median life of a rival stays in a band, 45 to 75 seconds to start, over 200 tries.
5. `skills/shuyi-balance-bots/SKILL.md`: a table of complaint, measure and the number to change, with a row that says "I don't know what to do" has no measure: cut mechanics until one sentence says the goal.

## Acceptance criteria

- [ ] With the arena's motes set to 0, the playtest fails and names the measure.
- [ ] With nothing that can beat a giant, the playtest fails and names `reign`.
- [ ] A goal nothing can reach is named.
- [ ] A life outside its band fails on either side (test).
- [ ] CI runs the arena's playtest in at most 60 s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each measure, with no event, one event and many.
- Integration: the arena's playtest.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
