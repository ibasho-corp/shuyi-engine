---
id: "3760"
title: "A session that waits on another's PR says so with a Waits on line, waits for the merge itself, and is woken when it merges or closes, with no one telling it"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3760 — A merge wakes the sessions that wait on it

## Context

Nick, 2026-12-04, after #822 (3282) merged and he had to tell the
session of #831 (3287), which had agreed to merge `main` once #822
landed:

> "make sure when one session is waiting for another to merge that after
> merge its notified w/o me needing to direct it... auto-fix on the PR
> doesn't also notify about merge but our mod or whatever needs to give
> the "merged" status to waiting agents"

It is the second time in two days: crew#3752's Context tells the same story
for #809 (2026-12-03). The pieces as they are:

- The `work-ticket` skill's §2 and §3 (3729) let two sessions agree
  "this one lands first, the other merges `main` after", recorded as a
  `Coordinated:` line. Nothing then tells the second one that the first
  landed.
- Claude Code's Auto-fix wakes a PR's own session with a
  `<ci-monitor-event>` for CI failures, merge conflicts and review
  comments, never for a merge (checked on #809 and again on #822). The
  PR's own session is not the one that needs to know anyway: the waiter
  is.
- A session's background command (a shell run in the background, or a
  `Monitor` until-loop) keeps running while the session is idle, and
  re-invokes the session when it exits. So a waiter can wait on GitHub
  itself, with nothing else running.
- crew#3752's planned journal (a `waits` event, a `landed` event however an
  item lands, wakes through crew#3731's push) is the whole answer for the
  orchestrator. Nick's decision of 2026-12-03 (PR #825, tickets
  3756–3758) moves the orchestrator, crew#3752 with it, to its own
  repository, Shuyi Crew, and the studio's mod to Shuyi Studio; its
  3758 carves crew#3752's engine half out to stay here. This ticket is that
  half: what a session of this repository does to wait and be woken,
  with nothing from Shuyi Crew or Shuyi Studio. A mod that wakes idle
  waiters from the desktop app's own PR monitor, the surface Nick named,
  belongs to Shuyi Studio: this ticket checks it and records what it
  found for that repository, and builds nothing of it here.

