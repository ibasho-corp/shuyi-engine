---
id: "3950"
title: The pr-size hook says the limit's real reason, once per threshold, and says so when it can't measure
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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
- The reason, in `AGENTS.md` (or wherever 3945 leaves the hook's
  description), the module doc and the warning: past the size reviews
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

- [x] No text calls the limit a session's size.
- [x] A commit that doesn't cross a threshold gets no answer; one that
      does gets one.
- [x] A measurement error gets a one-line answer and never blocks.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: crossing and not crossing on commit; push unchanged; an error
  answer, in `pr_size`'s tests.

## Completion notes

- **The reason** is review and mutation testing (2053), in
  `pr_size.rs`'s module doc (with the retro's numbers), both of its
  messages and `AGENTS.md`'s hook bullet. Past 1,000, the warning gives
  the count and the threshold; it says to split at the ticket's
  `**Split:**` point or note where it would split, that past 1,500 CI
  needs the split or a `Size:` line (`work-ticket` §3), and that
  finished, tested work stays. Past 1,500, the problem gives the same
  reason, and says that finished work lands with the `Size:` line or
  moves unchanged to a stacked PR. Nothing in the repository calls the
  limit a session's size any more (`grep -rn "finishes well"`).
- **Once per threshold.** `pr_step` tells a commit from a push or `gh pr
  create`. A command with both counts as a push. On a commit the hook
  also judges `HEAD` (`Tree::Head`: the merge base to `HEAD`, without
  the working tree, with the ticket as `HEAD` holds it) and answers only
  when the warning is new: `HEAD` had none (which also covers a `Size:`
  line the commit makes stale), or
  `crosses_a_threshold` from its count to the count of the tree the
  commit records: the
  index, or the working tree when the command stages first (`git add`,
  `git commit -a`) or names paths (`--`, `--only`, `--include`, a
  pathspec). `pr_size/command.rs` splits the command as a shell does
  (quotes, separators, redirections, a here-document's body) and lets
  `git commit`'s options consume their operands, so a message (`-mfix`,
  `-m 'update Cargo.toml'`, `-F msg.txt`) is never read as a flag or a
  path. Judging the wrong tree can hide a crossing as well as repeat
  one, so neither way is a safe default. An untracked file left out of
  commits can't repeat the warning at each one any more (all from
  CodeRabbit's reviews on the PR). A push
  and `gh pr create` are judged on the working tree, as before. The hook still runs on every commit (the six entries of
  `.claude/settings.json` are unchanged); only its answer is held back.
- **A failed measurement** now answers in one line, `pr-size: couldn't
  measure (<error>); CI will`, as context, never as a refusal. It covers
  a `cwd` outside any repository, a base that can't be read, and a
  branch the ticket reader can't place. Before, all three were silent.
- `work-ticket` §3 *Watch the size* says when the hook speaks.
- Deviation: none in the code. 3945 (#954) deletes `AGENTS.md`'s hook
  bullet and keeps the hook's description in `work-ticket` §3. This PR
  rewrites that bullet's reason, so no text calls the limit a session's
  size while 3945 is open. Whichever merges second keeps 3945's
  deletion.
- Book: none, `xtask` ships nothing to a game and the book doesn't
  describe the engine's own hooks.
- Skills: none, no schema, template, format or problem code changed.
- Guides: none, no new direction, module or move.
- Coordinated: 3945 (3945 deletes `AGENTS.md`'s pr-size bullet; this PR
  only rewrites its reason; whichever lands second keeps the deletion);
  3947 (both edit `work-ticket` §3, different bullets); 3513 (its byte
  caps on `AGENTS.md` and `work-ticket` grow by about 250 bytes from
  this PR); 3792 (it saw the hook measure from a stale `origin/main`
  after a merge of `FETCH_HEAD`: not this ticket's, 3792 files it).
- 3966's **Out** line, which said this ticket left `size_problem`
  alone, now says what it changed there. 3945's "Either order with
  3950" clause is settled by its own session in #954, which edits that
  file.
- Follow-ups: none
