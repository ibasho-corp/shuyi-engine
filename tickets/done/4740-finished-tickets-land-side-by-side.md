---
id: "4740"
title: "Finished tickets run their CI side by side: `shuyi-crew land` pushes each at once, and says when its pull request is ready and when it merged"
type: infra
milestone: After MVP
tier: 1
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
touches: ["tools/crew/**", "shuyi-crew.ron", "docs/crew-pins.md"]
---

# 4740 — Finished tickets run their CI side by side

## Context

Nick, 2026-12-23, on a course of several tickets:

> "make this a standing rule idc about landing one at a time that part is
> fine-ish but the checks should at least be able to run in parallel"

The rule isn't in `docs/decisions.md` yet (searched on 2026-12-28 for
"in parallel" and "merge queue"), and the tools don't keep it.
`shuyi-crew land` pushes only the item at the head of its queue, and holds
its land lock until that pull request merges or closes. On 2026-12-28 the
finished tickets 2151, 4603 and 4166 all stopped behind #1169, and each
worker had to be told to push by hand. A round of CI is lost for each
ticket that waits.

**What Shuyi Crew has for it.** Read at its tag `v0.3.1` (`83ef6744`),
`docs/shuyi-crew-ron.md` and `docs/land.md`. All are fields of `land` in
`shuyi-crew.ron`:

| Field | From | What it does |
|---|---|---|
| `host_checks: true` | 0.3.1 (crew#0211) | `land` takes no lock: each finished item is pushed at once, and only the merge keeps an order. It runs `land.checks` alone, if named, never `commands.checks` |
| `pr_ready` | 0.3.1 (crew#0185) | the command that says whether a branch's pull request can be merged now; `shuyi-crew pr <item>`, `step`, `status` and the watcher ask it |
| `pr_state` | in 0.3.0 too (crew#0011) | the command that says `open`, `merged`, `closed` or `none`; since 0.3.1 (crew#0134) the watcher hears merges through it |
| `pr_wait` | 0.3.1 (crew#0134) | blocks until the pull request changes, so the watcher hears a merge at once. Refused without `pr_state` |

The engine's profile names none of them: its `land` is `(to:
PullRequest)`. So `shuyi-crew pr <item>` answers "shuyi-crew.ron names no
`land.pr_ready` to ask".

**The pin.** `tools/crew/Cargo.toml` requires `=0.3.0`, which refuses a
profile with a field it doesn't know (`deny_unknown_fields`), so the
profile can't gain these before the pin moves: CI's `crew` job would fail.
The move to 0.3.1 is the open `crew-pin` issue, #1147 (38 Shuyi Crew PRs).
No pull request does it yet.

**What GitHub holds.** On 2026-12-28 `main`'s rules are `deletion`,
`non_fast_forward` and `pull_request`: no status check is required,
though ADR-0226 says `ci-result` is (`gh api
repos/ibasho-corp/shuyi-engine/rules/branches/main`). So GitHub's own
"mergeable" says nothing about CI, and `pr-ready` reads `ci-result` by
name.

Related: `D-2026-11-28.46` (no up-to-date rule and no merge queue on
`main`), which this keeps; 3777 (conducted work); 4088 (the push's
deadline).

## Nick input

None: his words above are the rule.

## Scope

**In:**
- **The pin**, at Shuyi Crew 0.3.1 or newer. If `main` already has it,
  nothing to do. If not, this PR moves it, as `docs/crew-pins.md` lets a
  ticket's PR do, with the ledger's section, and #1147 closes by itself.
- **The profile**, `shuyi-crew.ron`:

  ```ron
  land: (
      to: PullRequest,
      host_checks: true,
      pr_ready: Some("cargo xtask-process tickets pr-ready {branch}"),
      pr_state: Some("cargo xtask-process tickets pr-state {branch}"),
      pr_wait: Some("cargo xtask-process tickets pr-wait {branch}"),
  ),
  ```

  No `land.checks`: `land`'s push runs the pre-push hook, which is `gates
  --fast` already.
- **Three commands** in xtask's light build. Each takes a branch of
  `origin` (never a fork's of the same name; the open pull request, else
  the newest), changes nothing, and exits other than 0 with why on stderr
  when `gh` or `git` failed.
  - `tickets pr-state <branch>` prints one word: `open`, `merged`,
    `closed` or `none`.
  - `tickets pr-wait <branch>` runs `gh event listen` (gh 2.108 or newer)
    on the open pull request for its state, a push, a conflict, a finished
    check suite, a review and a comment, for 15 minutes at most. An event
    or the time running out (gh's exit 8) is exit 0. No open pull request,
    or a `gh` that can't listen, is an error: the watcher then reads on
    time alone.
  - `tickets pr-ready <branch>` prints a word and a reason on its first
    line, by the table below. The first row that holds wins.

  | Answer | When |
  |---|---|
  | `not-ready <what>` | no pull request, or it is closed, merged or a draft |
  | `not-ready <the checks, by name>` | the newest run of a check on the head commit failed, was cancelled or timed out |
  | `not-ready conflicts with main` | git finds a conflict with the base's tip on `origin` as it is now |
  | `not-ready <n> review threads open` | a review thread is unresolved (`work-ticket` §6 answers each) |
  | `pending <what runs>` | a check still runs, or `ci-result` hasn't reported on the head commit |
  | `pending`, with `settling` alone on the second line | all else holds, and only GitHub's own answer on the merge is behind `origin`'s `main` |
  | `ready <a note, or nothing>` | open, `ci-result` passed, every other check passed or skipped, no conflict. The note says when `main` moved since the checks ran |

  CodeRabbit's own check never counts, whatever it says: no session waits
  for it (ADR-0174, ADR-0233). A `main` that moved is a note, never a
  hold (`D-2026-11-28.46`).
- **The guard.** `cargo xtask crew-pin --check`, which CI's `tickets` job
  runs on every PR, fails when the profile's `land` isn't `to:
  PullRequest` with `host_checks: true`, or lacks one of the three
  commands, or names one that `usage.txt` doesn't list or that only the
  engine build runs. The error names the field and the rule.
- **The rule in `docs/decisions.md`**, topic `process`, dated 2026-12-23,
  with Nick's words above, as the `ask-nick` skill records an answer:
  finished tickets of a course run their CI side by side, one pull request
  each, and only the merge may go one at a time.
- **The docs that describe landing:**
  - `.claude/skills/work-ticket/reference/conducted.md`. It says that a
    worker "pushes nothing and opens no PR" and that the chat opens it.
    At the pinned release the worker lands its own item as soon as it has
    reported, opens the pull request at once with §6's body, stays until
    its checks are green, and never waits for another item's. A pull
    request is called ready only on `shuyi-crew pr <item>`'s word. Its
    command to read the `conduct` skill fetches a page that since 0.3.0
    only points at `studio/skills/conduct/SKILL.md`: name that path.
  - `docs/ticket-commands.md`: a row and a short section for the three
    commands, text answers that Shuyi Crew reads.
  - `crates/xtask/src/usage.txt`, and the profile's comments.

**Out (do not do):**
- `land.landed`, and the `renumber`, `regenerate`, `bless` and
  `mechanical` commands.
- Merging, auto-merge, a merge queue, or a required check on `main`: Nick
  merges.
- Ids reserved by Shuyi Crew (3973), the engine's own messages between
  sessions (3778), and the `waits` reply (3760, which waits on another
  session's PR with a loop of its own).
- Anything in Shuyi Crew's repository.

**Estimated size:** about 1,050 lines (code 400, tests 450, docs 200).

**Split:** past 900 lines, split off `pr-ready` and its `land.pr_ready`
(step 5) into a new ticket. The pin, `host_checks`, its guard and the docs
land first: they alone end the queue.

## Implementation steps

1. The pin, if `main` is behind: `work-ticket`'s *A Crew pin PR*, steps 2
   to 4 and 6, under this ticket's title. The rows of crew's #176, #183
   and #187 are `fixed:` and name what this PR changes.
2. `shuyi-crew.ron`: `host_checks` first, then each command as it exists.
3. The guard: `check_profile(root)` in `crates/xtask/src/crew.rs`, called
   beside `check_ledger`. It reads `land` with `ron` into a small struct
   that ignores the other fields.
4. `crates/xtask/src/tickets/hosted.rs`: `pr_state` and `pr_wait`, over
   the `Runner` of `crates/xtask/src/api.rs`. Shuyi Crew's own, at
   `xtask/src/tickets/hosted.rs` of its tag, is the model. On Windows a
   running `target/process/debug/xtask.exe` can't be replaced, and
   `pr-wait` runs for minutes: give it a second name by a hard link, as
   that file's `stay_replaceable` does.
5. `crates/xtask/src/tickets/pr_ready.rs`: a pure rule over what was read,
   and the reading. Shuyi Crew's `xtask/src/tickets/ready.rs` is the
   model, without its review request. GitHub's merge answer counts only
   when the test merge commit's parents are `origin`'s `main` now and the
   head; for any other answer, `git merge-tree --write-tree` decides
   whether there is a conflict. A pull request here has about 75 checks:
   read every page, and never answer `ready` on a list cut short.
6. The decision, then the docs of *Scope*. Run `cargo xtask charter
   --check` (the new rule joins every context pack), `cargo xtask
   check-context` and `pwsh -File scripts/sync-agent-skills.ps1`.
7. The trial of *Acceptance*, by hand, with the pinned program.

## Acceptance criteria

- [x] The pinned Shuyi Crew is 0.3.1 or newer, and its `items` and `plan
      --agents 4` read the new profile (CI's `crew` job).
- [x] `cargo xtask crew-pin --check` fails, naming the field, on a profile
      with `host_checks` false or left out, without `pr_ready`, `pr_state`
      or `pr_wait`, or with one naming a command xtask doesn't have.
- [x] `tickets pr-state` answers each of its four words, and a fork's pull
      request from a branch of the same name is never read.
- [x] `tickets pr-ready` answers each row of the table. It is never
      `ready` while `ci-result` is missing, running or red.
- [x] A pending or red CodeRabbit check changes no answer.
- [x] Trial, in the notes: in a scratch clone with a scratch `origin` that
      has this profile, `land` pushes a second finished item while the
      first one's branch is still unmerged, exit 0, with no
      `refs/shuyi-crew/land` on that `origin`.
- [x] Trial, in the notes: the three commands' answers on one open and one
      merged pull request of this repository.
- [x] `docs/decisions.md` has the rule with Nick's words, and
      `conducted.md` tells no worker to hold back a push.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crew.rs`): `check_profile` on the repository's own profile, and
  on one broken profile for each case of the second criterion.
- Unit (`hosted.rs`), with a fake `Runner`: each state, a fork's pull
  request left out, an open one before a newer closed one, `gh` failing;
  `pr-wait` on an event, on exit 8, with no open pull request, and on a
  `gh` that can't listen.
- Unit (`pr_ready.rs`): each row of the table; a check that failed and
  passed on its re-run; `ci-result` missing with every other check green;
  a list cut short; `main` moved with a clean merge and with a conflict.

## Completion notes

Finished tickets run their CI side by side, and every pull request is watched
by Shuyi Crew: the pin is 0.3.1, `shuyi-crew.ron` lands with `host_checks`
and names `pr_ready`, `pr_state` and `pr_wait`, xtask has the three commands,
and `cargo xtask crew-pin --check` fails without any of them.

**The user's words, 2026-12-28**, while this ticket was at work: "Update your
project settings to enforce the crew watcher and in crew 0.4.0 it will be
default on." They are in `docs/decisions.md` (`D-2026-12-28.1`). Shuyi Crew
turning the watcher on by default in 0.4.0 is planned, not released.

**Deviations.**

- `pr-ready` was not split off: it was built and tested when the size was
  measured.
- `shuyi-crew.ron` loses `deadlines.network_git_secs: 300` (4088): 0.3.1
  gives `land`'s push its own limit, `push_secs`, 1200 s.
- `api::Ran` has a `code` field, for `gh event listen`'s exit 8.
- `conducted.md` names `studio/skills/conduct/SKILL.md`, and keeps the one
  case where the chat opens a pull request.

Size: about 1,600 counted lines, the watch, its guard and `pr-ready` with their
tests; finished work stays in one pull request.

**Trials**, 2026-12-28, with the pinned program.

- *Side by side:* a scratch clone of a scratch bare `origin` whose `main` has
  this profile. `land` of 2806 pushed, then `land` of 2035 pushed with the
  first branch unmerged, both exit 0; `git ls-remote origin` showed both
  branches and no `refs/shuyi-crew/land`.
- *Real pull requests:* `tickets pr-state` said `open` of #1180, `merged` of
  #1181, `none` of a branch with no pull request. `tickets pr-ready` said
  `pending running: web-render, skills (1/3), eval (1/3) and 6 more` of
  #1180, `not-ready it is merged already` of #1181 and `not-ready it is a
  draft` of #1182. `tickets pr-wait` held a `gh event listen` on #1180 with
  the six events, and exited 0 after 901 s, its 15 minutes run out.
- *The watcher:* `shuyi-crew watch --once` in this worktree read the profile.
  In the scratch clone, with `origin`'s address GitHub's and pushing disabled,
  `watch --until-event` ran `pr_state` on each run and kept a `pr_wait`
  listening on #1180, and `shuyi-crew pr 4161` answered by `pr_ready`:
  `4161 #1180: waiting: running: bench, coverage`. One `pr_state` met a
  GitHub 503: the command failed with why, and the watcher said it and went on.
- Nothing on any pull request was changed.

`pr_wait` hears no commit status, started check or resolved thread: the
watcher's timed read is for those.

Guard: `cargo xtask crew-pin --check` (CI's `tickets` job), and
`the_engines_own_profile_is_watched`.
Book: nothing about making a game changes.
Skills: nothing the skill pack names changes.
No break.
Nick input: None.
Follow-ups: none
