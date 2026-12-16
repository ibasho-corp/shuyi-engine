---
id: "3997"
title: "The agent eval's run counts no zombie as a process left, its container reaps, and the agent's user is refused upload/ and staging/ before it starts"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3997 — The agent eval's run counts no zombie as a process left, its container reaps, and the agent's user is refused upload/ and staging/ before it starts

## Context

3987 runs the agent eval (2525) by hand for the first time. Its run 1,
[run 49643890114](https://github.com/ibasho-corp/shuyi-engine/actions/runs/49643890114),
was lost: the agent worked 13 minutes and exited, then `eval-run` said
"a process of the agent's user was left after its run". After `pkill
-KILL -u eval-agent`, `pgrep -u eval-agent` still found a process for
the two seconds `swept` retries. Only a zombie outlives SIGKILL that
long: the agent's children, orphaned when its group is killed, go to the
container's first process, and a GitHub container job's is `tail -f
/dev/null`, which reaps nothing. `pgrep` counts zombies.

The workflow runs only from `main` (`workflow_dispatch`, and the
`agent-eval` environment allows only `main`), so 3987's next run needs
this fix merged first; Nick merges each fix (his answer in 3987's
session, 2026-12-15). 3987's write probe rides here for the same reason:
its run must show it holding.

No earlier ticket fixed this (`tickets/done` searched for "zombie":
2609 and 3795 wait for their own children, another class).

## Nick input

None.

## Scope

**In:**
- The check for a process left (`Tools::left`) counts no zombie, for
  every user it is asked about: `process::running`, `ps -o stat=` with
  `Z` lines skipped.
- The run job's container gets a first process that reaps
  (`options: --init`).
- **From 3987:** `process::fenced`, before any agent starts: as the
  agent's user, a write into `staging/` and `upload/`; a file left fails
  `eval-run`.

**Out (do not do):**
- 3987's run, its record and the rest of its scope.

## Implementation steps

1. `crates/xtask/src/eval/run/process.rs`: `running(select)`, and the
   real `left` is `running(&["-u", "eval-agent"])`.
2. `.github/workflows/agent-eval.yml`: the run job's container is
   `image: ubuntu:24.04` with `options: --init`.
3. `fenced(temp, tools)`, called by `command` after `prepare`.

## Acceptance criteria

- [x] A zombie is not counted as left; a sleeping process is.
- [x] The run job's container has `--init`, and a test holds it.
- [x] A write of the agent's user into `staging/` or `upload/` fails
      `eval-run` before the agent starts (with fakes; the real refusal is
      3987's run).
- [x] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- `a_zombie_of_the_agents_user_is_not_left_running` (Linux): a killed,
  unwaited child is a zombie, and `running` says it doesn't run.
- `the_agents_container_has_a_first_process_that_reaps`.
- `a_write_of_the_agents_user_into_staging_or_upload_fails_the_run`
  (Linux).

## Completion notes

Done as the steps say. The Linux tests run in CI only (Nick's machine is
Windows); locally xtask's clippy ran for `x86_64-unknown-linux-gnu` too,
clean, and the Windows tests passed.

Guard: `a_zombie_of_the_agents_user_is_not_left_running` holds `running`,
the one line every sweep's check uses, and
`the_agents_container_has_a_first_process_that_reaps` holds `--init`;
together the class (any orphan of the agent's user, from the run or the
grade) is covered.

No break: xtask only.

Book: none, xtask's eval is no game's API.

Follow-ups: none
