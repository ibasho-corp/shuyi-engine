---
id: "3755"
title: "A failure many sessions see gets one owner: `cargo xtask fix claim` takes it on `origin`, the others wait on it, and a gate that fails names who is fixing it"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
---

# 3755 — One owner per shared failure

## Context

On 2026-12-03 `main` went red: #808 (3361) and #809 (3597) both added
`docs/targets/desktop.md`'s two edits to
`tools/sound-parity/footprint.ron`, so `cargo xtask sound-parity
give-up` (the `sound footprint` gate of `gates --fast`, and CI's
`tickets` job) failed on a clean `main`. Every session that ran the
gates hit it, and the pre-push hook refused their pushes. 3286's session
(#811) asked Nick whether to fix it. 3556's session asked Nick the same
question, and so did others. One session was already fixing it, and
nothing told the rest. Nick:

> "a lot of sessions keep asking about which session is gonna fix the
> error even tho one is already working on it … some way of aligning the
> fix w/o me manually telling every session hey wait for a diff session
> to fix"

He sketched the exchange: "is anyone fixing XX error in YY on ZZ
branch?", "no, wontfix", "ok, I will". It agrees on a single owner, and
the rest wait for that owner to say the fix merged.

What exists, and what it lacks:

- **3580** (After MVP) opens one `main-red` issue when `main`'s CI
  fails, and tells the next session to fix `main` before its ticket. It
  covers only `main`'s CI, and it has no owner: every session that
  starts would fix it.
- **crew#3752** (#813, not merged yet) plans a `landed` event that wakes the
  runs that wait on an item, however it lands. That is the "fix merged"
  half. Nothing in it says who owns a fix, and a failure is no item.
- **crew#3730**'s `reply` kinds (`overlap`, `tell_me`, `concern`, `ack`) and
  its `agree` pick an owner for a shared *resource* two runs write. A
  failure that every run sees, and none caused, has no resource and no
  thread.
- **3564**'s id reservations show the mechanism this needs: a ref on
  `origin` (`refs/shuyi/ids/<kind>/<n>`) that only one branch can push
  first, with no server of our own (`crates/xtask/src/refs.rs`, where
  ticket 3963 moved it from `ids.rs`).

## Nick input

None.

## Open questions

- Q1 [fact] Where do the ref helpers live now: `ids.rs`, as step 2 says? | default: `refs.rs` | settled by doc: 3963 moved them to `crates/xtask/src/refs.rs`
- Q2 [technical] Which runner do the commands run `git` and `gh` through, so a fake can answer them? `ids.rs` has none. | default: `api::Runner`, with a fake of `api/tests.rs`'s shape in `fix/tests.rs` (that `Fake` is private to its module) | settled by agent: Implementation steps, step 2; Tests required
- Q3 [technical] What keeps `wontfix` from accepting a failure `main` still needs fixed? | default: its reason must name a ticket's id or `tools/flaky.ron` | settled by agent: `crates/xtask/src/fix.rs`, `names_an_owner`
- Q4 [technical] When does `fix wait` on several keys return? | default: when each is resolved, or at the first one released or stale, which is then the session's to claim | settled by agent: `crates/xtask/src/fix.rs`, `wait`, and `usage.txt`
- Q5 [technical] Where does the base's run of a failed gate happen? | default: a detached worktree of `origin/main` under this checkout's `target/`, building into the same `target/`, removed after | settled by agent: `crates/xtask/src/gates.rs`, `base_keys`

## Scope

**In:**

- **A failure's key**, computed, never chosen: the gate's name, then
  what failed in it, normalised (paths' slashes, run ids, times, line and
  column numbers, temporary directories taken out), sorted, and hashed to
  12 hex digits: `sound-footprint-3fa9c1d20b7e`. A gate that runs tests
  gives one key per failed test (`test … FAILED`), so a run that fails A
  and one that fails A and B share A's key, and B is claimed apart. Any
  other gate gives one key per diagnostic the same way: an `error` line
  with its location (the `--> file` line under it, or the path the line
  names, relative to the repository), or a `cargo fmt --check` diff's
  file (`Diff in <file>`). An output with neither is one key of its whole
  normalised text. A diagnostic seen alone and beside another is one key
  in both.
  Two sessions that see the same failure compute the same keys. `cargo
  xtask fix key <gate> [--from <file>]` prints them, each with the
  normalised lines it came from, and `claim`, `who` and `wait` take
  several keys.
- **The claim**, as a ref on `origin`, `refs/shuyi/fixes/<key>`. It
  points at a commit, made by the command and reachable from no branch,
  whose message holds the owner's branch, the PR when there is one, the
  `main` commit the failure was seen on, and the reason. Pushing a ref
  that doesn't exist yet is atomic, so the first claim wins. The rest
  read it.
  - `cargo xtask fix claim <key> --why <text>`: takes it, or, if it is
    taken, prints the owner and exits with status 3 (`taken`);
  - `cargo xtask fix who <key>`: the owner, its branch, PR and age, or
    `nobody`;
  - `cargo xtask fix wontfix <key> --why <text>`: records that the
    failure is accepted for everyone, and why: a flake already in
    `tools/flaky.ron`, or a gate's known failure a ticket owns (its id is
    in the reason). Nobody waits on it. A failure on `main` that `main`
    still needs fixed is never `wontfix`: it stays claimable, and a
    session that didn't cause it claims it or waits;
  - `cargo xtask fix release <key> (--landed <sha> | --gave-up)`: the
    owner's end;
  - `cargo xtask fix wait <key>`: returns when the claim is released,
    when its fix's commit is on `origin/main`, or when it goes stale. It
    asks `origin` once a minute, and is written to run in the
    background. It prints what to do next (`git merge origin/main`, or
    `claim it: the owner gave up`).