**Either order with 3769:** if 3769 is done, the `Waits on: #N` line is
written at a `waits` reply too (3769's fourth answer in §3), beside
*me too*; if not, nothing to do (3769 says a `waits` reply leads to
this ticket's line and wait).

## Nick input

None: his request above is the input.

## Scope

**In:**
- **The waiter says what it waits on:** a line `Waits on: #N` in its PR
  body, one per PR it waits on (as `Coordinated:` records an
  agreement), written when it agrees to land after another (the
  `work-ticket` skill's §3, *me too*). A waiter with no PR yet keeps the
  line in its ticket's `## Progress` section.
- **A wait on a ticket whose PR isn't open yet:** the line names the
  ticket, `Waits on: 3911`. `wait` looks its PR up by title (`gh pr list
  --state all --limit 1000 --search "[3911] in:title"`, past `gh`'s
  default of 30 results, so no newer loose match hides it: a ticket's PR
  is titled
  `[NNNN] …`, the `work-ticket` skill's §6) at the same pace of once a
  minute. GitHub's search is loose, so it keeps only a PR whose title
  starts with `[3911]` exactly; of those it takes the open one, else the
  merged one. A PR of the ticket closed unmerged is not its outcome (a
  replacement may follow) and is skipped, so it goes on looking. Once it
  finds one, it prints its number and waits on it as on a `#N` line, so
  an idle waiter still hears the landing. The waiter then rewrites the
  line `Waits on: #N`.
- **The waiter waits itself:** `cargo xtask tickets wait <N>...` asks
  GitHub for each PR's state (`gh pr view <N> --json
  state,mergedAt,mergeCommit,title`) at most once a minute, and exits
  when one is merged or closed, printing one line each: which PR, its
  title, merged (with its commit) or closed unmerged, and the next step
  (merge `main` into the branch, the `work-ticket` skill's §6; or ask
  the other session what now, for a PR closed unmerged). A session runs
  it in the background as it starts to wait; its exit re-invokes the
  session, idle or not. With no `<N>` it reads the PR numbers from the
  current branch's PR body's `Waits on:` lines, else from its ticket's
  `## Progress` (a branch with no PR yet). A line stays until its PR's
  outcome is handled (§6, below), so a line whose PR already merged or
  closed is printed at once, without waiting: nothing that landed
  between two waits is skipped. A closed PR that the waiter has reported
  to the other session but not yet settled has its line marked
  `Waits on: #N (closed, settling)`: `wait` doesn't report it again
  while it stays closed, so it goes on waiting on the others, but keeps
  asking its state, and exits to report it if it is reopened or merged (the
  waiter then drops the mark and handles it as any other line). The
  line goes once the two sessions settle what replaces the PR. It stops waiting after 7 days,
  saying so.
- **Several waits:** `wait` exits at the first PR that merges or closes,
  so the woken session handles that one (and drops its line), then
  starts `cargo xtask tickets wait` again in the background, until no
  line is left.
- **A waiter that was closed and reopened** finds its waits again: the
  `work-ticket` skill's §0 (*after a compaction, or in a new chat on an
  existing branch*) gains reading the `Waits on:` lines (the PR body's,
  else the ticket's `## Progress`) and running `cargo xtask tickets
  wait`: it reports at once each PR that merged or closed meanwhile,
  which the session handles as when woken (merge `main`; ask the other
  session what replaces a closed one), then waits on the rest. When the
  PR is opened, its body takes every `Waits on:` line not yet handled,
  a closed PR's still unsettled one included.
- **The check:** the ticket lint warns on a `Waits on: #N` line in an
  open PR's body whose #N merged or closed more than a day ago, while the
  waiting branch has no merge of `main` since: a waiter that missed its
  wake shows in the next session's gates.
- **The skills:** the `work-ticket` skill's §3 (the `Waits on:` line,
  the background wait, what a woken waiter does) and §6 (drop the line
  once `main` is merged after the PR it names, and a closed PR's line
  once the waiter and the other session settled what replaces it); `pwsh -File
  scripts/sync-agent-skills.ps1`.
- **What Shuyi Studio gets:** a section of the ADR (step 1) recording
  what the desktop app offers a mod for this (its PR monitor's merged
  state, sending a message to another session), checked on the day, so
  Shuyi Studio's ticket for a mod that wakes waiters starts from facts.

**Out (do not do):**
- A mod or a plugin, and any hook the app runs that isn't in this
  repository's `.claude/settings.json`: Shuyi Studio.
- The journal's `waits` and `landed` events, and wakes sent by another
  session: crew#3752's half that moves to Shuyi Crew.
- A schedule or a loop outside the waiter's own session (ADR-0187 §8):
  only the session that waits asks GitHub, and only while it waits.
- Auto-merge, or merging anything but `main` into the waiter's branch.
- Codex beyond what its sessions can run the same way (a background
  command that ends their wait): the ADR says whether they can.

**Estimated size:** about 700 lines (code 300, tests 250, docs 150),
doubled from the steps.

## Implementation steps

1. Check, on the day: a background `cargo xtask tickets wait` re-invokes
   an idle Claude Code session when it exits; what Codex's sessions do
   with one; what the desktop app offers a mod (for Shuyi Studio). Write
   the ADR (`cargo xtask next-id adr`).
2. `cargo xtask tickets wait` in `crates/xtask/src/tickets/` (beside
   `conflicts` and `doubt`): the `gh` call behind a trait, so tests feed
   it answers; the minute between asks, the 7-day stop.
3. The `Waits on:` reader, shared by `wait` (no `<N>`) and the lint.
4. The lint's warning (step *The check*).
5. The `work-ticket` skill's §0, §3 and §6; sync the loaders.
6. A trial: two sessions, one waiting on the other's PR with `cargo
   xtask tickets wait` in the background; merge the PR; the waiter
   merges `main` with no message from Nick. Record it in the completion
   notes.

## Acceptance criteria

- [ ] An ADR records the wait, what Codex does, and what the desktop app
      offers Shuyi Studio's mod.
- [ ] An idle waiter running `cargo xtask tickets wait` in the
      background is re-invoked within two minutes of the PR merging, and
      merges `main` with no one sending it anything: the trial of step 6.
- [ ] `wait` prints one line per PR that merged or closed (or, marked
      `(closed, settling)`, reopened), exits only then (or after 7
      days), and asks GitHub at most once a minute:
      tests with a fed `gh`.
- [ ] A PR closed unmerged ends the wait, saying so.
- [ ] A `Waits on: 3911` line, for a ticket with no PR yet, finds the
      PR once it opens and waits on it, with the waiter idle.
- [ ] The lint warns on a missed wake, and not on a waiter that merged
      `main` after the PR it named.
- [ ] The `work-ticket` skill's §0, §3 and §6 say how to wait and what
      to do when woken, and `scripts/sync-agent-skills.ps1 -Check`
      passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the `Waits on:` reader (one line, several, none, in a code
  block, in `## Progress` with no PR, a ticket's id in place of a PR's);
  a wait on a ticket whose PR opens later, fed by a fake `gh`; a search
  that also returns `[39110] …` and a title naming `[3911]` later on,
  both ignored; a ticket whose only PR closed unmerged, still waited
  on until its replacement opens; the wait's clock (one ask a
  minute, the 7-day stop); a no-argument wait whose lines name a PR
  already merged or closed prints it at once and doesn't wait; one whose
  only closed PR is marked `(closed, settling)` waits on the others,
  and exits to report that PR when it is reopened or merged.
- Integration: `wait` fed an open PR that later merges, one that
  closes, two of which one merges: the lines printed and the exit.
- The lint: a missed wake warned, a handled one not.
- Trial: step 6, by hand, in the completion notes.

## Completion notes
