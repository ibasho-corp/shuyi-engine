---
id: "4245"
title: "A test's port that refuses a connection refuses it on macOS too"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4245 — A test's port that refuses a connection refuses it on macOS too

## Context

Three network tests fail on `test (macos-latest)`, each with a link that
ends `TimedOut` where the test expects `Refused` (run 50664367868, job
156334139975, on 4243's pull request, #1091, at `e1aa76c5a`):

- `shuyi-app::net a_port_that_refuses_is_refused_within_the_timeout`
  (`crates/app/tests/net.rs:218`: `[Closed(TimedOut)]`, not
  `[Closed(Refused)]`), shared-failure key `test-26682bbcb72c`;
- `shuyi-app::net a_timeout_past_what_the_clock_holds_still_connects`
  (`crates/app/tests/net.rs:249`, the same), key `test-7fdd186b20f8`;
- `shuyi::net a_refused_connect_is_disconnected_as_refused`
  (`crates/shuyi/tests/net.rs:141`: `reason: TimedOut`, not `Refused`),
  key `test-5d1f7bde6628`.

All three take their address from `Refused` (`crates/cli/src/test_port.rs`,
ticket 4237, #1067): a TCP socket bound to a port of `127.0.0.1` that
never listens. Its doc says "Linux and macOS answer it with a reset".
The macOS runner doesn't: the connect gets no answer and the client's
connect timeout ends it. On Linux and Windows the three pass.

Why 4237's fix let it through: it merged on 2026-12-19, after 4233 had
broken the macOS leg before its tests (`scripts/install-tool.sh`'s
`sha256sum --check`, fixed by 4243), so no run on macOS reached these
tests, on its pull request or on `main`. 4237's notes say the tests
passed on Windows. 4243's pull request is the first run to reach them.

Nobody holds the three keys (`cargo xtask fix who <key>`, 2026-12-20).
Claim them before the work (`run-gates`' `reference/shared-failures.md`).

## Nick input

None.

## Scope

**In:**
- `Refused` gives an address whose connect is refused at once on Linux,
  Windows and macOS, and still holds its port against the other tests
  running in parallel (4237's reason for it). Read what macOS does with
  a connect to a bound socket that doesn't listen in its own
  documentation and sources before choosing (`work-ticket` §3, *A
  platform backend*); ways to look at: a listener whose backlog is
  full, a listener closed by the test's own side with the port kept by
  another means, or a small thread that accepts and resets.
- `test_port.rs`'s doc says what each system does, as measured.
- Every user of `Refused` (`crates/app/tests/net.rs`,
  `crates/shuyi/tests/net.rs`, `crates/cli/src/contract/attach/tests.rs`,
  `crates/cli/src/mcp/attached/tests.rs`) passes on the three systems.

**Out (do not do):**
- Changing what `WsClient` or the transport report for a real refusal or
  a real timeout: the tests' expectation (`Refused`) stays.
- Going back to a port read off a dropped listener
  (`test_port_guard::no_test_drops_a_listener_to_find_a_free_port`
  fails it).
- Skipping the tests on macOS, or a `tools/flaky.ron` entry: they fail
  every time.

## Implementation steps

1. Claim `test-26682bbcb72c`, `test-5d1f7bde6628` and
   `test-7fdd186b20f8`.
2. Reproduce on a macOS runner (Nick's machine is Windows): the pull
   request's own `test (macos-latest)` leg runs when it changes
   `crates/app/**` (`scripts/ci-changes.sh`), which the tests' files do.
3. Change `Refused` in `crates/cli/src/test_port.rs` so a connect to its
   address is refused on macOS too, keeping the port held.
4. A test of `Refused` itself, in `shuyi-cli`: a `TcpStream::connect` to
   its address fails with `ConnectionRefused`, within a second, and a
   second socket can't bind its port while it lives. It runs on the three
   systems of the `test` job.

## Acceptance criteria

- [ ] `test (macos-latest)` passes on the pull request, the three tests
      above among its tests.
- [ ] A test fails if a connect to `Refused`'s address isn't refused
      within a second, on each system the `test` job runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Refused` refuses a plain TCP connect at once and holds its
  port.
- Integration: the three failing tests, unchanged in what they expect.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
