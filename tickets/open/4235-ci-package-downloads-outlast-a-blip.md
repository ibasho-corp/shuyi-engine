---
id: "4235"
title: "CI's downloads by apt-get, pip and Playwright outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4235 — CI's downloads by apt-get, pip and Playwright outlast a runner's network blip

## Context

4232 gave every downloading `curl` in a workflow's `run:` retries that
wait six minutes after any error, and 4233 extended `cargo xtask
check-workflows` rule 9 (`crates/xtask/src/workflows/downloads.rs`) to
the scripts a workflow runs by path (`scripts_run`) and replaced
`taiki-e/install-action` with `scripts/install-tool.sh`. The rule reads
only `curl`, `wget` and `cargo deny`. CI downloads by other programs
too, none of them retried for minutes:

- **`apt-get update` / `apt-get install`**: in `scripts/setup-linux.sh`
  (and the template's copy), `tools/web-check/install-browser.sh`, and
  `run:` steps of `ci.yml`, `agent-eval.yml` and `blender.yml`
  (`git grep -n 'apt-get' -- .github scripts tools templates`). apt's
  `Acquire::Retries` is unset there; `install-browser.sh` already lets
  `update` fail with a warning, but `install` then fails on the first
  unreachable mirror.
- **Playwright's browser download**: `"$python" -m playwright install
  "$browser"` in `tools/web-check/install-browser.sh` (CI's `web-check`
  jobs, `ci.yml`'s two `install-browser.sh` steps).
- **`pip install`**: `"$RUNNER_TEMP/<venv>/bin/pip" install
  --require-hashes -r tools/<web-check|mcp-check>/requirements.txt` in
  `ci.yml` and `sound-parity.yml` (`git grep -n -- '--require-hashes' --
  .github`).

## Nick input

None.

## Scope

**In:**
- Read how each of the three retries in the versions the runners have
  (apt on `ubuntu-latest`: `Acquire::Retries`, its delay; pip:
  `--retries`, `--timeout`; Playwright: its downloader's tries), and
  give each a form that outlasts six minutes of no network, as 4232's
  curl form does: an option where the tool has one that waits long
  enough, otherwise a loop like `scripts/install-rust.sh`'s around the
  command.
- Rule 9 holds each form, in `run:` steps and in the scripts it already
  follows, with failing fixtures.

**Out (do not do):**
- `curl`, `wget`, `cargo deny`, `rustup` and cargo's own downloads:
  rule 9, rule 8 and rule 7 hold them (4232, 4231, 4226).
- `site/static/install.sh` (the players' installer).
- Retrying a whole step or job.

## Implementation steps

1. List every `apt-get`, `pip` and Playwright download in the
   workflows, the composite actions and the scripts `scripts_run`
   finds, the engine's and the template's.
2. Measure each tool's own retry and choose the form, written as a
   constant in `downloads.rs` beside `CURL_RETRY`.
3. Give each download the form.
4. Extend `check_command` in `downloads.rs` to the three programs, with
   fixtures.

## Acceptance criteria

- [ ] Every `apt-get`, `pip` and Playwright download CI runs retries for
      at least six minutes after any error.
- [ ] Guard: `check-workflows` fails one without it, in a `run:` and in
      a script a workflow runs, and passes on the repository.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: rule 9 over each program's download with and without the form,
  and over the repository.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
