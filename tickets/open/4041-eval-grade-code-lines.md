---
id: "4041"
title: "eval-grade counts code lines over the base"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4041 — eval-grade counts code lines over the base

## Context

The outside review of 2026-12-16 read the first release smoke test
(`evals/smoke/91fefa9b.md`, ticket 3459) as "about 2,700 lines over the
template, against a roughly 1,980-line reference". The two numbers are
counted differently:

- **+2,738 −518, 23 files** is `eval-grade`'s `lines_added`:
  `git diff --no-index --numstat` over every text file the agent changed
  (`crates/xtask/src/eval/grade.rs`, `count_lines` and `numstat`), less
  `left_out`'s folders, `dist` and `Cargo.lock`. Tests, `.map` levels,
  `en.ron`, `Cargo.toml`s and Markdown all count alike, the `AGENTS.md`
  the agent copied from a `grid` game among them (the log's "about 225
  lines", 3746).
- **About 1,980** is `wc -l` over `site/tutorial/10-ship`'s 18 `.rs`
  files, with comments, blank lines and 438 lines of `tests/`.

Counted alike, the reference adds +1,946 −59 over the book's first step
(`git diff --no-index --numstat site/tutorial/01-new site/tutorial/10-ship`,
36 files), and its code is 975 lines by `template_lines::count` (2921's
script). So the agent wrote about 1.4 times the reference's lines, but
nobody can say how many were code: the grade keeps one total, and the
run's game went with its scratch folder (only its empty folders are
left).

`crates/xtask/src/template_lines.rs` already sorts a game's files into
code, tests, data and setup (`kind_of`, `count_files`, `Counts`,
`File`). `cargo xtask template-lines` uses that counter (2512), and so
will 3464's `eval-lines`. The grade doesn't call it.

## Nick input

None.

## Open questions

- Q1 [technical] Does `lines_added` stay beside the new counts? | default: yes, unchanged: 2525's records and the website's numbers (2884) read it, and the new fields go beside it | open
- Q2 [technical] Are files the agent deleted from the base counted as negative code? | default: yes, each kind's count is the game's less the base's, signed, as `template-lines` would count the two folders | open

## Scope

**In:**
- `eval-grade` counts the game and its base with
  `template_lines::read_dir` and `count_files`, leaving out what
  `left_out` leaves out of `lines_added` (the web build's `dist`, the
  agent's `PROBLEMS.md` and `NOTES.md`). It writes:
  - `code`: `{ code, tests, data, setup }`, each the game's less the
    base's;
  - `code_files`: each file whose counted lines differ, with its path,
    kind, the base's lines and the game's, biggest change first.
  Both go in the grade's JSON beside `lines_added`, and `report` prints
  one line (`code +N, tests +N, data +N, setup +N`).
- `eval-record`'s summary (`crates/xtask/src/eval/record.rs`) adds
  `median_code_lines` beside `median_lines_added`.
- The `release-smoke-test` skill's §4 *lines* bullet: write the code
  lines over the base, the reference's code lines over the same base
  (3464's `eval-lines` if it is done; otherwise `cargo xtask
  template-lines` on the reference less the `blank` base), and the five
  files with the most code lines from `code_files`.
- `evals/smoke/91fefa9b.md`'s *Lines* row: a note that +2,738 counts
  every text file, that the reference counted alike adds +1,946, and
  that the run's code lines were not kept.
- `evals/README.md`'s paragraph on lines.

**Out (do not do):**
- A cap on what an agent writes (3464 caps the references; one run's
  count is not a gate).
- Keeping the agent's game in the repository.
- Changing `template_lines::count` or `kind_of`.

**Estimated size:** about 600 lines (code 200, tests 250, docs 150).

## Implementation steps

1. Read `grade.rs` (`count_lines`, `numstat`, `left_out`, `report`,
   and the JSON at about line 328), `template_lines.rs` (`read_dir`,
   `count_files`, `Counts`, `File`) and `eval/tests.rs`'s list of the
   grade's fields (about line 393).
2. In `grade.rs`, add `fn code_lines(base: &Path, game: &Path, dist:
   Option<&str>) -> Result<CodeLines, String>`: `read_dir` both, drop
   the paths `left_out` drops, `count_files` both, subtract by kind,
   and pair the files by path.
3. Put `code` and `code_files` in the JSON and the line in `report`.
   Update the field list in `eval/tests.rs`.
4. `record.rs`: `median_code_lines` from each graded run's `code.code`.
5. The skill, `evals/README.md`, and the note in `91fefa9b.md`.

## Acceptance criteria

- [ ] On the tutorial's last step over its first,
      `cargo xtask eval-grade evals/tasks/box-pushing.ron site/tutorial/10-ship --base site/tutorial/01-new`
      writes a `code.code` equal to `template-lines`' code count of
      `10-ship` less that of `01-new`.
- [ ] A file changed only in its comments adds to `lines_added` and 0
      to `code.code`.
- [ ] A `tests/` file adds to `code.tests`, not `code.code`. A `.md`
      file adds to neither.
- [ ] `code_files` lists each file whose counted lines changed, biggest
      change first.
- [ ] `eval-record`'s weekly summary has `median_code_lines`.
- [ ] The skill's §4 asks for code lines against the reference's,
      counted alike, and `91fefa9b.md`'s *Lines* row says what +2,738
      counts.
- [ ] No counting code is copied from `template_lines.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `code_lines` over a small base and game in a scratch folder: a
  code file added, one changed only in comments, a test file, a data
  file under `files/`, a Markdown file, a file deleted. `report`'s
  line. The summary's median over three records.
- Snapshot / integration: `eval-grade` on `site/tutorial/10-ship` over
  `site/tutorial/01-new` matches `template-lines` on both.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
