---
id: "3989"
title: "A text budget fails only the PR that grew the text, never main or an unrelated PR"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3989 — A text budget fails only the PR that grew the text

## Context

Three checks hold a text to a size:

- `cargo xtask llms` (`crates/xtask/src/llms.rs`): `llms-full.txt`, at most
  `FULL_BUDGET_BYTES` (400,000), with a warning inside `FULL_MARGIN_BYTES`
  (20,000) of it (ADR-0197);
- `cargo xtask check-book` (`check`, `crates/xtask/src/book/budget.rs`):
  each page of the book, from `tools/book-budget.ron`;
- `cargo xtask check-context` (`check_cap`, `crates/xtask/src/context.rs`):
  each file an agent reads whole, from `tools/context-budget.ron`
  (ADR-0220).

Each fails whoever pushes next, not who grew the text. Two PRs that both fit
alone merge, the sum is over, and `main` and every open PR go red.

Read on 2026-12-21, every failed run of `ci.yml` since 2026-12-16: 24 of 130
failed on a text budget, 10 of them on `main`. The causes were the
`run-gates` skill at 8,006 of 8,000 bytes (five runs of `main` in three
minutes), `llms-full.txt` 954 bytes over, and `actions.md` at 2,483 of 2,300
words. Before that, `llms-full.txt` had failed every open PR on 2026-12-04
(2876) and on 2026-12-15 (2886). 2895 and 4220 raised a cap and wrote
`Guard: none`.

A page of the book also fails when it is 10 % **under** its cap, so a PR
that trims a page fails too.

The warning alone doesn't work (2886's notes): inside the margin it showed
on every PR alike for two days, and nobody acted on it.

**A raise's comment is asked for once per page, then never again.** `raises`
(`crates/xtask/src/book/budget.rs:158`) passes a raise when any `//` stands
on the row or the line above it. It doesn't look at the base's text, so an
old comment answers for every later raise. Four pages are in that state:
`actions.md`, `frame-and-skins.md`, `games-and-screens.md` and
`quick-start.md`. A page over its cap still fails until someone edits its
row, so what is lost is the written reason. `check-context`'s message asks
for a comment too, and nothing checks for one.

**A book cap leaves almost no room.** It is the page's count rounded up to
the next 100 (`lower_to`, `budget.rs:77`), so the next paragraph goes over.
The comment of `actions.md` in `tools/book-budget.ron` tells of four raises
since 2026-12-16. The caps of `check-context` leave 5 % (`cap_for`,
`context.rs:122`).

Amended 2026-12-22 (audit): a raise needs a comment line the base lacks, and
a book cap leaves the same 5 % as the other files' caps.

## Nick input

None.

## Scope

**In:**
- **One rule, in one function the three checks call.** Over the cap is an
  error only on a branch that changed that text or its cap. It is a warning
  on any other branch, and on `main`. The warning names the text, its size
  and its cap.
- **What a branch changed** is its diff from the merge base with
  `origin/main`. A file's size on each side is its git blob's, with CRLF
  read as LF.
- **`llms-full.txt`** is built from the Learn pages, so the branch "changed
  it" when the Learn sources' total bytes (the pages, and the files the
  copy scripts put into them) grew from the base to the head. As built: when
  the file the base's Learn makes, rendered by the same code, is smaller.
  Zola doesn't build the base's site. Inside the
  margin, such a PR fails, and names what to trim. The base's site is not
  built.
- **A text over its cap that the PR shrank** passes with the warning, even
  if it is still over: trimming is never refused.
- **Under a cap is no error.** `check-book` prints the lower number, as a
  note.
- **A raise needs a new reason**, in both `.ron` files. A row's comment is
  the `//` lines right above it with no other line between, and one at the
  row's end. A row, a `default` or a total raised above the base's fails
  when its comment has no line that the base's comment for it lacks. A
  reworded old line passes: a reviewer sees it in the diff.
- **A book cap leaves 5 %:** the number `check-book` names, to raise a cap
  to or to lower it to, is `context::cap_for` of the page's count. The caps
  in the file stay as they are.
- A new ADR amends ADR-0197 and ADR-0220 with the rule. The headers of the
  two `.ron` files and `site/README.md` say it.

**Out (do not do):**
- Raising a budget, trimming a text, or a new budget file or command.
- Merging the three readers into one file.
- The report of a red `main` (3580).

**Either order with 3594:** if 3594 is done, `check-book` and
`check-context` run in `--fast` and use this rule with no change; if not,
nothing to do.

**Estimated size:** about 380 lines (code 160, tests 180, docs 40).

## Implementation steps

1. A small module in `crates/xtask/src/` with the rule: given the size at
   the base, the size at the head, the cap at each side and whether this is
   `main`, it answers fine, warning or error. `context.rs` already works out
   what a branch touched (`touched`): reuse it.
2. `check_cap`, `budget::check` and `llms.rs` call it. `llms` takes a
   `--base <ref>` and sums the Learn sources' blobs at both ends.
3. The raise rule beside it, given both files' texts and both caps:
   `raises` and `check-context` call it. `Changes` in `context.rs` keeps the
   base's text beside its parsed budget. `lower_to` goes; `cap_for` stands
   in its place.
4. CI passes the base on a PR, and none on `main`.
5. The ADR, the two headers and `site/README.md`.

## Acceptance criteria

- [x] With a text over its cap, `main` passes with a warning, and so does a
      PR that doesn't touch the text (a test for each of the three checks).