- **A claim is renewed, or it goes stale.** Every `fix` command the
  owner runs, each push of its branch and the pre-push hook on it renew
  the claim (`cargo xtask fix renew <key>` by hand), rewriting its commit
  with the time. A claim is stale when it hasn't been renewed for 2 hours
  and its branch has no open PR, or for 24 hours whatever its PR (an open
  PR nobody pushes to doesn't hold a claim forever), or when its PR was
  closed unmerged. `who` and `wait` say so. A takeover of a claim with an
  open PR comments on that PR, naming the new owner.
- **A takeover can't race the old owner.** `claim` takes a stale claim
  over with a push that names the old claim's commit
  (`--force-with-lease=refs/shuyi/fixes/<key>:<old>`), so of two takers
  one wins, and a renewal that lands first makes the takeover fail. The
  new owner's claim names the old one. The old owner's next `fix`
  command, push or gate run sees the claim is no longer its own, says
  who has it, and refuses to `release --landed` it: the old owner stops,
  or waits as the others do. The `[shuyi-fix]` line of a takeover goes
  to the old owner too.
- **The gates say who is fixing it.** When a gate of `cargo xtask gates`
  (`--fast` too) fails, its line in the summary carries the failure's
  key, and the claim's state:
  - `fixing: <branch> (#<pr>); wait with cargo xtask fix wait <key>`;
  - `won't fix: <why>`;
  - `nobody fixes it yet: cargo xtask fix claim <key>`.

  The pre-push hook prints the same line when it refuses a push. When
  the gate fails the same way on `origin/main` (one run of the gate
  there, in a temporary worktree, only when the head's run failed), the
  line says `the base fails too`.
- **The skill.** The `work-ticket` and `run-gates` skills: a failure
  your change didn't cause is claimed or waited on, never asked of the
  user, and never fixed by two sessions. `fix who` comes first, then
  `claim`, and a `taken` means `fix wait` in the background. A session
  tells the others of its claim with one line, `[shuyi-fix] mine <key>
  on <branch>: <why>`, and of its end with `[shuyi-fix] fixed <key> in
  <sha>`. Only the sessions 3754 picks get these lines. The ref is the
  truth, and a message is a courtesy: a session that never got one still
  finds the claim.
- **Either order with 3580:** if 3580 is done, its `main-red` issue
  names the claim (the workflow comments `cargo xtask fix who <key>` for
  each failed job), and its §1 rule "fix `main` first" becomes "claim it
  or wait on its owner"; if not, nothing to do (3580 writes its issue
  and rule against this ticket's claims).
- Shuyi Crew's journal (crew#3730) may record a claim, a `wontfix` and
  a release as events of its own; nothing here waits on it.
- **From 3754 (done):** the `[shuyi-fix]` lines go to the sessions
  `cargo xtask tickets peers` prints to tell, as the `work-ticket`
  skill's §2 says. A takeover's line goes to the old owner too, whatever
  `peers` prints: a claim whose PR closed unmerged is the stale one taken
  over, and `peers` leaves that session out as `done`. Its address is the
  session on the claim's branch (the harness's list, `branch` or
  `prNumber`); when none is found, the claim's ref still tells it at its
  next `fix`, push or gate run.

**Out (do not do):**

- The "it landed" wake for a run that waits on a PR: crew#3752 (#813) plans
  it. `fix wait` reads `origin/main` itself and needs nothing of it.
- Fixing a failure automatically, or reverting the merge that caused it.
- A server, a bot or an issue tracker of our own for claims: the ref on
  `origin` is all the state.

**Estimated size:** about 900 lines (code 400, tests 350, skills and
docs 150), counted from the steps and doubled.

## Implementation steps

1. `crates/xtask/src/fix.rs`: the key (normalising and hashing, pure), the
   claim's record (its commit message, written and read), and staleness
   (pure, given the branch's last push and its PR's state).
2. The refs, over `git` and `gh` through `crates/xtask/src/api.rs`'s
   `Runner`, reading a push's answer as `crates/xtask/src/refs.rs` does: `claim` (a push of a new ref; a refused push reads the
   owner), `who`, `wontfix`, `release` (deletes the ref, or rewrites it
   to say `landed <sha>`), `wait`.
