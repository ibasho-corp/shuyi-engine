---
id: "4224"
title: "The attach bridge's test waits for its page to dial back in before the next attach"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4224 — The attach bridge's test waits for its page to dial back in before the next attach

## Context

`contract::attach::serve::tests::through_the_bridge_attach_gets_what_a_direct_link_gets`
(`crates/cli/src/contract/attach/serve/tests.rs`) attaches through the
bridge, waits for the bridge's log line "client went", and attaches again.
The second `attach` needs the page attached again, and the test never
waits for that: on Windows it once reached the bridge first and was
answered `SH3006` (no web page attached), as PR #929's body says (run
49186178773, `test (windows-latest)`, 2026-12-14; it passed 15 of 15
locally). In PR run 49075225528 (2026-12-13) the same second `attach`
failed (`tests.rs:304`), answered that "the web page (Toy) closed its
link": the old page's link, not yet the new one. Both runs passed on a
plain re-run (`flaky sightings`, 3958).

Since 3990 the Windows tests run in two legs; this test runs in `test
(windows-latest, 1/2)`, where `tools/flaky.ron` lists it, naming this
ticket (3958).

## Nick input

None.

## Scope

**In:**
- The test waits for the page to be attached again (the bridge's log
  line for a page's hello, as `wait_for` reads the others) before its
  second `attach`.
- The same race in the module's other tests that attach more than once
  through one bridge (`grep -n "attach(" crates/cli/src/contract/attach/serve/tests.rs`):
  each waits for what it needs.
- Remove the test's entry from `tools/flaky.ron`.

**Out (do not do):**
- Making `attach` itself wait for a page: what the contract answers with
  no page attached (`SH3006`) stays as it is.

## Implementation steps

1. Find the bridge's log line for a page's hello (`serve.rs`); add one if
   there is none, as the others are written.
2. `wait_for(&bridge, …)` on it before the second `attach`, and in each
   test step 1's grep finds with the same order.
3. Run the module's tests 100 times in a row on Windows (Nick's machine is
   one), with no failure.
4. Remove the entry from `tools/flaky.ron`.

## Acceptance criteria

- [ ] No test of the module attaches through a bridge before the page it
      needs is attached; 100 local runs pass (count in the notes).
- [ ] `tools/flaky.ron` has no entry naming 4224.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the module's tests, 100 runs in a row.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
