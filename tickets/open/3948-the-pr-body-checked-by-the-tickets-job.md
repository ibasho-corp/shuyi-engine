---
id: "3948"
title: CI's tickets job checks the PR body's gates block, numbers and mentions, and the two re-reads of the body leave work-ticket
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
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

**With 3971 still open,** `--body` and `--body-file` are added to
`pr_title.rs`'s reader, and 3971 moves them onto `located` with the
title's.

**How the checks read a body** (settled by agent, from 150 merged
bodies, #804–#953):
- A command of its own, `cargo xtask pr-body (<file> | -) [--base <rev>]
  [--head <rev>] [--pr-branch <branch>]`, in `crates/xtask/src/pr_body.rs`:
  the hook and CI call the same pure `check(body, facts)`. The facts are
  read from git: the files the diff adds or changes (`<base>...<head>`),
  `contract::VERSION` at the head and at the base, the `Breaking:` lines
  of each ticket the diff adds to `tickets/done/`, and the gates of
  `gates.rs`. A `dependabot/` branch's body is Dependabot's text, not
  ours, and isn't checked.
- *A PR's own number* is one a phrase marks: `adds`, `new`, `writes` or
  `wrote` before `ADR-NNNN`, or `ADR-NNNN` followed by `(new)`,
  `amends`, `records`, `extends`, `supersedes` or `replaces` (the ADR
  amended is background: it exists, and the diff doesn't change it); a
  body whose first line starts `Ticket NNNN`, and `new ticket`, `writes
  ticket`, `wrote`, `files`, `closes ticket` or `completes` before a
  ticket number.
- *A contract version* is the number after `contract version`,
  `contract stays`, `contract::VERSION`, or `VERSION` on a line naming
  the contract, with filler words (`at`, `to`, `from`, `stays`, …)
  between; in `38 → 39` or `from 38 to 39` the last one is the claim.
- *"All gates"* fails anywhere but in the ticket template's criterion,
  "All gates in the `run-gates` skill pass", ticked in a body that also
  carries a complete `gates` block with no failed row: the skill defines
  that pass as the fast gates locally and the rest in CI, and the block
  says which ran. 28 of the 150 bodies tick that criterion.
- *The gates block* is the paragraph that starts `**Local gates**`, with
  the table, the `CI only` line and the lines after it up to the next
  other paragraph. A `--fast` block names every gate `gates --fast`
  lists (in a row, the `CI only` line or the paragraph's prose), a full
  one every gate. A row `**failed**` or `not run` fails any other line
  that names that gate with "pass".
- *The edited body:* `pr-body.yml` runs on `pull_request: edited` when
  the body changed, in a concurrency group per PR with
  `cancel-in-progress`. The `tickets` job reads the body as it is now
  (`gh api`, the payload's when GitHub can't be asked), so a re-run of
  it after an edit reads the new one.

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

## Progress

- Steps 1–4 written: `pr_body.rs` and its tests, the hook's `--body`/`--body-file` in `pr_title.rs`, the `tickets` step and `pr-body.yml`, `work-ticket` §6 and the rule 11 copies. Not yet built (the machine's commit memory was full). Next: build, test, run over the last 20 merged bodies.

## Completion notes
