---
id: "4018"
title: "A session's step costs what is new, not the session's history; a scene builds its schema only when asked"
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

# 4018 — A session's step costs what is new, not the session's history; a scene builds its schema only when asked

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

A long MCP session gets slower per step, because each step walks the
whole session:

- `crates/cli/src/mcp/host.rs:516` calls `run::run_output(game)` on every
  step.
- `crates/platform/src/harness.rs:780` pushes one `Vec` per frame while
  `keep_logs` is on (the default, `:355`), and `audio_log` (`:819`) walks
  them all.
- `crates/cli/src/contract/session.rs:94-97`: `with_data` generates a JSON
  Schema on every scene.

The quadratic growth is by reading the code; the one measured number is
snake's `with_data`: 7.2 us for `to_value` plus 10.5 us for the schema.

**Either order with 3469:** if 3469 is done, its `until` and checks read
the session cursors added here; if not, 3469 builds on them (`run_output`
keeps its signature).

**Either order with 3788:** if 3788 is done, its "only what is new by
default" answers use the cursors; if not, 3788 uses them when it lands.

## Nick input

None.

## Scope

**In:**
- Session cursors: `events_since`, `sounds_since`, `log_since`, each
  reading from an index kept by the session.
- The harness's audio log is one flat `Vec` with frame indices, not a
  `Vec` per frame.
- `step` with `answer: "new"` builds the snapshot and the modules only
  when they are answered.
- `Scene.shape` lazy: a function pointer or a per-`TypeId` `OnceLock`,
  called only when the schema is asked for.
- `run_until` reads only the data at its pointer.

**Out (do not do):**
- Changing any answer's content.
- A new `until` or checks: 3469.

## Implementation steps

1. `harness.rs`: `audio: Vec<(u32 /*frame*/, Sound)>`; `audio_log` reads a
   slice from an index.
2. `host.rs`: the session keeps `last_event`, `last_sound`, `last_log`;
   `step` answers from them; `run_output` takes the cursors.
3. `session.rs`: `with_data` stores `fn() -> Schema` and builds it on
   `shape()`.
4. `run_until`: `serde_json::Value::pointer` on the data alone, not the
   whole scene.

## Acceptance criteria

- [ ] **Guard:** a host test plays 10,000 frames, then steps once: the
      step's allocations (`shuyi-alloc-count`) equal those of a step after
      10 frames.
- [ ] **Guard:** a test that `with_data` runs no schema generation unless
      `shape` is asked (a counting schema function).
- [ ] Every existing MCP answer snapshot is unchanged.
- [ ] The time of one step after 10 and after 10,000 frames, before and
      after, is in the completion notes (median of 20).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Host: the 10,000-frame step.
- Unit: the lazy schema; the cursors return exactly the new events,
  sounds and log lines.

## Completion notes

*(Filled in by the session that completes the ticket.)*
