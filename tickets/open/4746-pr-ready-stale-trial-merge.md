---
id: "4746"
title: "The engine moves to Shuyi Crew 0.4.1 and drops its own reading of pull requests, which called ready ones waiting"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4746 — Shuyi Crew 0.4.1 reads the pull requests itself

## Context

`shuyi-crew.ron`'s `land` names three commands of ours (ticket
[4740](../done/4740-finished-tickets-land-side-by-side.md)): `pr_ready`,
`pr_state` and `pr_wait`, `cargo xtask tickets pr-ready`, `pr-state` and
`pr-wait`.

**The bug, seen 2026-12-30 and each day since.** After a merge GitHub keeps
a pull request's trial merge on the old `main`, while it answers
`mergeable: MERGEABLE`. `judge` in `crates/xtask/src/tickets/pr_ready.rs`
then answers `pending GitHub hasn't worked out yet whether it merges`,
without end, so the owner is told to wait for something that may never come.

**Shuyi Crew 0.4.1** (released 2027-01-01) reads pull requests itself: a few
at a time (its ticket 0294), a merge within seconds (0291), a pull request
opened in a course joins it by itself (0295). Nick kept `pr_state` and
`pr_wait` only until it was out. Tried 2027-01-01 with the three lines taken
out of the profile, `shuyi-crew pr <item>` answered right in 3 seconds for a
running, a just pushed and a conflicting pull request.

So the fix is to delete our reading, not to mend it.

## Nick input

None. Nick, 2026-12-31: keep `land.pr_state` and `land.pr_wait` until Shuyi
Crew 0.4.1 is out. Nick, 2027-01-01: it is.

## Scope

**In:**
1. The pin: `tools/crew/Cargo.toml` and its lock, `=0.3.1` to `=0.4.1`, and
   a section in `docs/crew-pins.md` for 0.3.1 → 0.4.1 with a row for each
   Shuyi Crew PR between `v0.3.1` and `v0.4.1`, as its earlier sections and
   `cargo xtask crew-pin` ask.
2. `shuyi-crew.ron`: no `pr_ready`, `pr_state` or `pr_wait`. `host_checks`
   stays, and its comments say what holds now.
3. `tickets pr-ready`, `pr-state` and `pr-wait`, with `pr_ready.rs`,
   `hosted.rs`, their tests, their help and their docs: deleted, with
   whatever only they used.
4. `cargo xtask crew-pin --check`: no longer asks for the three. It keeps
   what `D-2026-12-28.1` is for, that every pull request is watched: where
   0.4.1's profile can turn the watching off, the check refuses that.
5. `docs/decisions.md`: a new rule that replaces `D-2026-12-28.1`, in the
   file's way for a replaced rule: every pull request stays watched, now by
   Shuyi Crew's own reading.

**First, compare.** List each condition `judge` holds (a draft, checks, the
`ci-result` check on the head, open review threads, a list cut short, a
conflict, `main` moved since) and what 0.4.1 does for it, from its released
source or docs. Put the table in the completion notes. A condition 0.4.1
doesn't hold that could call a pull request ready too soon is a reason to
keep only the command for it, mended as below, and to say so.
**If `pr_ready` must stay:** a clean merge by git with `MERGEABLE` or
`UNKNOWN` answers `ready`, noted as git's own; `CONFLICTING` with a clean
merge stays `pending`; a merge that couldn't be tried stays `pending`.

**Out (do not do):** any change in Shuyi Crew's repository; the ticket
lint's move there (3448).

## Acceptance criteria

- [ ] `cargo xtask crew-pin --check` passes on 0.4.1, and a test shows what
      it refuses.
- [ ] `shuyi-crew pr <item>` on this branch answers for an open pull request
      of the course without our commands (say which, and the answers).
- [ ] No text in the repository outside `tickets/done`, `docs/crew-pins.md`
      and the replaced rule names the three commands.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

`crates/xtask/src/crew/tests.rs`: the profile without the three passes, and
what the check still refuses is refused, naming it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back.)*
