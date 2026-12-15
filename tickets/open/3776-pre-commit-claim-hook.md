---
id: "3776"
title: "The engine's pre-commit hook claims the staged files with the pinned Shuyi Crew, and refuses a commit into another run's exclusive resource"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3772", "crew#3703"]
nick_input: none
completed:
---

# 3776 — A pre-commit claim hook

## Context

crew#3703 built Shuyi Crew's live state: `shuyi-crew claim --staged`
maps the staged paths to resources and refuses a commit that writes
another live run's exclusive resource, naming the holder and
`shuyi-crew release`. Its plan ran it from a pre-commit hook in the
engine's `scripts/git-hooks/`, and 3758 cut that half on the move only
because no engine hook could run Shuyi Crew then (ADR-0210 §2). Since
2026-12-12 developing the engine requires Shuyi Crew (ADR-0214 §1), so
the hook comes back here, running the Shuyi Crew the engine pins (3772).

Without the project's `resources` command (`commands.resources` in
`shuyi-crew.ron`, crew#3703's notes) each path is its own resource and a
claim is never refused; the hook still records the claims.

## Nick input

None.

## Scope

**In:**
- `scripts/git-hooks/pre-commit`: runs the pinned `shuyi-crew claim
  --staged` (the path `cargo xtask crew` prints) and refuses the commit
  when it exits 1, printing its message.
- `scripts/git-hooks/pre-merge-commit`: the same claim for a merge commit,
  which runs that hook and not `pre-commit` (`git merge --no-ff`).
- When the pinned program isn't installed, the hook refuses with the
  command that installs it (`cargo xtask crew`), as the pre-push hook
  refuses a gate that fails: Shuyi Crew is part of the setup
  (ADR-0214 §1).
- The `run-gates` skill's `reference/hooks.md`: the hook among git's hooks.

**Out (do not do):**
- The engine's `resources` command for `shuyi-crew.ron`: a ticket of its
  own once a claim needs to be refused here.
- Anything in Shuyi Crew's repository.

**Estimated size:** about 150 lines (scripts 60, tests 60, docs 30).

## Implementation steps

1. The hook, beside the post-commit and pre-push hooks.
2. Its test, on a temporary repository with a stand-in program.
3. `AGENTS.md`.

## Acceptance criteria

- [ ] A commit and a merge commit each run the pinned `shuyi-crew claim
      --staged`, and its refusal stops them with Shuyi Crew's message
      (test with a stand-in program).
- [ ] Without the pinned program, the commit is refused with
      `cargo xtask crew` named.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a temporary repository with `core.hooksPath` set to the
  hooks and a stand-in `shuyi-crew` that refuses, then accepts, for a
  commit and for a `git merge --no-ff`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
