---
id: "3554"
title: "A split keeps its finished work, and a done ticket's title says only what shipped, along with three skill fixes"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3554 — A split keeps its finished work, and a done ticket's title says only what shipped, along with three skill fixes

## Context

Found by the retro of PRs #489–#680 (2026-11-28). Four small process
faults, each seen more than once in that window, and each fixed by a
rule in a skill or the ticket lint.

1. **A split threw away finished work.** The `work-ticket` skill's size
   rule (`.claude/skills/work-ticket/SKILL.md`, *Watch the size*, about
   lines 141–147) says a `Size:` line's reason "is one the parts
   couldn't land apart, not that the work is done". 3503 (#594) had
   changed `Grid::top_down` and `SfxDef::new`, tested, and then put them
   back to get under the line (its notes: "changed, then put back",
   `tickets/done/3503-constructors-take-no-neighbouring-numbers.md`,
   about line 219). 3537 (#601) wrote them again, and moved its perf rows
   to 3539 "with the shapes this ticket had given them". About 4,300
   lines over three PRs for one rule, and #606 at +3,206 landed with a
   `Size:` line anyway.
2. **A done ticket's title promises what was split off.** When a split
   moves part of the scope to another ticket, the title still names it,
   and the PR's title (`[NNNN] <ticket title>`, `work-ticket` §6) copies
   it. `cargo xtask changelog` builds each release's entries from the
   done tickets' titles (`crates/xtask/src/changelog.rs`, `title:
   front.title`, about line 221), and the change feed lists each commit's
   squash subject (`crates/xtask/src/changes.rs`, about line 504), so both
   say a feature shipped that didn't. Found in the window:

   | Ticket | Title names | Went to |
   | ------ | ----------- | ------- |
   | 2520 | frames named from the debug file | 3441 |
   | 2739 | the arcade template part (and its skill) | 2787 |
   | 3412 | the API in its search, and the skills and Learn pages served as resources | 3413 (`HitKind` has no `Api`, `crates/cli/src/contract/docs.rs`, about lines 42–51) and 3434 |
   | 3438 | one spelling of identifiers, the US names | 3442 |
   | 2260 | a skin that composites and colours it | 2284 |
   | 2614 | a client that follows it | 2621 |
   | 3049 | web icons and the web title | 3354 |
   | 2349 | a language's own copies of files | 2278 |

   The ticket lint makes it worse: it asks a done ticket's undone
   criterion to be written `- [x] ~~…~~ (not done: why)`
   (`check_done_boxes`, `crates/xtask/src/tickets.rs`, about lines
   756–774), a ticked box. 130 such lines are in 66 done tickets today
   (`grep -h '^\s*- \[x\] ~~' tickets/done/*.md | wc -l`), and 3438 has a
   form of its own (`- [x] **Split off to 3442:** …`). A reader, human or
   agent, counts the ticks.
3. **A one-token Sonar rule was split in 25s.** `tools/sonar-triage/
   sonar-triage.ps1` cuts any batch over `-MaxFindingsPerIssue` (25) into
   a parent and parts (`Split-Batch`, about lines 366–400; the
   `sonar-triage` skill, about line 30; `tools/sonar-triage/README.md`,
   about lines 39 and 56–61). For a rule whose fix is one token per
   finding, that made three PRs (#652, #653, #656) and two racing agents
   commenting on #124. #656 had no `Closes #648`, so #648 is still open
   though fixed, and the parent #124 was closed while parts were open.
   The `sonar-fix` skill (about lines 68–70) says a part's PR closes "the
   parent too, if this was its last open part", but not how to tell.
4. **An unpark question offered only the unpark.** Nick unparked 2602
   (the hosted preview, `docs/decisions.md`, 2026-11-23) to reach the
   removal of the research scripts (2093, after 3083, after 2602), told
   building it "costs nothing". About 4,200 lines later, 2093 was cut
   loose from 3083 (decision of 2026-11-25), so the server has no
   consumer. The `ask-nick` skill has no rule for a question whose
   outcome sits behind a parked chain.

## Nick input

None.

## Scope

**In:**

- **(a) The split keeps finished work.** `work-ticket`, *Watch the
  size*: code that is finished and tested past the split point is never
  reverted. It either lands in this PR with a `Size:` line (that it is
  finished and tested is then a reason), or moves unchanged to a stacked
  PR of the follow-up ticket (a branch off this one, opened after it). A
  part not yet written moves to the follow-up ticket.
- **(b) A done title says only what shipped.**
  - `work-ticket` §5 (archiving): when a split or a deviation moves scope
    out, the ticket's `title:` and its `# NNNN — …` heading drop it, and
    the PR's title follows.
  - The ticket lint (`check_done_boxes`): a done ticket's criterion that
    wasn't done is `- [ ] … (not done: …)`, unticked. A `- [x]` line
    whose text starts with `~~` fails, as does `- [x] **Split off`. A
    `- [ ]` line without `(not done:` fails, as today. For the ticket the
    PR moves to `done/` (`--pr-branch`, beside `check_follow_ups_line`),
    the `(not done: …)` names the ticket the criterion went to (this
    repository's id or `game#NNNN`), or says `dropped, <why>`.
  - `--pr-branch` warns (not fails) when the PR's done ticket has a
    `(not done:` criterion and its title is the same as on the base
    branch: "a split moved scope out; does the title still say only what
    shipped?".
  - Every done ticket's `- [x] ~~…~~` line becomes `- [ ] ~~…~~`, and
    3438's `- [x] **Split off to 3442:** …` lines become `- [ ] … (not
    done: split off to 3442)`. A line whose `(not done: …)` says CI
    checks it instead of a local run (for example "not done locally …
    CI's `api` job checks it") was done: it becomes `- [x]` without the
    strike, its note kept.
  - The titles (and headings) of the eight done tickets in the table
    above drop what went elsewhere. Then check the other done tickets
    with a `(not done:` line completed since 2026-11-01 the same way,
    and fix those whose title names the dropped part (list them in the
    completion notes).
  - `tickets/README.md` and `tickets/TEMPLATE.md`, where they describe a
    done ticket's criteria, say the new form.
- **(c) A one-token Sonar batch is one PR.** A `policy.jsonc` entry may
  say `"split": false` with a `reason` (a fix of one token or one line
  per finding); `Split-Batch` leaves such a rule's batch whole, however
  many findings. Add the entry for the rule of #648 and #124 (`rust:
  S8863`, as the issues name it; check the key on the issue). The
  `sonar-triage` skill and `tools/sonar-triage/README.md` say so.
  The `sonar-fix` skill: a part's PR body carries `Closes #<part>`
  always; it adds `Closes #<parent>` only when the parent's sub-issues
  list (`gh api repos/{owner}/{repo}/issues/<parent>/sub_issues`) shows
  every other part closed; a parent is never closed while a part is
  open.
- **(d) Cutting the dependency comes first.** The `ask-nick` skill, under
  *What counts as his* or *Format*: when Nick wants an outcome that sits
  behind a parked chain, the first option is cutting the dependency (the
  outcome without the chain, and what it loses), and the second is
  unparking the chain, with its size: the chain's tickets and their
  estimated lines, never "costs nothing". 2602 and 2093 are the example.
- **The working session closes GitHub issue #648** (fixed by #656, which
  had no `Closes`) after checking Sonar reports none of its findings,
  with a comment naming #656; and, if #124's parts are all closed, says
  so on #124.
- Shared skills change (`work-ticket`, `sonar-triage`, `sonar-fix`,
  `ask-nick`): run `pwsh -File scripts/sync-agent-skills.ps1`, then
  `-Check` (`AGENTS.md`, *Shared instructions and skills*).

**Out (do not do):**

- Rewriting the subjects of commits already on `main`: the change feed
  keeps them; the rule stops new ones.
- Making the title check fail: a title can't be read for meaning; the
  warning and the skill are the rule.
- Moving the ticket lint into a crate of its own (3448): this ticket
  changes the lint where it is when the session starts.
- Changing `-MaxFindingsPerIssue` or the split of any other rule.
- The work the split-off tickets took over (2787, 3434, 3442, 3354):
  theirs, unchanged; only the done tickets' titles move.
- 3083 and the parked chain behind it: named as the example only.
- Any rule on which ticket is worked next (Nick picks, 2026-11-28).

**Estimated size:** about 700 lines (code 150, tests 200, docs and
skills 150, the done tickets' edits not counted), doubled from the
steps.

## Implementation steps

1. Read `check_done_boxes`, `check_follow_ups_line` and their tests in
   `crates/xtask/src/tickets.rs` (where the lint lives at the start), and
   how `--pr-branch` reads the base branch's copy of a ticket.
2. Write the lint's tests first: `- [x] ~~a~~ (not done: why)` fails;
   `- [x] **Split off to 3442:** a` fails; `- [ ] ~~a~~ (not done: why)`
   passes in a done ticket; `- [ ] a` fails; for the PR's done ticket,
   `(not done: moved to 3441)` and `(not done: dropped, the API moved)`
   pass and `(not done: later)` fails; the title warning shows when the
   title is the base's and not when it changed.
3. Change the lint and its error text (it names the new form).
4. Convert the done tickets' lines (a script in the scratch folder, LF
   line ends, run once; not committed), then fix the titles and
   headings of the tickets in the table, then the others found.
5. The skills: `work-ticket` (a, b), `sonar-triage` and `sonar-fix` (c),
   `ask-nick` (d); `tickets/README.md`, `tickets/TEMPLATE.md`,
   `tools/sonar-triage/README.md`. Then `pwsh -File
   scripts/sync-agent-skills.ps1` and `-Check`.
6. `sonar-triage.ps1`: read `split` from a policy entry (a `split` without
   a `reason` is an error, as `accept` without one is) and skip
   `Split-Batch` for it; the policy entry; a dry run
   (`./tools/sonar-triage/sonar-triage.ps1`) shows the rule's batch whole.
7. Close #648 as the Scope says.
8. Run the gates.

## Acceptance criteria

- [x] `work-ticket` says finished, tested code past the split point lands
      with a `Size:` line or moves unchanged to a stacked PR, never
      reverted.
- [x] `work-ticket` says a done ticket's title and heading drop the
      scope a split moved out, and the PR title follows.
- [x] The lint's cases of step 2 pass, and each fails when its rule is
      taken out (shown in the completion notes).
- [x] No done ticket has a `- [x] ~~` line or a `- [x] **Split off`
      line, and `cargo xtask ticket-lint` passes.
- [x] The eight titles in the table say only what shipped; the notes
      list any other title fixed.
- [x] A dry run of the Sonar triage shows a `split: false` rule's batch
      as one issue, and the other rules split as before.
- [x] `sonar-fix` says when a part's PR closes the parent, and how to
      check; #648 is closed with a comment naming #656.
- [x] `ask-nick` offers cutting the dependency, with the chain's size,
      before unparking a chain.
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint's cases of step 2.
- A dry run of `sonar-triage.ps1` with the new policy entry (no test
  harness for the script exists; its output in the completion notes).

## Completion notes

**What was done.**

- **(a)** `work-ticket`, *Watch the size*: a split keeps finished work.
  Code finished and tested past the split point lands with a `Size:`
  line (its being finished and tested is then a reason) or moves
  unchanged to a stacked PR of the follow-up ticket; only unwritten parts
  move as text. 3503 and 3537 are the why.
- **(b)** The done ticket's criteria and title.
  - The lint moved from `check_done_boxes` in `tickets.rs` to a module of
    its own, `crates/xtask/src/tickets/criteria.rs`, which reads each
    criterion with its wrapped lines. In every done ticket a `- [ ]`
    criterion with no `(not done:` fails, as before, and a `- [x]` one
    whose text starts `~~` or `**Split off` now fails too. For the PR's
    done ticket, `check_not_done_targets` fails a `(not done: …)` that
    names no ticket (this repository's or `game#NNNN`) and doesn't start
    `dropped, <why>`. `check_title_after_split` warns when that ticket has
    a not-done criterion and the `title:` the base has in `tickets/open/`
    (`git show <base>:tickets/open/<file>`, the base read as
    `changed_files` reads it, now through a shared `base_rev`).
  - `work-ticket` §5 gets a new step 3 (a criterion not done stays
    unticked, the title and heading drop what moved out, the PR title
    follows). The steps after it renumber 4–7. `tickets/README.md`,
    `tickets/TEMPLATE.md` and `run-gates` say the new form.
  - Every done ticket was converted, 154 lines in 73 tickets (147
    `- [x] ~~` units today, 130 when the ticket was written). A
    `(not done <qualifier>: …` became `(not done: <qualifier>, …` so one
    form is read. 2614's and 2803's struck criteria had no `(not done:`
    and got one. 3438's five `- [x] **Split off to 3442:** …` became
    `- [ ] … (not done: split off to 3442)`. Three that CI checks instead
    of a local run were done and became `- [x]`, unstruck, their notes
    kept: 2086 (CI's `api` job), 2811 (CI's `test` job), 3053 (CI's
    `templates` job). 3004's two stayed unticked: they run only on pushes
    to `main`, after the merge.
  - The table's eight titles say only what shipped. In 2520, 2260, 2614,
    3049 and 2349 the heading never named the moved part, so only the
    `title:` changed. 2739, 3412 and 3438 changed both.
  - **Other titles fixed** (done tickets with a `(not done:` criterion,
    completed since 2026-11-01, whose title named the moved part):
    2020 (the script sandbox, 3552; heading too), 2225 (`shuyi sfx`,
    2277), 2226 (matching the system's languages, 2253), 2333 (the
    player's pick, 3240), 2348 (typed label arguments, 3218), 2409 (the
    key bindings table, the profiles screen and the grid template's
    stage, 2418), 2502 (the questions as JSON, 3424), 2524 (reference
    solutions graded in CI, 3421 and 3422; heading too), 2585 (the
    switches, the jump, the reload and the problems, 2586), 2906 (the ADR
    and the build tickets, 2919), 3041 (`SHUYI_LOG`, 3324), 3215 (the
    direction keys as one picture, 3217), 3403 (the `shuyi-worktrees`
    skill, 3405; heading too), 3455 (Atom, 3460), 3456 (the new game's
    weekly workflow, 3722), 3467 (the scene as a patch, 3723), 3562
    (`shuyi setup`, 3582). Read and left: 2034, 2066, 2079, 2138, 2220,
    2266, 2277, 2342, 2347, 2405, 2518, 2564, 2613, 2623, 2803, 2805,
    2811, 3031, 3032, 3033, 3042, 3424, 3436, 3509, 3552. Their not-done
    criteria are checks after the merge or parts the title never named.
- **(c)** `policy.jsonc` entries take `"split": false` with a `reason`.
  `Import-Policy` refuses a non-boolean `split` and a `false` with no
  reason (both tried). `Group-Finding` leaves such a rule's rule-wide
  batch whole. The entry for `rust:S8863` is in, the key as #648's marker
  names it. `sonar-triage` (a pause item), `tools/sonar-triage/README.md`
  (*How findings are batched*, 5) and `sonar-fix` step 8 (`Closes #<part>`
  always, `Closes #<parent>` only when `gh api …/sub_issues` shows every
  other part closed) say so.
- **(d)** `ask-nick`, *Format* rules: an outcome behind a parked chain
  offers cutting the dependency first, then unparking with the chain's
  tickets and estimated lines, never "costs nothing". 2602 and 2093 are
  the example.
- **#648 closed** with a comment naming #656. SonarCloud lists 14 open
  `rust:S8863` findings today, none at #648's 24 lines. #124's parts #649
  and #650 are still open, so #124 got no comment.
- `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`: passes.
- The lint run end to end: with one of this ticket's criteria set to
  `- [ ] … (not done: later)` for a moment, `cargo xtask ticket-lint
  --pr-branch t3554-… --pr-title "[3554] X"` failed it (no ticket named)
  and warned that the title is the base's. Put back after.

**The lint's cases, each failing with its rule taken out** (mutations by
hand in `criteria.rs`, `cargo test -p xtask -- criteria::`, then restored):

| Rule taken out | Test that fails |
| -------------- | --------------- |
| a ticked box whose text starts `~~` | `a_struck_criterion_with_a_ticked_box_fails` |
| a ticked `**Split off` | `a_ticked_split_off_fails` |
| an unticked criterion needs `(not done:` | `an_unticked_criterion_without_its_why_fails` |
| `dropped, <why>` passes | `the_prs_not_done_criterion_names_where_it_went` |
| a why that names a ticket passes | `the_prs_not_done_criterion_names_where_it_went` |
| the title warning only for the base's title | `the_title_warning_shows_when_the_title_is_the_bases` |

**The Sonar dry run.** No batch passes 25 findings today (`rust:S8863`
has 14), so at the default cap nothing splits either way. With
`-MaxFindingsPerIssue 10`, with the policy (top lines):

```text
fetched 71 / suppressed 0 / batches 9 / issues 14
19 findings in 15 files   rule:rust:S1612
8 findings in 5 files       rule:rust:S1612@crates/cli/src/export.rs
3 findings in 3 files       rule:rust:S1612@crates/cli/src/worktrees/layout.rs
8 findings in 7 files       rule:rust:S1612@crates/xtask/src/book_pad.rs
17 findings in 17 files   rule:rust:S3776
10 findings in 10 files       rule:rust:S3776@crates/assets/src/credits.rs
7 findings in 7 files       rule:rust:S3776@crates/xtask/src/api_text.rs
14 findings in 12 files   rule:rust:S8863
6 findings in 5 files   rule:javascript:S6582
```

With an empty policy, the same cap, it is 16 issues: `rule:rust:S8863`
splits into `@crates/assets/src/parts.rs` (10) and
`@examples/hello-grid/src/action.rs` (4), and the other rules split as
above. At the default cap the next `-Apply` closes #649 and #650 and
files the 14 findings as one `rule:rust:S8863` issue. #124 is closed, so
the script creates a new issue instead of reopening it.

**Deviations.**

- The lint is in a module of its own, `tickets/criteria.rs`, inside the
  ticket lint, not a crate. The **Out** line on 3448 asks for no new
  crate.
- The qualified forms (`(not done locally:`, `(not done as written:`,
  `(not done here:`, …) were rewritten to `(not done: <qualifier>, …`.
  The alternative was a lint that accepts any of them, and one form is
  simpler to state.
- `shuyi.ron` lists `crates/xtask/src/tickets/criteria.rs` among the
  `key_files`, beside `tickets.rs`: the engine lint reads `[x]` as a key
  in brackets.
- A wrapped criterion counts as one: a `(not done:` on a following,
  more indented line is read with it, as the done tickets write it.

Book: none, no public API changes; the change is the ticket lint, skills
and ticket text.
Skills: none, no schema, template, format or problem code changes; the
engine's skill pack (`skills/`) says nothing of tickets or Sonar.
Guides: none, no direction, module or move.

No break. Nick input: none.

**After CodeRabbit's review (#730).**

- The lint also fails a ticked criterion whose text, outside `` `code` ``,
  holds `(not done:`: a part not done of a ticked criterion. Nine such
  criteria in 2344, 2520, 3048, 3215, 3222, 3467 and 3509 were split
  into a ticked part and an unticked one. So were two in 2020 that said
  "moved to 3552" with no `(not done:`. Test:
  `a_ticked_criterion_that_says_not_done_fails`.
- 2020's title and heading no longer name the pack (its `fuzz (pack)`
  target went to 3552). 2502's title names the answers and the flags,
  since the prompts went to 3423 and the questions as JSON to 3424.
  2585's title names the pieces it shipped, since the screen went to
  2586. Each heading changed too.
- `sonar-triage.ps1`: an entry with no `verdict` (only `split`) decides
  no verdict, so it no longer hides an `accept` or `defer` for the same
  rule listed after it. Checked: with the `split` entry first and an `accept` for
  `crates/core/**` after it, the dry run suppresses those 2 findings.
- `sonar-fix`: the sub-issues check uses `--paginate` and is read just
  before the merge, and a parent closed early is reopened. `sonar-triage`:
  the parts closed when a rule is kept whole get a comment saying they
  were regrouped, not fixed. `work-ticket`: the earlier `Size:` rule now
  names the exception for finished work.
- Its second review: the lint reads `(not done:` only outside
  `` `code` ``, in every check (`a_quoted_not_done_is_not_read`). In the
  script, only an entry with `split` and no verdict is skipped for a
  verdict; one with paths only is still a `fix` (checked: a paths-only
  entry for `crates/core/**` before an `accept` of the rule keeps those
  2 findings). A rule kept whole is a rule-wide batch in however few
  files (checked with `-RuleBatchMinFiles 50`), and a part closed by the
  regroup says so in its closing comment, not that its findings are gone.
- Its third review: `without_inline_code` (shared with the notes checks)
  matches backtick runs of the same length, as `CommonMark` does, and
  keeps an unmatched backtick as text (`code_spans_match_runs_of_the_same_length`).
  An entry with `split: true` and no verdict is skipped for a verdict
  too, through a `HasSplit` read before `Split` is added (PowerShell's
  property names don't tell case apart). Checked: a `split: true` entry
  before an `accept` for `crates/core/**` suppresses those 2 findings.
  3586 now asks for the left-out findings by file and line, and for the
  hotspot list's link on hotspot batches.
- Its fourth review: an escaped backtick (after an odd run of
  backslashes) opens no code span. `sonar-fix`: a part's PR closes the
  parent only while the parent is still split (its body has a `## Parts`
  table), never once its rule is kept whole.
- An issue body with no bound, and one failed sync stopping the run, is
  3586's (a whole batch can now pass GitHub's 65,536 characters).

Follow-ups: 3586
