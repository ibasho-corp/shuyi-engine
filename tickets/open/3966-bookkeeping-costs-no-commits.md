---
id: "3966"
title: "Bookkeeping costs no commits: CI measures the size and the `Size:` line says only why, and `Coordinated:` agreements live in the PR body"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3966 — Bookkeeping costs no commits

## Context

From the retro of PRs #838–#941 (2026-12-05 to 2026-12-14). The 98
merged PRs numbered #838–#941 carry 727 commits. Two kinds of them change nothing but a
ticket's completion notes, and each one is a push and a CI run:

- **The `Size:` line's number.** Past 1,500 counted lines, a `[NNNN]` PR
  passes only when its done ticket's notes say `Size: <the measured
  number> counted lines, <why it wasn't split>`, and
  `pr_size::size_problem` (`crates/xtask/src/pr_size.rs`) fails a number
  more than a tenth away from what it measures (`work-ticket` §3,
  *Watch the size*; `tickets/README.md`, *Pull requests*; ticket 2053
  gives no reason for the tenth). Every review fix and every merge of
  `main` moves the count, so the line is typed again. About 30 commits in
  18 PRs of the window only set it: #890 (3756) has five ("The notes give
  the size after the fifth review's fixes"), #869 (3921) four ("Update
  the size note"), #844 and #922 three each. The number is CI's own
  output: `cargo xtask pr-size` prints it in the `tickets` job.
- **`Coordinated:` lines in the notes.** `work-ticket` §3, *The record*,
  says one line per agreement "in the PR body and in the completion
  notes", and §2 says the same of an unreachable peer. Agreements arrive
  one message at a time while the PR is open, so each is a commit. About
  70 commits in 30 PRs of the window record one (`gh api
  repos/ibasho-corp/shuyi-engine/pulls/N/commits`, subjects such as
  "Record the agreement with 2178" and "Record the coordination with
  3924"): #919 (3773) has ten, #866 (3928) and #869 (3921) eight each.
  #876 was a whole `[3084]` PR, opened four hours after #852 had moved
  3084 to `done/`, whose only change was two `Coordinated:` lines in that
  done ticket (+2 −0).

What reads them:

- The `Size:` line: `pr_size::size_problem` (the number and the reason)
  and the ticket lint's `check_prs_done_ticket`
  (`crates/xtask/src/tickets.rs`, through `tickets::size_line` in
  `crates/xtask/src/tickets/size.rs`: the reason's form). Nothing else
  reads the number.
- `Coordinated:`: no code (`grep -rn Coordinated crates scripts .github`
  finds nothing). The `retro` skill reads PR bodies; 3914's step 2 reads
  a PR's body and its ticket's notes, so either home serves it. The PR
  body is the squash commit's message (ticket 2052), so the record stays
  in `main`'s history. A body edit starts no CI run: `pr-title.yml`
  runs on `edited`, and its jobs skip when the title didn't change (its
  `concurrency` comment says so).

A `Coordinated:` line records an intent, not an outcome. #870 (3926)
said "#866 also edits the `export` matrix and lands first", merged at
22:13 on 2026-12-11, before #866 at 23:45, and its `include:` for macOS
put the macOS export back on every PR, which #866 had just fixed. Holding
a waiter to an agreed order is 3760's `Waits on:` line; this ticket only
moves where the record is kept.

## Nick input

None.

## Scope

**In:**
- **The `Size:` line says why, and no number.** Its form becomes
  `Size: <why it wasn't split>`, at least three words.
  - `tickets::size_line` returns the reason (`Ok(Some(reason))`). A
    leading count is skipped when present, so every done ticket written
    before stays valid.
  - `pr_size::size_problem` stops comparing numbers: past `LIMIT`, a
    ticket with a well-formed `Size:` line passes, and one without fails
    as today. Its messages and the module doc name the new form; the
    measured count stays in the report, as it is now.
  - The ticket lint fails a `Size:` line that starts with a count when
    the PR adds that line to the ticket it moves to `done/` (a line not
    in the base's copy of the ticket): "the count is CI's (`cargo xtask
    pr-size` prints it); write only why it wasn't split". Lines already
    on the base are left alone. "Starts with a count" is
    `leading_count(...).is_some()` on the text after `Size:`. This runs
    on every `[NNNN]` PR, whatever its size: it reads the notes, not the
    count.
- **`Coordinated:` lines go in the PR body only.** Before the PR exists,
  they wait in the ticket's `## Progress` section (deleted at
  completion, ticket 3573) and go into the body at `gh pr create`; after
  that, `gh pr edit <n> --body-file <file>`, with no commit.
  - The ticket lint fails a `Coordinated:` line in the completion notes
    of the ticket a `[NNNN]` PR moves to (or keeps in) `done/`, when the
    base's copy of that ticket lacks the line: "an agreement is
    recorded in the PR body (`work-ticket` §3); editing the body needs
    no commit". This also fails #876's shape: a `[NNNN]` PR on a done
    ticket that only adds agreements. Every `Coordinated:` line counts,
    `Coordinated: no peers reachable`, `no peers` and `<address>
    unreachable (…)` included: they all go in the body.
  - "A line the base lacks", for both checks: the trimmed line, compared
    exactly with the base copy's `notes_lines` (its body parsed with
    `parse_ticket`, as `base_title` does). A retyped line counts as new.
    When neither `tickets/done/<file>` nor `tickets/open/<file>` exists
    on the base, every line is new.
