---
id: "4056"
title: "A new game's engine-changes workflow takes the engine's notify-dependents dispatch, with the engine's commit as an input"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4056 — A new game's engine-changes workflow takes the engine's dispatch

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), the second game on the
   engine, made with `shuyi new`, which wants to hear of an engine change
   when `main` moves rather than once a week. The request is this engine
   ticket.
2. **The job:** a game made with `shuyi new` lists its
   `engine-changes.yml` in the engine's `DEPENDENT_WORKFLOWS`, and each
   push to the engine's `main` runs it.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the engine's `notify-dependents.yml` (2031,
   ADR-0045) runs `gh workflow run <file> --repo <repo> --ref main -f
   engine_sha=<sha>` for each line of `DEPENDENT_WORKFLOWS`. The
   template's `engine-changes.yml`
   (`templates/shuyi-default/base/.github/workflows/engine-changes.yml`,
   3722, 3799) has `workflow_dispatch:` with no inputs, so GitHub refuses
   that call ("Unexpected inputs provided"), and the notice becomes a
   warning in the engine's run. A game today needs its own watcher
   workflow, as Visions of Shuyi wrote (2031's Context), to be told.
   `cargo shuyi changes` already takes `--to` (`ChangesInput::to`,
   `crates/cli/src/contract/changes.rs`).
5. **An example from another genre:** any game made with `shuyi new`
   whose owner adds it to the engine's dependents: a farming game, a
   platformer.

## Nick input

None.

## Open questions

- Q1 [fact] What does the dispatch send, and does `--to` take a short sha? | default: `engine_sha`; 7+ digits | settled by doc: `.github/workflows/notify-dependents.yml`, `crates/cli/src/contract/changes.rs`
- Q2 [technical] (needs Q1) Where is the check, and how is an empty value handled? | default: a shell step; no `--to` | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] How does the template test read the input? | default: its existing YAML reading | settled by doc: `crates/cli/src/template/tests.rs`

## Scope

**In:**
- The template's `engine-changes.yml` takes an optional
  `workflow_dispatch` input `engine_sha` (a string, empty by default).
  When given, it reaches `cargo shuyi changes` as `--to` through `env`
  (never an inline `${{ }}` in `run:`, so zizmor passes), after a check
  that it is 7 to 40 hex digits; anything else fails the run naming the
  input.
- A run with `engine_sha` whose commit is past the feed's newest entry
  (the site hasn't published it yet) is not an error: it is the
  `past_feed` path the workflow already has (SH3022, ADR-0219), and the
  issue is left as it was.
- The workflow's header comment says how to add the game to the
  engine's `DEPENDENT_WORKFLOWS` (`<owner>/<repo> engine-changes.yml`),
  and that the weekly schedule stays.
- The engine's `notify-dependents.yml` comment names the template's
  workflow as a valid target.
- The test that keeps the template's workflows checked
  (`crates/cli/src/template/tests.rs`, and actionlint and zizmor over
  them) covers the new input.

- **Settled by the cold read:**
  - The input is `engine_sha`, the name `notify-dependents.yml` sends; `cargo shuyi changes --to` takes 7 hex digits or more.
  - A shell step checks `engine_sha` from `env` with a bash pattern, and passes no `--to` when it is empty.

**Out (do not do):**
- Running more often than on a dispatch and the weekly schedule.
- A pin-moving watcher in the template: the issue stays the plan, and a
  person or an agent moves the pin.
- Who is listed in `DEPENDENT_WORKFLOWS` (a repository variable, set by
  hand).

**Estimated size:** about 300 lines (code 150, tests 100, docs 50).

## Implementation steps

1. Read the template's `engine-changes.yml`, the engine's
   `notify-dependents.yml`, ADR-0045 and ADR-0219.
2. Add the input, its check and its `env` path to `--to`.
3. Update both comments, the `shuyi-upgrade` skill's section on the
   issue if it names the triggers, and the book's line on hearing of
   engine changes.
4. Run actionlint and zizmor over the template's workflows, and the
   template tests.

## Acceptance criteria

- [ ] `gh workflow run engine-changes.yml -f engine_sha=<sha>` is accepted by a game made from the template (the workflow's `on:` has the input; checked by the template test reading the YAML).
- [ ] An `engine_sha` of anything but 7–40 hex digits fails the run naming the input.
- [ ] With `engine_sha` empty, the run is the weekly run as before.
- [ ] actionlint and zizmor pass on the changed workflow.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the template test reads the input from the YAML.
- Integration: the `templates` job's made game passes actionlint and
  zizmor with the new input.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
