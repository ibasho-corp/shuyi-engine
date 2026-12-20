---
id: "4245"
title: "A test's port that refuses a connection refuses it on macOS too"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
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

## Open questions

- Q1 [fact] What does macOS do with a connect to a socket that is bound and doesn't listen?
  | default: it drops the connect's first packet, with no reset
  | settled by doc: XNU's `bsd/netinet/tcp_input.c` (`tp->t_state == TCPS_CLOSED` goes to `drop`; no socket found goes to `dropwithreset`), quoted in `crates/cli/src/test_port.rs:16`
- Q2 [technical] (needs Q1) How does `Refused` hold its port with no socket that macOS finds for the connect?
  | default: the bound socket is also connected, to a listener `Refused` keeps: a connected socket is found only by its own peer's packets
  | settled by agent: `crates/cli/src/test_port.rs`, the module's doc, and Scope's **In**
- Q3 [fact] (needs Q2) Does macOS give a connected socket's port to a test that binds port 0?
  | default: no
  | settled by doc: XNU's `bsd/netinet/in_pcb.c`, `in_pcbbind` ("For implicit bind (lport == 0), we always use an unused port, so REUSEADDR|REUSEPORT don't apply"), quoted in `crates/cli/src/test_port.rs:33`
- Q4 [technical] How soon is "at once" on Windows, which tries a refused connect again?
  | default: under four seconds there (about two measured), under one on Linux and macOS
  | settled by agent: `SOON` in `crates/cli/src/test_port_tests.rs`, and the acceptance criterion

## Scope

**In:**
- `Refused` gives an address whose connect is refused at once on Linux,
  Windows and macOS, and still holds its port against the other tests
  running in parallel (4237's reason for it). Read what macOS does with
  a connect to a bound socket that doesn't listen in its own
  documentation and sources before choosing (`work-ticket` §3, *A
  platform backend*). Chosen (Q2): the bound socket is also connected,
  to a listener `Refused` keeps. A full backlog drops the connect on
  every system, and a thread that accepts and resets lets the connect
  succeed first, so neither is refused.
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
   its address fails with `ConnectionRefused`, within a second (four on
   Windows, Q4), and a second socket can't bind its port while it lives.
   It runs on the three systems of the `test` job.

## Acceptance criteria

- [x] `test (macos-latest)` passes on the pull request, the three tests
      above among its tests.
- [x] A test fails if a connect to `Refused`'s address isn't refused
      within a second (four on Windows, which tries the connect again
      first), on each system the `test` job runs.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Refused` refuses a plain TCP connect at once and holds its
  port.
- Integration: the three failing tests, unchanged in what they expect.

## Completion notes

`Refused` (`crates/cli/src/test_port.rs`) is now a socket bound to its
port and connected to a listener `Refused` keeps beside it, which never
accepts. Nothing listens on the port and no unconnected socket is bound
to it, so a connect to it finds no socket and is answered with a reset
on Linux, macOS and Windows. Before, the socket was only bound: macOS
finds such a socket for the connect's first packet, sees it closed and
drops the packet (XNU's `tcp_input`), where Linux and Windows reset.
The module's doc says what each system does and what holds the port on
each, with the lines of XNU read (`tcp_input.c` and `in_pcb.c`, `main`
of `apple-oss-distributions/xnu`, read 2026-12-20).

`crates/cli/src/test_port_tests.rs` tests `Refused` itself, in
`shuyi-cli` only (the other two crates include `test_port.rs` whole):
three connects in a row each fail as `ConnectionRefused` and soon; a
second socket can't bind the port; 200 listeners bound to port 0 are
never given one of eight held ports; two of them hold two ports.

Deviations:

- "Within a second" is four seconds on Windows (Q4): it tries a refused
  connect again before it reports it, about two seconds on the loopback,
  as it did with 4237's socket. Linux and macOS keep one second.
- `test_port_guard::a_refused_address_refuses_and_keeps_its_port`
  (4237's) is gone, replaced by the tests above. It asked only that the
  connect fail, which a timeout does too, and that the standard
  library's listener can't bind the port by name. On macOS that listener
  (it sets `SO_REUSEADDR` on Unix) can bind a port a connected socket
  holds, when it names the port; a bind to port 0 is never given it.
  The new test binds a socket that doesn't set it, which every system
  refuses. No test names a port it didn't bind itself.
- The macOS evidence is the pull request's `test (macos-latest)` job:
  Nick's machine is Windows, where the tests of the three crates pass.
- The branch is based on 4243's (#1091), which adds this ticket and
  lets the macOS leg reach its tests; it wasn't on `main` at the start.

Nothing a game sees changes: the change is in a test helper, no crate's
public API, format or shipped file. No search of the game's code was
needed for a file no game builds.

Follow-ups: none
Guard: `test_port_tests::a_connect_to_it_is_refused_soon` fails on each system of CI's `test` job when a connect to `Refused`'s address isn't refused in time (every test that needs a refused address takes it from `Refused`, which `test_port_guard::no_test_drops_a_listener_to_find_a_free_port` holds)
Book: none, a test helper of the engine's own tests; no public item changes
Skills: none, no schema, template, format or problem code changes