- The docs: `work-ticket` §2 (the unreachable peer's record), §3 (*Watch
  the size* and *The record*) and §6 (the body's list keeps
  `Coordinated:`), and `tickets/README.md`'s *Pull requests* paragraph on
  `Size:`. Then `pwsh -File scripts/sync-agent-skills.ps1`.

**Out (do not do):**
- The thresholds (1,000 warns, 1,500 needs the line), what `pr-size`
  counts, and the hook's timing and wording: 3950 (done) set them, in
  `hook_answer`, `warning` and the `split` text of `size_problem` (the
  reason, 2053, and that finished, tested work stays). An edit to
  `size_problem` here keeps those.
- Holding a waiter to the order a `Coordinated:` line states: 3760 (its
  `Waits on:` line and the wake on merge).
- Rewriting `Size:` or `Coordinated:` lines in tickets already in
  `done/`.
- Checking the PR body's lines: 3948 checks the body's gates block,
  numbers and mentions, and needs nothing from this ticket.

**Estimated size:** about 600 lines (code 140, tests 380, docs 80).

## Implementation steps

1. `crates/xtask/src/tickets/size.rs`: `size_line` returns
   `Result<Option<String>, String>`, the reason. Use `leading_count` to
   skip an optional count and its `counted lines` or `lines`, then
   require at least three words, as today. Update the module doc.
2. `crates/xtask/src/pr_size.rs`: `size_problem` drops the
   within-a-tenth arm; the `split` text and the module doc give
   `Size: <why it wasn't split>`.
3. `crates/xtask/src/tickets.rs`: give `check_prs_done_ticket` the
   base's copy of the done ticket (read with `file_at_base` at
   `tickets/done/<file>`, else `tickets/open/<file>`; `base_rev` already
   falls back to the merge base with `origin/main` when no `--base` is
   given). When git can't read the base, skip both checks. Add the two
   checks over the lines of the notes that the base's copy lacks
   (`notes_lines(body, SIZE)` and `notes_lines(body, "Coordinated:")`).
4. Edit `work-ticket` §2, §3 and §6 and `tickets/README.md` as the Scope
   says, and run the skills' sync with `-Check`.

## Acceptance criteria

- [ ] A PR of 1,820 counted lines whose done ticket says `Size: the
      parser and its fixtures are one change` passes `pr-size`; so does
      one whose ticket has an older `Size: 1,820 counted lines, …` line
      at 2,400 counted lines (no number is compared).
- [ ] A PR past 1,500 with no `Size:` line, or one with fewer than three
      words of reason, still fails.
- [ ] The ticket lint fails a `Size: 1,820 counted lines, …` line the PR
      adds to its done ticket, and passes the same line when the base
      already holds it.
- [ ] The ticket lint fails a `Coordinated:` line a `[NNNN]` PR adds to
      its ticket's completion notes, in a ticket moved to `done/` by
      this PR and in one already there (#876's shape), and passes one
      the base already holds.
- [ ] `work-ticket` and `tickets/README.md` name no number in the
      `Size:` line and no `Coordinated:` line in the completion notes,
      and `scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`tickets/size.rs`): `size_line` on a reason alone, on an older
  line with a count, on a count with no reason, and with no line.
- Unit (`pr_size`): `size_problem` past the limit with a reason, with an
  old numbered line far from the count, and with none.
- Unit (`tickets.rs`): the two new checks on a done ticket whose base
  copy (open, and done) has and lacks each line.

## Completion notes
