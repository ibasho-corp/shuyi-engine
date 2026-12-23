---
id: "2663"
title: "shuyi-server has a testing feature: a server on a free port and a WebSocket client that every server test uses"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2663 — shuyi-server has a testing feature: a server on a free port and a WebSocket client that every server test uses

## Context

A test of a server starts it on a free port of 127.0.0.1 on its own
thread, links a WebSocket client, says hello, reads frames, and stops it.
That code is written three times:

- `crates/server/tests/it/common.rs`: `Running` (`:29-127`),
  `connect_with` and `connect` (`:131-150`), `say` (`:172`), `next_frame`
  (`:180`), `play` (`:214`);
- `examples/trails/tests/server.rs`: `Running` (`:38-75`), `connect`
  (`:78`), `send` (`:93`), `next_frame` (`:101`);
- `crates/server/tests/signals.rs:23-36`: the start and the handshake
  inline.

The copies have drifted. `common.rs`'s `Running` gives a stop 4 seconds
(`STOP_LIMIT`) and joins the thread when dropped. Trails' `stop` joins
with no limit, so a server that hangs on its stop hangs the test, and its
drop leaves the thread running.

More server tests are planned: sign-in, the shared world, its crash test,
a certificate's reload, and `delve-server`'s end-to-end test, which is in
another package and can't see `tests/it/common.rs`. Each would write the
same part again. A game with its own server binary has the same need, and
nothing to use.

`shuyi-net` already solves this for its room game: a `testing` feature,
off by default, which its own tests turn on with a dev-dependency on
itself (`crates/net/Cargo.toml:36, 75`).

## Nick input

None.

## Scope

**In:**
- A feature `testing = []` on `shuyi-server`, off by default, and a module
  `shuyi_server::testing` behind it, documented as `shuyi_net`'s
  `room::testing` is:
  - `Running`, with `addr`, `start(config, game)` for any `RoomGame + Clone
    + Send + 'static`, `stop()`, and the drop that joins within
    `STOP_LIMIT`;
  - `Ws`, `PATIENCE`, `connect(addr)`, `connect_with(addr, headers)`,
    `say(ws, &ClientMsg)`, `next_frame::<G>(ws)` and `play::<G>(ws, made)`.
- The three test programs use it, and their copies go.
- It needs no new crate: `tokio`, `tokio-tungstenite` with `handshake` and
  `futures-util` are dependencies of `shuyi-server` already, with the
  features this code uses (`crates/server/Cargo.toml:32-38`).

**Out (do not do):**
- The log capture (`LINES`, `Capture`, `logged`), `get`, `stats`,
  `refusal`, `connect_small`, `ends` and `Loud`: they test `shuyi-server`
  itself and stay in `tests/it/common.rs`.
- One `follow` for both: trails' sends the bot's input, checks each hash
  against its own sim and drains its buffer. The two share too little.
- How long these tests run (3944).
- The server tests that other tickets plan. They find the module in the
  crate's docs.

About 80 to 100 lines fewer net, an estimate: 85 from trails and 20 from
`signals.rs`, less the feature's docs. The gain that counts is the tests
not yet written, about 100 lines each.

## Implementation steps

1. `crates/server/Cargo.toml`: the feature with its comment,
   `features = ["testing"]` under `package.metadata.docs.rs`, and the
   dev-dependency `shuyi-server = { path = ".", features = ["testing"] }`,
   as `crates/net/Cargo.toml:75` has it.
2. `crates/server/src/testing.rs`: move the code from `common.rs`,
   without the logger. Failures panic with what was awaited, as now. Each
   public item has a doc, and the module's doc an example that starts
   `room::testing::Dots`, links, plays and stops.
3. `tests/it/common.rs`: a server's own logger is installed when none is
   set, so the capture must come first. Keep one function,
   `serve(config, game) -> Running`, that sets the capture and then calls
   `Running::start`, and use it in place of the 17 `Running::start` calls
   of `tests/it/`. `connect_small` keeps its own socket.
4. `tests/signals.rs` stays a program of its own, because the signal goes
   to the whole process. It uses `Running::start`, `connect`, `say` and
   `next_frame`, and `stop()` for the last wait. It must still prove that
   the signal alone stopped the server: check that every link closed
   before calling `stop()`, whose `shutdown` would otherwise hide a signal
   that did nothing.
5. `examples/trails/Cargo.toml:101`: the dev-dependency gains
   `features = ["testing"]`. `tests/server.rs` drops lines 24 to 117 but
   for `STEPS` and `trails()`.
6. `crates/xtask/src/api.rs:257`: `shuyi-server`'s features become
   `Features::Only(&["testing"])`, with the comment above it.
   `tools/exhaustive.ron` gains `Running` under `private`, with its
   reason, if the check asks.
7. `docs/repository.md` or the crate's docs, whichever the docs map names,
   says that a game's server test starts here.

## Acceptance criteria

- [ ] `rg -n "struct Running" crates examples` finds one definition.
- [ ] The same test names pass in `shuyi-server` and `trails`, compared by
      `cargo test -- --list` before and after.
- [ ] Guard: `examples/trails/tests/server_deps.rs` also fails when the
      server build turns `testing` on (`cargo tree -e features`), so the
      test code can't reach a shipped server.
- [ ] A server that never stops fails trails' test within `STOP_LIMIT`
      (checked once by hand with a `stop` that forgets `shutdown`, then
      put back; the notes say what it printed).
- [ ] With the `SIGTERM` left out of `signals.rs`, its test fails (checked
      once, on Linux or in CI).
- [ ] `Cargo.lock` gains no package.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the clippy and tests of `shuyi-server` and `trails` pass locally.

## Tests required

- Integration: the existing tests of the three programs, through the
  shared module.
- Doc: the module's example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
