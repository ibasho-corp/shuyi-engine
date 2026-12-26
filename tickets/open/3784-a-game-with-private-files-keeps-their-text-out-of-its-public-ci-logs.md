---
id: "3784"
title: "A game with private files keeps their text out of its public CI logs: a failing gate names what failed, never the private text or frame"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3774"]
nick_input: none
completed:
---

# 3784 — A game with private files keeps their text out of its public CI logs

## Context

A game made with `shuyi new --set private-files=yes` checks its private
files out in CI before the gates (ADR-0111, ADR-0130), so the gates read
the real game. The gates' logs are public, as the game's repository is.
`cargo shuyi check-leaks` names places only, never the text, but the
other gates print what they found when they fail:

- `cargo test` prints a failed assertion's values, and the template's
  own tests print a frame's snapshot (`h.snapshot()`), which holds the
  game's text;
- `cargo shuyi check` prints an error's file, line and message;
- `cargo shuyi verify` (3774) prints a failed scenario's value and the
  frame as text.

So an ordinary regression on a key-bearing run can put private writing
in a public log. CodeRabbit raised it on #911 (3774) for `verify`; the
class is every gate the private-files run prints from.

## Nick input

None.

## Scope

**In:**
- Decide, in an ADR or an amendment of ADR-0130, how a run with the
  private files keeps their text out of the log while the gate still
  fails: for instance the tools' answers redacted when `shuyi.ron` has
  `private_assets` and the checkout is there (a `--private-run` mode or
  an environment variable the private-files action sets), with the
  frame and values written to a file that no step uploads; and what
  `cargo test` does there (run with `--quiet` and its output kept out of
  the log, or the gates' failures reported by name only).
- Apply it to every gate the template's `ci.yml` runs after the private
  files' checkout: `cargo test`, `check`, `check --target all`,
  `check-keys`, `lint`, `verify`.
- A guard: a template-job test that makes a private-files game, lays a
  private file with a marker string, breaks a scenario and a test on
  it, and fails if the marker reaches the step's log.

**Out (do not do):**
- The private files' checkout, caches and artifacts: ADR-0130's, done.

**Estimated size:** about 300 lines (code 150, tests 80, docs 70).

## Implementation steps

1. Read ADR-0111, ADR-0130, the private-files part
   (`templates/shuyi-default/private-files`) and the base `ci.yml`.
2. Write the ADR, then the redaction and the template's CI change.
3. The guard in the `templates` job.
4. The `shuyi-private-files` skill and the book.

## Acceptance criteria

- [ ] A failing gate on a run with the private files names what failed (the test, the scenario, the file) and never prints their text or a frame of them.
- [ ] The template job's guard fails when a private marker string reaches a gate's log.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated, or the completion notes have a `Skills:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the `templates` job's guard above.

## Completion notes
