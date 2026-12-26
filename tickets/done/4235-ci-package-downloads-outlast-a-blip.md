---
id: "4235"
title: "CI's downloads by apt-get, pip and Playwright outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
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

- [x] Every `apt-get`, `pip` and Playwright download CI runs retries for
      at least six minutes after any error.
- [x] Guard: `check-workflows` fails one without it, in a `run:` and in
      a script a workflow runs, and passes on the repository.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: rule 9 over each program's download with and without the form,
  and over the repository.

## Completion notes

Rule 9 of `cargo xtask check-workflows` (`crates/xtask/src/workflows/downloads.rs`)
now reads `apt-get`/`apt`, `pip` and `playwright install`, in `run:` steps,
composite actions and the scripts `scripts_run` follows, and every download
of the three CI runs carries a form that waits more than six minutes:

- **apt**: `APT_RETRY` = `-o Acquire::Retries=20`. apt 2.3.7 and later
  (`ubuntu-latest` and `ubuntu:24.04` have 2.8.3, whose `libapt-pkg` holds
  `Acquire::Retries::Delay::Maximum`) waits `min(2^(k-1), 30)` s before
  retry `k` of a transient failure (`apt-pkg/acquire-worker.cc`): 481 s.
  The default, 3 retries, waits 7 s. A transient failure is a refused or
  timed-out connection, a failed name lookup (`TmpResolveFailure` and
  `ResolveFailure`), or a 408/429/5xx.
- **pip**: `PIP_RETRY` = `--retries 12`. pip builds urllib3's
  `Retry(total=retries, backoff_factor=0.25)`, which waits 0 s, then
  `0.25 * 2^(k-1)` s capped at 120: 487.5 s. The default 5 waits 7.5 s.
- **Playwright**: its downloader tries 5 times with no wait between and no
  setting (`browserFetcher.ts`, `retryCount = 5`). The new
  `scripts/retry.sh` runs a command until it passes, waiting 15, 30 and
  then 60 s (405 s over nine tries), and `install-browser.sh` runs
  `playwright install` under it. Rule 9 passes any command run under
  `scripts/retry.sh`, and `check_retry_script` fails the script itself if
  its `waits=(…)` add up to less than six minutes.

Deviations:
- `scripts/retry.sh` is new (the ticket said "a loop like install-rust.sh's";
  a script is the form rule 9 can read).
- The `eval` job runs in SteamRT's sniper, whose apt is 2.2: it retries
  without waiting. That job now checks out once without git (the REST
  download), installs git and jq under `scripts/retry.sh`, and checks out
  again to clone. `setup-linux.sh`'s loop (both copies) now tries the
  install nine times over 405 s, not three times 10 s apart, which covers
  sniper's apt too; `setup_linuxs_apt_loop_waits_six_minutes` holds it.
- `PREFIXES` gained `as_root`, `$as_root` and `$sudo`, so the scripts' and
  the private-files action's `apt-get` are read.
- Not retried by apt's option: a `connect()` that fails at once with
  *Network is unreachable* (apt's `ConnectToHostname` makes it fatal). No
  ticket: through a blip a runner keeps its route, so the name lookup and
  the connection fail by timeout or `EAI_AGAIN`, which apt retries.
- `tools/export-check/identity.sh` and `recipient.sh` download with
  `apt-get` in the `export-linux` job's sniper container, reached through
  `export.yml`'s `check:` input and `ci.sh`'s `$here/`, which rule 9
  doesn't follow: both now install under `scripts/retry.sh`. 4238 makes
  rule 9 follow those two forms.

Sources read (main branches, for the formulas): apt
`apt-pkg/acquire-worker.cc`, `methods/connect.cc`; pip
`src/pip/_internal/network/session.py`, `cli/cmdoptions.py`, vendored
urllib3 `util/retry.py`; Playwright
`packages/playwright-core/src/server/registry/browserFetcher.ts`.

Guard: `cargo xtask check-workflows` rule 9 fails an `apt-get` download
without `Acquire::Retries` of six minutes, a `pip install` without
`--retries` of six minutes, and a `playwright install` outside
`scripts/retry.sh`, in a `run:` and in a script a workflow runs
(`an_apt_get_that_downloads_without_retries_fails`,
`a_pip_install_without_retries_fails`,
`a_playwright_install_runs_under_the_retry_script`,
`a_script_a_workflow_runs_is_read_with_the_scripts_it_runs`), and
`scripts/retry.sh` whose waits are shorter (`the_retry_script_waits_six_minutes`).
Book: none, CI's retries of its own downloads are not a game developer's subject.
Skills: none, the template's change is its CI's apt retries, which no skill of the pack teaches; `run-gates`' `reference/tickets.md` lists the new form.
No break.
Follow-ups: 4238
Coordinated: 4234 (both edit sound-parity.yml and run-gates, on different lines and files; no merge order)
Coordinated: 4049 (both bless crates/cli/src/template/plans.golden; whichever merges second merges main and re-blesses)
