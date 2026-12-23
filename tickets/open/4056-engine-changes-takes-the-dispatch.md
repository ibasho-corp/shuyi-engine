---
id: "4056"
title: "A new game's engine-changes workflow takes the engine's notify-dependents dispatch, with the engine's commit as an input"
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
5. **An example from another genre:** any game made with `shuyi new`
   whose owner adds it to the engine's dependents: a farming game, a
   platformer.

**The notice comes before the feed.** `notify-dependents.yml` and
`pages.yml` both start on the push to `main`. The notice is one short step.
The feed holds the commit only after Pages has built the API docs, the web
examples and the tutorial's steps, and deployed (read from its steps; the
time wasn't measured). So a run started by the notice reads a feed without
the commit it was told of.

**`--to` is the wrong place for the commit.** `cargo shuyi changes --to
<sha>` answers SH3022 when the feed ends before that sha (`refuse`,
`crates/cli/src/contract/changes.rs:683`), as it does when it ends before
the game's pin. The workflow reads SH3022 as the pin's: it closes the open
issue ("ends before this game's pin") and its last step fails the run. A
`--to` older than the pin is a wrong argument (`:970`), which fails the
run too.

Amended 2026-12-22 (audit): the commit is never passed to `--to`, and the notice moves after the site's deploy.

## Nick input

None.

## Open questions

- Q1 [fact] What does the dispatch send? | default: `engine_sha`, a whole sha | settled by doc: `.github/workflows/notify-dependents.yml:50`
- Q2 [technical] (needs Q1) Where is the check, and how is an empty value handled? | default: a shell step; the weekly run | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] How does the template test read the input? | default: its existing YAML reading | settled by doc: `crates/cli/src/template/tests.rs`

## Scope

**In:**
- The template's `engine-changes.yml` takes an optional
  `workflow_dispatch` input `engine_sha` (a string, empty by default). It
  is read through `env` (never an inline `${{ }}` in `run:`, so zizmor
  passes), after a check that it is 7 to 40 hex digits; anything else
  fails the run naming the input.
- `engine_sha` is never passed to `--to`: the newest feed is always the
  right plan. The step looks for it in the fetched feed's
  `entries[].commits[].sha`. Found or not, the run is then the weekly run
  over the feed as it is. When it isn't there, a `::notice::` says that
  the site hasn't published that commit yet. `past_feed` keeps its one
  meaning: the game's own pin is past the feed.
- **The notice goes out when the feed can hold the commit.** The dispatch
  moves to a `notify` job of `pages.yml` that needs `build` and `deploy`
  and runs when either failed too (`if:` with `!cancelled()`, on `main`),
  since Visions of Shuyi's watcher uses the same notice. It names the
  `dependents` environment, which holds the token. `notify-dependents.yml`
  keeps its start by hand; its script is called from one place, not
  copied (`workflow_call`, or a script in `scripts/`). Not a
  `workflow_run` trigger, which zizmor flags.
- An amendment to ADR-0045 (§1, and "within a minute" in its
  Consequences): dependents hear after the deploy. Pages runs one build
  at a time and a waiting run is replaced by a newer one, so a commit in
  between may give no notice; the newest one does.
- The workflow's header comment says how to add the game to the
  engine's `DEPENDENT_WORKFLOWS` (`<owner>/<repo> engine-changes.yml`),
  and that the weekly schedule stays.
- The engine's `notify-dependents.yml` comment names the template's
  workflow as a valid target.
- The test that keeps the template's workflows checked
  (`crates/cli/src/template/tests.rs`, and actionlint and zizmor over
  them) covers the new input.
- **Either order with 4572** (`changes --issue`): if 4572 is done, the
  workflow has one `cargo shuyi changes --issue` step: the input's check
  and the look-up with its notice are a small step beside the fetch, and
  `engine_sha` is still not passed as `--to` (the Context says why); if
  not, write them in the shell as above, and 4572 moves the workflow's
  shell.

- **Settled by the cold read:**
  - The input is `engine_sha`, the name `notify-dependents.yml` sends.
  - A shell step checks `engine_sha` from `env` with a bash pattern, and an empty one is the weekly run.

**Out (do not do):**
- Running more often than on a dispatch and the weekly schedule.
- A pin-moving watcher in the template: the issue stays the plan, and a
  person or an agent moves the pin.
- Who is listed in `DEPENDENT_WORKFLOWS` (a repository variable, set by
  hand).

**Estimated size:** about 300 lines (code 150, tests 100, docs 50).

## Implementation steps

1. Read the template's `engine-changes.yml`, the engine's
   `notify-dependents.yml` and `pages.yml`, ADR-0045 and ADR-0219.
2. Add the input, its check, and the look-up in the fetched feed with its
   notice.
3. Extend `ci.yml`'s step *engine-changes publishes a report and stops on
   an error* (the `templates` job), which runs the workflow's own script
   over stand-ins: a feed without `engine_sha`, and a bad value.
4. Move the notice after Pages' deploy, and amend ADR-0045.
5. Update both comments, and the book's and `docs/change-feed.md`'s lines
   on hearing of engine changes.
6. Run actionlint and zizmor over the template's workflows, and the
   template tests.

## Acceptance criteria

- [ ] `gh workflow run engine-changes.yml -f engine_sha=<sha>` is accepted by a game made from the template (the workflow's `on:` has the input; checked by the template test reading the YAML).
- [ ] An `engine_sha` of anything but 7–40 hex digits fails the run naming the input.
- [ ] With `engine_sha` empty, the run is the weekly run as before.
- [ ] With a feed that ends before `engine_sha` and an open issue, the run is green, prints the notice, and updates the issue from the feed as it is: it doesn't close it (the `templates` job's step).
- [ ] No line of the workflow passes `--to`.
- [ ] `pages.yml`'s `notify` job needs `deploy`, runs after a failed build, and starts nobody from a branch other than `main`. ADR-0045 says so.
- [ ] actionlint and zizmor pass on the changed workflow.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the template test reads the input from the YAML.
- Integration: the `templates` job's made game passes actionlint and
  zizmor with the new input, and its script step covers a feed without
  the commit and a bad value.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
