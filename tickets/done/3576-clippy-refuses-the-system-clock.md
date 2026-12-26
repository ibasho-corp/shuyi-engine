---
id: "3576"
title: Clippy refuses the system clock where the frame clock is meant
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3576 — Clippy refuses the system clock where the frame clock is meant

## Context

2321 moved the frame pacer to a monotonic `Instant`, because
`miniquad::date::now` reads the system's time, which can jump. Its
reason lived in its completion notes. 3063 then built `PerfClock::Real`,
documented as never going back, on macroquad's `get_time()`, which is
the same system time, and the frame's `now` read it too; 3067 moved all
three to `pacing::seconds()`. Nothing stops the next new path from
calling `date::now()` again (the survey in 3574). `crates/app/examples/sound_probe.rs`
still calls it directly.

## Nick input

None.

## Scope

**In:**
- `clippy.toml`'s `disallowed-methods`: `miniquad::date::now` and
  `macroquad::time::get_time` (and its re-export, if clippy needs the
  path it is called by), each with a reason naming `pacing::seconds()`.
- The one place that may read them (the web build's clock in
  `pacing`, until 3068 replaces it) allows it with a comment.
- `sound_probe.rs` moves to `pacing::seconds()`, or allows it with why.

**Out (do not do):**
- The web build's own monotonic clock: 3068.

## Implementation steps

1. Add the entries; run clippy on the workspace and the examples.
2. Fix or allow each hit, with why.

## Acceptance criteria

- [x] A new `date::now()` or `get_time()` outside the allowed place fails clippy.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond clippy: the entry is the guard.

## Completion notes

- The root `clippy.toml` refuses `miniquad::date::now` and
  `macroquad::time::get_time`, each with a reason naming
  `pacing::seconds()`. Clippy resolves a call by its definition, so
  `macroquad::miniquad::date::now` and the prelude's `get_time` are
  caught by the same two entries: a scratch call of each failed
  `cargo clippy -p shuyi-app --lib` with `disallowed method`.
- `pacing::seconds()`'s web branch allows it, with a comment naming 3068.
- `sound_probe.rs`'s 35 calls read a `seconds()` of its own: an
  `Instant` natively, the page's `Date.now()` on the web under an allow
  naming 3068. An example can't reach the crate-private `pacing`, and
  making it public for an example would add to the API. A step's
  `"wall"` is the one stamp that stays on the system's time
  (`wall_seconds()`: `SystemTime` natively, `Date.now()` on the web
  under an allow), since `capture.py` sets it against the recording's
  `time.time()` to find the output latency. The first push gave it the
  monotonic clock, and the sound gate's Windows latency came out about
  1.8e12 ms.
- **Deviation:** two more readers were allowed than the ticket's one:
  `now_ms` in `crash.rs` and `unix_ms` in `sessions/web.rs`, the web
  build's wall-time stamps (a crash's time, a saved session's), which
  want the system's time, not a frame clock.
- **Deviation:** CI's workspace clippy gate never builds `sound_probe`
  (it needs the `sound-probe` feature), so the guard would not have
  read it. `sound-parity.yml`, which runs when the probe changes and
  belongs to the sound chain (give-up removes it whole), now runs the
  probe's clippy natively and for the web, with and without
  `in-house-sound`.
- 3068's Scope says which allows it drops; its first acceptance
  criterion and its **Out** name the three wall-time stamps, in place
  of the audio seed, gone since 2345.

Ran: `cargo clippy --workspace --all-targets --features
shuyi-app/capture,hello-grid/capture`, the wasm32 clippy of `shuyi-app`
with `capture,sound-probe` and `--examples`, and the four probe clippy
lines the workflow now runs.

Guard: the root `clippy.toml`'s `disallowed-methods` refuse
`miniquad::date::now` and `macroquad::time::get_time` in every engine
crate, natively (the clippy gate) and on the web (the wasm gate), and in
the probe (`sound-parity.yml`).
Book: none, no public item changed.
Skills: none, no schema, template, format or problem code changed; the
root `clippy.toml` is the engine's own, not a game's.
Crash: none, the stamp `now_ms` reads is unchanged; only a lint allow was added.
Guides: none, no direction, module or move.
No break. No behaviour a game sees.
Follow-ups: none
