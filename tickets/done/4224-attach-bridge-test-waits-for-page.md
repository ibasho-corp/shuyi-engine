---
id: "4224"
title: "The attach bridge and the sockets its tests poll are read without a timeout, which on Windows can lose a message"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
---

# 4224 — The attach bridge and the sockets its tests poll are read without a timeout, which on Windows can lose a message

## Context

`contract::attach::serve::tests::through_the_bridge_attach_gets_what_a_direct_link_gets`
(`crates/cli/src/contract/attach/serve/tests.rs`) attaches through the
bridge, waits for the bridge's log line "client went", and attaches again.
On Windows an `attach` of it failed now and then: answered `SH3006` in
run 49186178773 (`test (windows-latest)`, 2026-12-14, PR #929), and in
PR run 49075225528 (2026-12-13) answered that "the web page (Toy) closed
its link" (`tests.rs:304`). Both runs passed on a plain re-run (`flaky
sightings`, 3958), and `tools/flaky.ron` listed the test, naming this
ticket.

The ticket first read it as the second `attach` reaching the bridge
before its page dialed back in. The page in that test never dials again:
it keeps one WebSocket for the whole test (see *Open questions*). Traced
on Nick's machine (1 failure in 44 runs, and 1 in 150), the bridge sent
the page the first `attach`'s `play` line, and the test's page never read
it, though it read the bridge's next line: a whole message lost by a read
that timed out. Each loop that polls a socket here read it with a short
timeout (the test's page 1 ms, the toy link host 1 ms, the bridge's own
pump 5 ms), and on Windows a read that times out can lose what arrives as
it ends.

## Nick input

None.

## Open questions

- Q1 [fact] Does the page in the failing test dial back in between the
  two `attach`es, for the test to wait on? | default: yes, as the ticket
  first said | settled by doc: `crates/cli/src/contract/attach/serve/tests.rs:99`
  (`PageHost::attach` dials once and already waits for "page attached:
  Toy"); a trace showed a lost `play`, and the scope is rewritten to it
- Q2 [technical] How is a socket polled, if not with a read timeout? |
  default: non-blocking for the read alone | settled by agent: the
  *Implementation steps*, step 2

## Scope

**In:**
- The bridge's pump reads the page without waiting (non-blocking for the
  read), sleeping `POLL` when nothing came, and never with a read timeout.
- The same for every other socket read in a loop that reads it again
  after a timeout: the test's page (`run_page`) and the toy link host
  (`crate::toy::link`, used by `attach`'s and MCP's tests).
- A guard: clippy refuses `set_read_timeout`, and each place that keeps a
  timeout (the read that times out is the last) says why in its `expect`.
- Remove the test's entries from `tools/flaky.ron`.

**Out (do not do):**
- Making `attach` itself wait for a page: what the contract answers with
  no page attached (`SH3006`) stays as it is.

## Implementation steps

1. Trace the failing test to find what was lost, and where.
2. `read_now` in `serve.rs` for the pump and the test's page; `now` in
   `toy/link.rs` for the toy host's reads and its peek.
3. `std::net::TcpStream::set_read_timeout` and `UdpSocket`'s in
   `clippy.toml`'s `disallowed-methods`, with an `expect` at each place
   left.
4. Run the module's tests 100 times in a row on Windows (Nick's machine is
   one), with no failure.
5. Remove the entries from `tools/flaky.ron`.

## Acceptance criteria

- [x] No socket the bridge or the module's tests poll is read with a
      timeout; 100 local runs pass (count in the notes).
- [x] `tools/flaky.ron` has no entry naming 4224.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the module's tests, 100 runs in a row.

## Completion notes

What was done:

- Reproduced on Nick's machine (Windows 11): 1 failure in 150 runs of the
  module, then, traced, 1 in 44. The trace showed the bridge sending the
  page `play`, and the page reading only the `detached` after it; the
  first `attach` then waited 10 s for `play`'s answer (`SH3006`, "didn't
  answer in 10 s").
- `serve.rs`: the pump reads the page with `read_now` (the socket
  non-blocking for the read alone, `None` when nothing came) and sleeps
  `POLL` (5 ms) when nothing came; it keeps its write timeout. The test's
  page (`run_page`) uses the same `read_now`.
- `toy/link.rs`: the host reads its client, and peeks the old client at a
  new connection, through `now` (non-blocking for the read alone); the
  client's socket has no read timeout left.
- `clippy.toml` refuses `TcpStream::set_read_timeout` and
  `UdpSocket::set_read_timeout`. The places that keep one, each where the
  read that times out is the last, say why in an `expect`: the bridge's
  first bytes and hello (`connection`), its taking the timeout off a
  client (`client`), its refusal (`refuse`), `attach`'s client
  (`Connection::ask`: a timeout is `LINK_LOST`, which ends an MCP session
  too), the preview server's and the book pad's request, and the tests'
  failsafes (`give_up_after` in the module's tests, `connect` in
  `shuyi-app`'s link tests, `http` in the `preview` integration test).
- Removed the two `tools/flaky.ron` cells of the test.
- 300 runs in a row of the module's 17 tests (`shuyi_cli-*.exe
  contract::attach::serve::tests`), on Nick's machine, after the fix: 0
  failures (before: 2 in 194).

Deviations:

- The ticket (written today, from the CI log alone) read the failure as a
  missing wait for the page to dial back in. The page never dials again,
  and the test already waits for it to attach; the cause was a lost
  message. Title, heading, context, scope and steps were rewritten to it
  (*Open questions*).
- The fix is in the shipped bridge (`attach --serve`) too, not only its
  tests: its pump polled the page the same way.

Coordinated: 4226, 3385, 4223, 4202, 3363 told of the files (after the code, before the PR); no overlap but `tools/flaky.ron`, where 4223's cells sit next to the ones removed here

Behaviour: shuyi-cli: `shuyi attach --serve` reads the page without a read timeout: on Windows an answer the page sent could be lost, and `attach` waited 10 s for it (`SH3006`); the page's messages may now wait up to 5 ms more to be passed on.

The game, searched (`gh search code --repo ibasho-corp/visions-of-shuyi`):
`attach --serve` is in its `docs/playtesting.md`, which the `Behaviour:`
line covers; `set_read_timeout` has no hit, and `clippy.toml`
is the engine's alone.

Book: none, no public API, format or problem code changed; the bridge's book page says nothing of how it reads the page.

Skills: none, no schema, template, format or problem code changed.

Guard: `clippy.toml`'s `disallowed-methods` refuses `set_read_timeout` on every TCP and UDP socket of the workspace; a place that keeps one needs an `expect` saying the read that times out is the last, and the loop that polled with one fails clippy.

Follow-ups: none
