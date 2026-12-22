---
id: "3572"
title: "A session claims its ticket with a git ref before it has a PR, and tickets ready and tickets conflicts treat a claimed ticket as running"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3564", "3569", "3571", "3914"]
nick_input: none
completed:
---

# 3572 — Claims before a PR exists

## Context

Between choosing a ticket and opening its PR, a session is invisible:
`status: in-progress` is never pushed (0 open tickets have it), and
`tickets ready` (3514) and `tickets conflicts` (3568) see only open
PRs. Two sessions can pick one ticket, or two that conflict.
xtask's `refs` (`crates/xtask/src/refs.rs`, 3564; moved from `shuyi-cli`
by 3963) is a compare-and-swap
ref helper; a claim is `refs/shuyi/claims/NNNN` on `origin`.

**From 3564 (done):** `refs::create(root, name, owner)` pushes the ref at
a commit of the empty tree whose message has an `Owner:` line
(`<owner>/<repo>:<branch>`), and answers `NotCreated::Lost` when the ref
exists (or the push is up to date) or `Refused(reason)`;
`refs::reserved(root, prefix)` lists the refs, `refs::owners(root, refs)`
reads each one's owner, and `refs::delete(root, name, own)` leases on its
commit. The pre-push hook skips a push to `refs/shuyi/*`, so a claim runs
no gate. `next-id` names the owner from `origin`'s repository and the
current branch (`ids::checkout_owner`), which a claim can reuse.

**From the retro of PRs #720–#830 (2026-12-04):** a claimed ticket
holds other tickets back through 3568's `apart`, whose priors nothing
has measured yet. 3571's backtest measured them.

**From 3571 (done):** `tickets conflicts` marks an `apart` `trusted`
(`trusted: true` in its JSON, `apart (trusted: …)` in its text) by
`tools/conflict-precision.ron`, which `cargo xtask conflict-report
--write-precision` writes. On the report to 2026-12-05 (1,496 replayed
pairs, 219 conflicted) no kind reached 500 permille (`Exclusive` 130 over
169 pairs held apart, a word 178 over 28, the score 178 over 285), so no
`apart` is trusted today and the `work-ticket` skill switches on none.

**Waits for 3914:** its verdict retires, rescopes or keeps this ticket;
Shuyi Crew's pinned program already has `plan --agents <n>` and `claim`
(its `docs/shuyi-crew-ron.md` at `92715055`).

## Nick input

None.

## Scope

**In:**
- `cargo xtask tickets claim NNNN` (the ref at a commit made for the
  claim, as 3564's `refs` makes one, refused when it exists or the
  push reports it up to date, naming the holder's branch from that
  commit's message, ADR-0187 §1) and `tickets
  release NNNN`.
- `tickets ready` skips a claimed ticket; `--parallel` and `tickets
  conflicts --open` treat a claimed ticket as running, with its predicted
  footprint (3567) until its PR has a diff.
- Stale claims: a claim whose ticket is in `done/` on `origin/main` is
  deleted by the next `claim`; one older than three days with no PR is
  listed as stale and not counted, with a warning.
- The `work-ticket` skill: claim in §2 before the branch's first push;
  release is not needed (done or stale claims are ignored).
- Keep the claim's decision a pure function a model can call: at most
  one worker holds a claim, up to date counts as lost, a release never
  deletes another's ref. Shuyi Crew's protocol checks (crew#3739) may
  model it from that function; nothing here waits on them.

**Out (do not do):**
- Claims on files during a run: crew#3703.
- Anything in Shuyi Crew: claims stay the engine's, in `crates/xtask`
  (decision of 2026-12-03). Shuyi Crew may copy their logic (3758), and
  nothing here waits on it.

## Implementation steps

1. `claim`, `release` and `claims(root)` in a new
   `crates/xtask/src/tickets/claims.rs` on `crate::refs`.
2. `ready.rs` and `conflicts.rs` read `claims`.
3. Staleness by the ref commit's date (`git log -1 --format=%ct`).
4. `main.rs`; the skill; `sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] A second `claim` of one ticket fails, naming the first's branch.
- [ ] A claimed ticket is not listed by `tickets ready`.
- [ ] A claimed ticket holds a ready ticket in `--parallel` only on a trusted `apart`; an untrusted `apart` lets it join, as 3569 says.
- [ ] A claim on a done ticket is deleted by the next `claim`.
- [ ] A four-day-old claim with no PR is listed stale and not counted.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a bare repository as the remote, two clones; each case
  above, no network.

## Completion notes
