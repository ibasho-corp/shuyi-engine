---
id: "4237"
title: "The tests that need an address nothing listens on hold their port instead of dropping it"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4237 — The tests that need an address nothing listens on hold their port instead of dropping it

## Context

CI's `coverage` job on #1060 (run 50463390359, 2026-12-19) failed in
`shuyi-cli`'s
`mcp::attached::tests::start_with_a_link_says_why_it_cant_attach_with_the_codes_of_attach`
(`crates/cli/src/mcp/attached/tests.rs:174`): `left: "SH0004"`, `right:
"SH1005"`. The test binds `127.0.0.1:0`, reads the port, drops the
listener, and expects a link to that port to find no build (`SH1005`).
Between the drop and the connect, another test running in parallel can
bind the same port: here a link host answered, with another token
(`SH0004`). The PR changed nothing under `crates/cli/src/mcp`; it is the
first sighting (`cargo xtask fix key`: `test-d37131fb324b`).

The class: every test that drops a listener to get "a port nothing
listens on". `git grep -n -B2 'drop(free)' -- crates` finds two:

- `crates/cli/src/mcp/attached/tests.rs:170-174`;
- `crates/cli/src/contract/attach/tests.rs:241-243`
  (`no_build_listening_is_a_setup_to_fix`).

## Nick input

None.

## Scope

**In:**
- An address that refuses a connection and that no other test can take
  while the test runs, shared by both tests (a helper in the crate's
  test support): for example a socket bound to the port and kept open
  but not listening (with `socket2`: `cargo tree -i socket2` says
  whether the lock has it; as a new dev-dependency of `shuyi-cli`, its
  license is checked against ADR-0002 §8 first), or a listener kept open whose
  accepted connections are closed at once, if the link's code reports
  that as `SH1005` too.
- Both tests use it.
- A guard: a test of the crate (or a `cargo xtask` check) that fails a
  test file binding a listener and dropping it to find a free port.

**Out (do not do):**
- A `tools/flaky.ron` entry: the race is understood and fixed here.
- Changing the codes the link answers.

## Implementation steps

1. Write the helper and read what the link's connect answers on it, on
   Linux, Windows and macOS.
2. Use it in both tests.
3. Add the guard.

## Acceptance criteria

- [x] Neither test drops a listener to find a free port.
- [x] Guard: a check fails a test that binds a listener and drops it to
      find a free port, and passes on the repository.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The two tests, run many times in parallel with the crate's other
  link tests (`cargo test -p shuyi-cli attach -- --test-threads 32` in a
  loop), pass every time.

## Completion notes

- `crates/cli/src/test_port.rs`: `Refused`, a socket bound to a free
  port of `127.0.0.1` with `socket2`, held and never listened on. A
  connect to it is refused, and no other socket can bind its port while
  it lives (it sets no `SO_REUSEADDR`). Like `test_exe.rs`, it names
  nothing of its crate, so other crates' tests include it with `#[path]`.
- Both tests of the ticket use it. On Windows the link's connect answers
  it with `SH1005`, as it did a dropped port; Linux and macOS answer a
  bound, unlistened port with a reset, so the connect fails there too
  (CI's jobs run both tests on each).
- `crates/cli/src/test_port_guard.rs`:
  `no_test_drops_a_listener_to_find_a_free_port` reads every Rust file's
  test code (found as `test_exe_guard` finds it, whose walk it reuses)
  and fails a listener whose address is read straight off its bind (a
  temporary, dropped at once), or one a `let` binds whose only uses read
  its address and drop it, the address used after the drop. A listener
  dropped at a test's end after serving, or kept, passes.
- Tests run: `cargo test -p shuyi-cli attach -- --test-threads 32`, 30
  times in a loop: 30 passed. `cargo test -p shuyi-app --test net` and
  `cargo test -p shuyi --features app --test net` pass on Windows.

Deviations:
- The class was wider than the ticket's `git grep 'drop(free)'`: the
  guard found three more tests that read a port off a temporary listener
  (dropped at once) and then expect a refusal:
  `crates/app/tests/net.rs`'s
  `a_port_that_refuses_is_refused_within_the_timeout` and
  `a_timeout_past_what_the_clock_holds_still_connects`, and
  `crates/shuyi/tests/net.rs`'s
  `a_refused_connect_is_disconnected_as_refused`. They hold a `Refused`
  now too, so `socket2` is a dev-dependency of `shuyi-app` and `shuyi`
  as well (not on wasm32, where those tests don't build), besides
  `shuyi-cli`.
- `socket2` (MIT OR Apache-2.0, ADR-0002 §8) was already in the lock
  through `tokio`, at 0.6.5; no default features.

Book: none, no public item changed: a test helper and test files only.
Skills: none, no schema, template, format or problem code changed.

No break. Nothing a game sees changes: only test code.

Nick input: none.

Guard: `test_port_guard::no_test_drops_a_listener_to_find_a_free_port` reads every Rust test file under crates/, examples/, templates/ and fuzz/

Follow-ups: none
