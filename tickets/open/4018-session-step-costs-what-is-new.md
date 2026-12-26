---
id: "4018"
title: "A session's step costs what is new, not the session's history; a scene builds its schema only when asked"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4018 — A session's step costs what is new, not the session's history; a scene builds its schema only when asked

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

A long MCP session gets slower per step, because each step walks the
whole session:

- `crates/cli/src/mcp/host.rs:321` calls `run::run_output(game)` on every
  step. It builds every event, sound, dropped play and log line since the
  start; `news::Carried` (`mcp/news.rs`) already counts what was answered,
  but cuts the full lists down afterwards. `Carried::problems` builds the
  whole log a second time.
- `crates/platform/src/harness.rs:781` pushes one `Vec` per frame while
  `keep_logs` is on (the default), and `audio_log` (`:820`) walks them
  all.
- The game's own events come from a closure that returns all of them on
  each call (`EventsOf`, `crates/cli/src/contract/session.rs:622`).
- `Scene::with_data` (`session.rs:94`) generates a JSON Schema on every
  scene, though only `scene --shape` answers it.

`run_until` (`host.rs:407`) builds the whole scene, that schema included,
before each frame. It never looks at `quit_frame()`: after the game quits,
no frame changes anything (`limits_of` says so), yet it goes on to
`max_frames`, up to 100,000.

The quadratic growth is by reading the code; the one measured number is
snake's `with_data`: 7.2 us for `to_value` plus 10.5 us for the schema.

**Either order with 3469:** if 3469 is done, its `until` and checks read
the session cursors added here, and its loop stops at the quit; if not,
3469 builds on them (`run_output` keeps its signature) and keeps the stop
at the quit when it moves `run_until`.

**Either order with 3788:** if 3788 is done, its "only what is new by
default" answers use the cursors; if not, 3788 uses them when it lands.

**Either order with 4533** (the session keeps the game's own events): if
4533 is done, `events_since` for the game's events is an index into its
log, which only grows; if not, nothing to do (4533 writes that log and
this ticket's index then points into it). A count over the stage's own
list is wrong when a new run or round starts that list over
(`examples/snake/src/screens.rs:345`,
`examples/trails/src/screens.rs:427`).

Amended 2026-12-22 (audit): steps that were already done or impossible went, the game's own events and an `until` past the quit came in, and the lazy schema is named as a break.

## Nick input

None.

## Scope

**In:**
- Provided methods on `Session`: `events_since`, `sounds_since`,
  `dropped_since` and `log_since`. Their defaults slice the full lists, so
  a hand-written `Session` works as today; `Headless` reads only the new
  entries. `Carried` keeps the cursors, and one answer reads the log's new
  lines once.
- The harness's audio log is one flat `Vec` with each request's frame, not
  a `Vec` per frame.
- `step` with `answer: "new"` doesn't build the modules, which it leaves
  out of its answer. The snapshot is still built: the answer's
  `frame_unchanged` compares it.
- `Headless::with_events_since(Fn(&Harness<G>, usize) -> (Vec<String>,
  usize))`: the game's events from an index, and how many there are.
  `BasicTools::with_events` and the template use it. A list shorter than
  the cursor is a new stage's, so all of it is new (today its first events
  are skipped). With plain `with_events` the game's own events still cost
  their whole list; its doc says so.
- The scene's schema is built only when asked for: `Scene::shape` holds a
  function, read through an accessor. It is a public field, so this is a
  break: a `Breaking:` line and its migration block. The worker searches
  the game for `.shape` first.
- `run_until` stops when the game has quit, after reading the scene once
  more: `met: false` on that frame. The answer's limits already name the
  quit.

**Out (do not do):**
- Changing any other answer's content (but for the events 4533 brings
  back).
- `run_output`'s signature: `run` and `answer: "all"` keep it.
- A new `until` or checks: 3469.

## Implementation steps

1. `harness.rs`: `audio: Vec<(u32, AudioRequest<_>)>`, and a reader of it
   from a frame on. `audio_log`, `audio_requests` and `sounds` keep their
   signatures and answers.
2. `session.rs`: the four `…_since` methods, `Headless`'s own over the
   harness's logs, and `with_events_since`. `basic.rs` and the template's
   `session_of` move onto it (a template edit changes shuyi-cli's
   `plans.golden`: bless it).
3. `host.rs`: `step` with `answer: "new"` builds its output from the
   cursors in a function beside `run_output`; `events` and `scene` read
   theirs the same way. `Carried::problems` and `take_log` share one
   `log_since`.
4. `session.rs`: `with_data` keeps a `fn() -> Schema`. `Scene`'s
   `Clone`, `PartialEq` and `Deserialize` (the field is skipped) stay.
   Its readers are `contract/run.rs:464` and the tests of `run`, `session`
   and `basic`.
5. `run_until`: return once `quit_frame()` is set and the scene was read.

## Acceptance criteria

- [ ] **Guard:** a host test on a session that plays a sound and emits a
      game event every frame (`with_events_since`): the answer of a
      one-frame `answer: "new"` step makes as many allocations
      (`shuyi-alloc-count`) after 10,000 frames as after 10.
- [ ] **Guard:** a test that `with_data` runs no schema generation unless
      the shape is asked for (a counting schema function), an `until`'s
      frames included.
- [ ] A session that quits on frame 3 under an `until` with `max_frames:
      100000` builds at most 4 scenes in the wait and answers `met: false`
      on frame 3.
- [ ] After a new stage with fewer events than were answered, `answer:
      "new"` carries all of the new stage's events.
- [ ] Every existing MCP answer snapshot is unchanged, and the notes have
      a `Behaviour:` line for the `until` at a quit and the new stage's
      events.
- [ ] The time of one step after 10 and after 10,000 frames, before and
      after, is in the completion notes (median of 20).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Host: the 10,000-frame step.
- Host: an `until` on a session that quits.
- Unit: the lazy schema; the cursors return exactly the new events,
  sounds, dropped plays and log lines, by the defaults and by `Headless`
  alike; a list that got shorter.

## Completion notes

*(Filled in by the session that completes the ticket.)*
