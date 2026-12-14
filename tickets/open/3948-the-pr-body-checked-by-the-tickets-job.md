---
id: "3948"
title: CI's tickets job checks the PR body's gates block, numbers and mentions, and the two re-reads of the body leave work-ticket
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3948 — The PR body checked by the tickets job

## Context

The harness audit of 2026-12-13 (see 3945's Context). `work-ticket` §6
ends every ticket with two re-reads of the PR body: "After the last
merge of `main` … re-read the PR body and the completion notes for the
contract version", and "Before the last push, re-read the PR body
against the final diff" (the gates named, every number, each "no break"
claim). They were added after #302 ("All gates" with three listed),
#297 (contract version 38 where the merge made it 39) and #283 (the
wrong ADR). Each is a check a machine can make, and `AGENTS.md` rule 14
says "A sentence in a skill or the notes is not a guard". These two
sentences are the only guard today.

Rule 11 (never a bare `@word` on GitHub) is in the same position: it is
restated in `AGENTS.md`, `work-ticket`, `write-ticket` and `sonar-fix`,
and nothing checks it.

`cargo xtask pr-title` (3918) already checks a title against the head
branch before the PR exists, from a hook and from CI's `tickets` job.
The body is the squash message the game's watcher reads (2052).

## Nick input

None.

## Scope

**In:**
- `cargo xtask pr-body <file|->` (or a `--body` mode of `pr-title`,
  whichever fits the code better): reads the body and the head, and
  fails, naming the line, when:
  - a contract version it names isn't the head's `contract::VERSION`
    (and, for a break, `main`'s plus one, ADR-0150);
  - an ADR or ticket number it names as this PR's own (the ADR it adds
    or amends, the ticket it completes or files) isn't one the diff adds
    or changes. #283 named ADR-0083, which existed, instead of ADR-0086,
    which the PR added: existence alone would pass it. A number named
    as background (a link in prose to an existing ADR or ticket) is
    allowed; the code says which phrases mark a PR's own;
  - it says "all gates" (any case), or its `gates --fast` block lists
    fewer gates than `gates --fast` runs, or names a gate as passed that
    the block's own lines show failed: the block is compared with the
    full list of fast gates, an omitted one included;
  - it says there is no break ("No break", "no breaking change") while
    a ticket the diff completes has a `Breaking:` line, or names a
    `Breaking:` line the ticket's notes don't hold;
  - a bare `@word` appears outside backticks or a code block (rule 11),
    with no exception.
- CI's `tickets` job runs it on the PR's body (from the event payload),
  and so does a small job triggered by the PR's `edited` event, so an
  edited body is checked too; it uses `concurrency` with
  `cancel-in-progress` on the PR, so a stale run's result never stands
  for the current body.
- The Claude Code hook that runs `pr-title --hook` on `gh pr create`
  and `gh pr edit` runs it on a `--body` or `--body-file`.
- `work-ticket` §6: both re-read bullets become one line ("paste the
  `--fast` block; the tickets job checks the body"); rule 11's copies in
  the skills cite the rule and the check.

**Either order with 3971:** if 3971 is done, read `--body` and
`--body-file` from the guard's `located` commands, as `pr_title` reads
`--title`; if not, add them to `pr_title.rs`'s reader, and 3971 moves
them onto `located` with the title's.

**Out (do not do):**
- Judging whether the code really breaks (the `api` job does that, on
  the ticket's `Breaking:` lines).
- Checking commit messages (a later ticket, if wanted).

**Estimated size:** about 700 lines (code 350, tests 300, docs 50).

## Implementation steps

1. Read `crates/xtask/src/pr_title.rs` (the hook's parsing of a shell
   command, `hook_answer`) and the `tickets` job in
   `.github/workflows/`.
2. Write the body checks as pure functions over (body, head facts) with
   tests from the three incidents above.
3. Wire the command, the hook and the CI step (the `run-gates` skill's
   *A new CI job, or a step of one*).
4. Edit `work-ticket` §6 and the rule 11 copies.

## Acceptance criteria

- [ ] Bodies shaped like #302, #297 and #283 fail with the line named;
      this repository's last 20 merged PR bodies pass (or each failure
      is a real error, listed in the notes).
- [ ] A bare `@word` fails; one in backticks or a code block passes.
- [ ] A body saying "No break" over a ticket with a `Breaking:` line
      fails, and so does a gates block missing a fast gate.
- [ ] CI's `tickets` job, a body edit and the Claude Code hook run it.
- [ ] `work-ticket` §6 has no re-read ritual left.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each check, on bodies from the three incidents and a clean one.
- Integration: the hook's answer on a `gh pr create --body-file`.

## Completion notes
