---
id: "4237"
title: "The tests that need an address nothing listens on hold their port instead of dropping it"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] Neither test drops a listener to find a free port.
- [ ] Guard: a check fails a test that binds a listener and drops it to
      find a free port, and passes on the repository.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The two tests, run many times in parallel with the crate's other
  link tests (`cargo test -p shuyi-cli attach -- --test-threads 32` in a
  loop), pass every time.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
