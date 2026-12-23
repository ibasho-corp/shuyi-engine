---
id: "4088"
title: Shuyi Crew gives a push five minutes, so the pre-push hook fits on a busy machine
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
---

# 4088 — Shuyi Crew gives a push five minutes, so the pre-push hook fits on a busy machine

## Context

`shuyi-crew land` pushes a finished branch with a plain `git push`, so the
push runs the engine's pre-push hook, `cargo xtask gates --fast`
([ADR-0166](../../docs/adr/0166-fast-gates-locally-the-full-gates-in-ci.md)).
Shuyi Crew stops any `push`, `fetch` or `ls-remote` after
`deadlines.network_git_secs`, 60 s when the profile leaves it out. That
default was measured on pushes with no hook.

In the course of 2026-12-23 landings of 4322, 3390 and 4261 were cut off
there, some more than once, each with `timed out after 60s: git push
--quiet --atomic …`. The hook takes about 20 s on an idle machine. With
six workers building it took over a minute, and 75 s when timed alone
while another project's tests ran (34 s of that before its first gate).

A landing cut off keeps the land lock, so every finished ticket behind it
waits too.

## Nick input

None.

## Scope

**In:**
- `shuyi-crew.ron` sets `deadlines: (network_git_secs: 300)`, with a
  comment saying why.

**Out (do not do):**
- The hook, its gates, and skipping either for Shuyi Crew's push.
- A limit of its own for `land`'s push, with the hook in mind: that is
  Shuyi Crew's, and was reported there.

## Implementation steps

1. Add the field. `land` reads it from `origin/main`'s profile, so it
   holds once merged.

## Acceptance criteria

- [x] Shuyi Crew 0.3.0, the pin, reads the profile.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` passes locally.

## Tests required

- CI's `crew` job runs the pinned program on the profile, and fails on one
  it can't read.

## Completion notes

Done as scoped. 300 s is four times the slowest hook measured (75 s). The
cost: with the network down, a `fetch` or an `ls-remote` of Shuyi Crew's
also waits up to five minutes before it says so, where it waited one.

Tested: Shuyi Crew 0.3.0 reads the profile (`items`). No landing has run
with the new limit yet, as it holds only from `main`.

Book: nothing about making a game changes.
Skills: nothing the skill pack names changes.
No break.
Nick input: None.
Follow-ups: none
