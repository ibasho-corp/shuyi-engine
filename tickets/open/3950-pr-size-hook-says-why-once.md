---
id: "3950"
title: The pr-size hook says the limit's real reason, once per threshold, and says so when it can't measure
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3950 — The pr-size hook says why, once

## Context

The harness audit of 2026-12-13 (see 3945's Context), on the resource
signals an agent is shown. Claude Code runs `cargo xtask pr-size --hook`
before every `git commit`, `git push` and `gh pr create`
(`.claude/settings.json`, six entries). Three problems:

1. **The reason it gives is wrong, and it invites early stops.**
   `AGENTS.md` calls the warning "past the size a session finishes
   well", and `crates/xtask/src/pr_size.rs`'s module doc says the same.
   Ticket 2053's evidence is about review: "13 of the 15 PRs over 1,500
   lines missed mutants in CI, against 8 of the 45 smaller ones". It
   says nothing about a session's stamina. Telling an agent its session
   stops finishing well at about 1,000 lines pushes it to wrap up or
   hand off early, while `work-ticket` says finished, tested work past
   the split point is never reverted.
2. **It repeats.** Past 1,000 counted lines, every commit injects the
   same paragraph and runs `cargo xtask` (180 s timeout); a session that
   commits often reads it a dozen times.
3. **A failed measurement is silent.** `pr_size.rs`: "Any git error is
   silence: the hook never gets in the way", and the answer is empty
   when `outcome.errors` isn't. A worktree where neither `origin/main`
   nor a local `main` can be read (`base_of` falls back from one to the
   other) looks like a small PR until CI.

The limits themselves (1,000 warns, 1,500 needs the split or a `Size:`
line, CI enforces) are backed by 2053, 3503 and 3537 and stay.

## Nick input

None.

## Scope

**In:**
- The reason, in the `work-ticket` skill's §3 *Watch the size* (where
  3945 left the hook's description; `AGENTS.md` no longer describes the
  hook), the module doc and the warning: past the size reviews
  and mutation testing handle well (2053). The warning states the
  count, the threshold, what to do (the ticket's split, or a `Size:`
  line, `work-ticket` §3), and that finished, tested work stays.
- On `git commit`, the hook answers only when this commit takes the
  count across 1,000 or 1,500 (compared with the count at `HEAD`); push
  and `gh pr create` answer as today.
- When the measurement fails, the hook still lets the command run and
  answers "pr-size: couldn't measure (<error>); CI will".

**Out (do not do):**
- The thresholds, CI's `pr-size` check, or what is counted.

## Implementation steps

1. Read `pr_size.rs` (`hook_answer` and the outcome it reads).
2. Count at `HEAD` for a commit; answer only on a crossing.
3. The failure answer; the wording; the docs.

## Acceptance criteria

- [ ] No text calls the limit a session's size.
- [ ] A commit that doesn't cross a threshold gets no answer; one that
      does gets one.
- [ ] A measurement error gets a one-line answer and never blocks.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: crossing and not crossing on commit; push unchanged; an error
  answer, in `pr_size`'s tests.

## Completion notes