3. `gates`: each failed gate's key and claim in its summary line, and
   the base's run when the head's fails; the pre-push hook's message.
4. The `work-ticket` and `run-gates` skills, then `pwsh -File
   scripts/sync-agent-skills.ps1`.
5. The other side of the clause in 3580.

## Acceptance criteria

- [x] Given the output of 2026-12-03's failure
      (`docs/targets/desktop.md: "glibc's own libraries … is there 0
      times, not once`) from two worktrees with different paths, `fix
      key` prints the same key.
- [x] Two `fix claim`s of one key, raced against a fake `origin`: one
      takes it, and the other exits 3 naming the first.
- [x] `fix wait` returns when the claim's fix is on `origin/main`, when
      it is released, and when it goes stale, each with its next step.
- [x] A failed gate's summary line names the owner, `won't fix`, or
      `nobody fixes it yet`, with the command.
- [x] 3580 names this ticket in an **Either order** clause (3754,
      done, names it in its own).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the key's normalising (paths, ids, times, line numbers) and its
  stability, two `error: test failed` outputs of different tests giving
  two keys, one error giving one key alone and beside another, and a
  `fmt` diff's key from its file; the record's round trip; staleness at its edges (2
  hours since the last renewal, a PR open, closed, merged); a takeover
  refused when a renewal landed first.
- Unit: each command against a fake runner shaped as the `Fake` of
  `crates/xtask/src/api/tests.rs` (a push refused, a ref that exists, a
  ref gone).
- Integration: two worktrees of a scratch repository with a bare
  `origin`: one claims, the other's `claim` is `taken` and its `wait`
  returns after the first releases with `--landed`.

## Completion notes

**What was done.**

- `crates/xtask/src/fix.rs`: a failure's key (`keys`, `normalise`), the
  claim's record in its commit's message (`Record`), staleness (`stale`),
  and the commands `fix key`, `claim`, `who`, `wontfix`, `release`,
  `wait` and `renew`, over `api::Runner`; the push's answer is read with
  `refs::porcelain`, now `pub(crate)`. Every subcommand but `key`,
  `renew` and `release` renews this branch's claims first and warns of
  a takeover. `claim` exits 3 on `taken`, and prints the `[shuyi-fix]`
  line to send.
- `crates/xtask/src/gates.rs`: each gate's output is kept as well as
  shown on stderr; a failed gate's row in the summary gets each key with
  its claim's line (at most 8, then how many more), also on stderr as
  `gate <name>: …`; and the gate runs once on `origin/main` in a detached
  worktree under `target/` (removed after) to say `the base fails too`.
- `scripts/git-hooks/pre-push`: `cargo xtask-process fix renew` before
  the gates, never a refusal; the refusal names the `gate …` lines.
- The skills: `run-gates`' `reference/shared-failures.md`, which its `SKILL.md` (at its byte cap) points to;
  a line in `work-ticket` §4 pointing there (whom the `[shuyi-fix]` lines
  go to is in that reference, to keep `work-ticket` under its byte cap
  beside 3777's §1); the hooks'
  reference. `scripts/sync-agent-skills.ps1` changed no loader.
- 3580: its **Either order** clause is now **From 3755 (done)**, and its
  §1 rule is "claim it or wait on its owner".
- Checked by hand: a misformatted line made `gates --fast` print
  ``fmt | `lint` | **failed** …; `fmt-ac77dc98ea1f`: nobody fixes it
  yet: `cargo xtask fix claim fmt-ac77dc98ea1f` ``, after running `fmt`
  on `origin/main` (which passed) in a worktree it then removed; `fix
  who` and `fix renew` read the real `origin`. No claim was pushed
  there.

**Deviations.**

- The refs' helpers are in `refs.rs` (3963 moved them from `ids.rs`),
  and the commands run through `api::Runner` with a fake of `api`'s
  shape in `fix/tests.rs`, since that `Fake` is private (Q1, Q2).
- `wontfix`'s reason must name a ticket's id or `tools/flaky.ron` (Q3).
- `normalise` drops a time that starts a line, so a GitHub job log's
  lines key as a local run's: 3580's issue computes keys from those.
- A claim whose PR merged counts as landed at its merge commit, and a
  landed fix that `HEAD` has while the gate still fails is claimable
  again ("the fix … didn't hold").
- `wait` on several keys returns when each is resolved, or at the first
  released or stale (Q4).

No ADR: the claim is ADR-0187 §1's ref created by compare-and-swap, as
`next-id`'s; its record and rules are `fix.rs`'s module doc and
`usage.txt`.

Book: none, `cargo xtask fix` is the repository's own tool, not a game's.
Skills: none, the pack is for games; this changes the repository's
workflow skills under `.claude/skills/` (`run-gates`, `work-ticket`).
No break: `xtask` is not published.

Coordinated: local_1d6b52d7 (3377), local_23ff2cd2 (4220),
local_37689f0b (4212), local_df25789d (3284), local_f07c0667 (2359),
local_88e34e9f (3511), local_f79c8d40 (4044) told of the files.
Coordinated: 3511 (#1028 adds an `msrv` row to `gates.rs`' table and
three lines to `run-gates`' `SKILL.md`; it lands first, and this PR
merges `main` after it: neither hunk touches how a failed gate is
reported)
Coordinated: 3777 (both edit `work-ticket`'s `SKILL.md`: this PR §4, 3777
§1; this PR's §4 is a pointer to `run-gates`' reference, so the two fit
the file's byte cap together)

Size: 2,554 counted lines, the key, the claims and the gates' line are one
mechanism: the gates' line reads the claims, and a claim is keyed by the
gates' output, so neither half works alone; all of it was finished and
tested when the count passed 1,500.

Follow-ups: none