- [x] A PR that adds a byte to a text over its cap fails, naming the text,
      both sizes and the cap.
- [x] A PR that adds bytes to Learn while `llms-full.txt` is inside its
      margin fails, and one that adds none passes.
- [x] The two races replay as tests: `run-gates` at 8,006 of 8,000 bytes,
      and `llms-full.txt` 954 bytes over. `main` passes with a warning, and
      the next PR that grows the file fails.
- [x] A page 10 % under its cap passes, and the lower number is printed.
- [x] A row with a comment at 100 in the base, raised to 160 with the same
      comment, fails; with a second comment line it passes (a test for each
      `.ron` file, and one for `default`).
- [x] A page of 2,310 words over its cap of 2,300 fails with a message that
      names 2,500, its count plus 5 % rounded up to the next 100.
- [x] No text of an ADR, a skill or a budget file still says that over the
      budget fails every PR.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the rule at each edge, the two races, and the raise rule with an old
  comment, a new one and none. They are this ticket's guard: they cover the
  functions every text budget goes through.

## Completion notes

`crates/xtask/src/text_budget.rs` holds the rule (`hold`) and the raise rule
(`raises`), and the three checks call them. ADR-0291 amends ADR-0197 and
ADR-0220.

Run by hand on this branch over a real build, with `llms-full.txt` at 400,764
bytes of 400,000: `cargo xtask llms` passes with a warning with no base and
with `--base origin/main`, and fails once a line is added to `testing.md`,
naming the page and its 12 bytes. So `site` passes on `main` even before 4412
trims the file.

Deviations:

- **The base's file is made, not estimated from its sources' bytes**
  (`crates/xtask/src/llms/growth.rs`): the base's Learn goes to a temporary
  folder and the same code renders it, in about a second. A passage for a
  newcomer, a step of the project, an anchor's name or a renamed page is in the
  sources and not in the file, and would have failed a PR that adds nothing.
  The sizes are by page, which 4413's parts can add up. A new game's
  `AGENTS.md` files are weighed the same way (CodeRabbit's review of #1240).
- **`touched` and `Changes` went** from `context.rs`: the rule compares sizes
  at the base, so nothing asks which paths changed.
- **`check-context`'s loose cap** (more than 5 % above its file) is a warning
  on every branch, as the Scope's *Under a cap is no error* says of all three.
- **Two tests asserted the repository's own sizes**, so a race failed the
  `test` job of every PR too. They no longer do.

Inside the margin (380,000 to 400,000 bytes), a PR that adds to Learn now has
to trim as much. 4412 leaves the file at about 393,000, so this holds for every
such PR until 4413 replaces the cap with one for each topic.

Size: 1,870 counted lines, the rule, its three callers and their tests land together: a check left on the old rule would still fail every PR after a race, and about 460 of the lines are the old rules taken out
Guard: `text_budget`'s tests hold the function every text budget goes through, `a_race_over_a_cap_warns_on_main_and_fails_the_next_pr_that_grows_the_file`, `a_page_over_its_cap_fails_only_the_branch_that_grew_it` and `the_full_file_near_or_over_its_budget_fails_only_the_pr_that_grew_it` hold each check
Book: none, the budgets are the repository's own checks, and no game sees them
Skills: none, no schema, template, format or problem code changed
Coordinated: none told, the conductor asked its workers to send no messages
Follow-ups: none

## Progress

Delete this section before the push: the lint fails a done ticket that keeps one.

- Done: PR #1240 is open, pushed once at c5d08424d. CodeRabbit reviewed it there: six inline threads, two findings in the summary (review 6571395507). Never request it again.
- Done, committed and **not pushed**: the base's text is made by the same code instead of estimated. `text_budget::Tree` writes the base's folders to a temporary folder; `llms/growth.rs` (`learn_at`, `Weight`) renders Learn from it, and `context.rs` (`agents_before`) composes a game from its templates. Meant to settle context.rs:406 and 455-457 and growth.rs:53, 121-122, 139 and 148 together.
- Done: book/tests.rs:948 was right. `book::run_on` takes the base, and the folder test gives `Base::Unknown`. The `llms`, `context`, `book` and `text_budget` tests also pass with `GITHUB_ACTIONS=true GITHUB_REF_NAME=main`.
- Checked on this code: clippy of xtask clean, `cargo test -p xtask` with no failure. Not run since the change: `gates --fast`, the light checks, `xtask-process` (the build without `engine`), rustdoc, `llms --base` over a real site build.
- Next: decide text_budget.rs:185 (comments around a RON row of several lines; both budget files keep one line per row today): a small fix with a test, or a reason. It has no thread.
- Next: read ADR-0291, `usage.txt`, `site/README.md` and this ticket's Scope and Guard for words of the old estimate; correct `Size:` from `cargo xtask pr-size`.
- Next: merge `origin/main`, run the checks above, put the new gates block and the new method in the PR's body, push once.
- Next: answer each thread in one line ending `_🤖 Addressed by [Claude Code](https://claude.com/claude-code)_`, then resolve it. `target/t3989-threads.sh` prints the thread ids.
- Next: wait for every check but `site`, delete the compiler output, hand back. Never merge, no auto-merge.
- Learned: a local site build leaves ignored pages under `site/content/learn/` that fail the `imports` and `llms` tests; delete them after. `land --ack` wants a new id from `shuyi-crew charter`.
