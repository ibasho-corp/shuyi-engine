---
id: "3933"
title: "`cargo xtask api` fails an argued exhaustive type with no `//` reason, and the ones argued before ADR-0195 are marked in a group that only shrinks"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3933 — `cargo xtask api` fails an argued exhaustive type with no `//` reason, and the ones argued before ADR-0195 are marked in a group that only shrinks

## Context

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
§1 lets an exhaustive public type stay exhaustive only when it is
**argued**: listed in `tools/exhaustive.ron` as `plain`, `closed` or
`private`, "with a `//` comment above its line that says why it can't
grow". That comment is asked for in prose only: ADR-0195 §1, the file's
header (its third bullet), the `write-ticket` skill (step 4) and the
`work-ticket` skill (§3, *Public API*). `crates/xtask/src/api/exhaustive.rs`
reads the file with `ron`, which drops comments, so an argued type can
land with no reason given. `AGENTS.md` rule 14: a sentence in a skill is
not a guard.

3556 (done) and its split, 3901 (`shuyi-ui`), 3902 (`shuyi-assets`) and
3903 (`shuyi-cli`), all done, moved or argued every `open` type of those
crates; 3904 (open) does the rest and removes the `open` kind. The guards
they left: `cargo xtask api` fails an exhaustive public type the file
doesn't list, the `open` list only shrinks, and the constructor check
(ADR-0151) reads `#[non_exhaustive]` and `private` types. None reads the
reason.

**The size of the gap**, measured on `origin/main` at `406e47965`
(2026-12-11), with this ticket's grouping rule (step 1): 529 argued paths,
353 type names, sit under no comment. By crate: `shuyi-core` 124 paths
(51 names), `shuyi-assets` 52 (49), `shuyi-ui` 212 (138), `shuyi-cli` 45
(35), and the eleven small crates 96 (80: `shuyi-platform` 28, `shuyi-app`
6, `shuyi-sound` 23, `shuyi-sound-out` 4, `shuyi-playdate` 12,
`shuyi-alloc-count` 3, `shuyi-embed` 2, `shuyi-script` 2, `shuyi-net` 12,
`shuyi-procgen` 2, `shuyi-server` 2). A reader can check a reason only
when its writer read the type: 353 of them is five PRs of reading, not
one. This ticket builds the check and marks the gap; 3934 to 3938 close
it, one crate (or the small crates together) a ticket, as 3556's split
did for `open`.

## Nick input

None. ADR-0195 already asks for the comment; holding it with a check is
technical.

## Scope

**In:**

- **The reader.** `exhaustive.rs` gains its own reader of the file's
  text: `ron` keeps no comments. It reads tokens (strings, comments,
  newlines, the rest), not lines, so a list on one line reads as one
  over many (the unit tests write both).
- **How a comment covers a path** (decided here, written into the
  file's header and ADR-0209): inside a `plain`, `closed` or `private`
  list, a block of `//` lines that each start their line covers every
  path after it, on its own line or on later ones, up to the next such
  comment, a blank line or the list's `]`. A path covered by no comment
  fails. So one reason may head a group of lines (the image formats'
  unit structs), and a type's re-export paths share its reason on one
  line. A comment at the end of a path's line, or a `/* */` comment,
  covers nothing. Comments in an `open` list are not read: `open` asks
  for none.
- **The marker for the gap.** A comment block whose first line starts
  `// Not argued yet` covers its group as a reason would, and is no
  reason: it marks paths argued before ADR-0195 asked for one. Each path
  it covers must be, in the base's file, under the marker too. A path the
  base argued, listed `open`, or didn't list fails: the group only
  shrinks, as the `open` list did. With no base file the rule doesn't
  apply, as for `open`, nor with a base that has a bare argued path: such
  a base is from before this check (this PR's own), and under the group
  rule it reads some marked paths as covered by a reason meant for the
  line above.
- **The real file:** every uncovered argued path of `tools/exhaustive.ron`
  goes under a marker naming the ticket that argues it: `shuyi-core`
  3934, `shuyi-assets` 3935, `shuyi-ui` 3936, `shuyi-cli` 3937, the
  small crates 3938. The existing reasons stay, and where one now
  covered lines it didn't mean to (the 2231 reasons in `shuyi-assets`,
  the RFC 6902 one in `shuyi-cli`), the marker after it ends its group.
- **The docs:** the file's header says the rule and that the check holds
  it; ADR-0209 extends ADR-0195 §1 with the rule and the marker (an
  accepted ADR is not edited: the adr-index bot writes ADR-0195's
  changed-by line pointing at ADR-0209); the `write-ticket` and
  `work-ticket` skills' sentences on the comment say the check holds it.
- **The follow-ups**, written in this PR: 3934 to 3938, each `MVP` and in
  2005's `blocked_by`; 3938, the last, removes the marker.
- No type changes kind or moves: no break.
- **Either order with 3904:** if 3904 is done, the reader meets no `open`
  list and its `open` branch goes (3904 removed the kind); if not, the
  reader skips `open` lists, and 3904's types argued out of `open` need a
  real reason (the marker refuses them, as the base listed them `open`).

**Out (do not do):**

- Writing the 353 reasons: 3934 to 3938.
- Judging whether a reason is true: a reviewer reads it (CodeRabbit,
  ADR-0174). The check asks only that one is there.
- A path appended to a group that already has a reason inherits it; the
  check can't tell. The ADR names this.
- Removing the `open` kind, or moving any `open` type: 3904.
- `tools/constructors.ron`'s reasons: a separate list, already required
  by its parser.

**Estimated size:** about 900 lines (code 250, tests 250, data 80, docs
and tickets 320), counted from the steps and doubled; the tickets are
left out of `pr-size`.

## Implementation steps

1. `crates/xtask/src/api/exhaustive.rs`: a tokenizer over the file's text
   (strings, `//` comments with whether each starts its line, newlines,
   identifiers, punctuation; `/* */` skipped) and a reader that walks the
   tokens: a string followed by `:` and `(` names the crate; `plain`,
   `closed`, `private` or `open` followed by `:` and `[` opens a list; in
   a list, the cover rule of the Scope gives each path a `Cover`
   (`Reason`, `Unargued` or `Bare`).
2. `pub fn reasons(file: Option<&str>, base: Option<&str>) -> Vec<Problem>`:
   a path of an argued kind with `Cover::Bare` is
   `Problem::NoReason { krate, kind, path }`; one with `Cover::Unargued`
   that the base didn't have under the marker (a base with no bare argued
   path) is `Problem::NewlyUnargued { krate, path }`. Each problem's text
   says what to write.
3. `crates/xtask/src/api.rs`: `run` extends the exhaustive problems with
   `exhaustive::reasons` of the head's and the base's file, so the error
   and the summary's section show them.
4. `tools/exhaustive.ron`: the markers (a scratch script, as the Scope
   says), and its header.
5. ADR-0209, the two skills' sentences, the follow-up tickets, their
   roadmap rows, 2005's `blocked_by`, and 3904's clause.

## Acceptance criteria

- [x] A unit test of `exhaustive.rs` fails a `plain`, a `closed` and a
      `private` path with no comment above it, and passes each with one.
- [x] A unit test shows a comment covering every path of its group, a
      blank line, a new comment and the list's end ending it, and a
      comment at a line's end covering nothing, on a list written on one
      line and on many.
- [x] A unit test fails a path under the marker that the base argued,
      listed `open` or didn't list, and passes one the base had under the
      marker or under no comment; with no base, nothing fails.
- [x] A unit test reads the real `tools/exhaustive.ron` and finds no
      problem, so `cargo test -p xtask` holds the file too.
- [x] `cargo xtask api` runs the check (`api.rs`'s `run`).
- [x] The file's header and ADR-0209 state the rule and name the check;
      ADR-0209 extends ADR-0195 §1.
- [x] 3934 to 3938 are written, `MVP`, in 2005's `blocked_by`, with
      roadmap rows.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`exhaustive.rs`): the cover rule, `NoReason` for each argued
  kind, the marker's base rule, the real file.

## Completion notes

`exhaustive::reasons` (`crates/xtask/src/api/exhaustive.rs`) reads
`tools/exhaustive.ron`'s text with its own tokenizer and fails a `plain`,
`closed` or `private` path no `//` comment covers (`Problem::NoReason`),
and a path under `// Not argued yet` that the base didn't have under it
(`Problem::NewlyUnargued`). `api.rs`'s `run` adds them to the exhaustive
check's problems. A unit test runs it over the real file and checks the
reader finds as many paths as `ron` does, so `cargo test -p xtask` holds
the file too. 33 markers cover the 529 paths left, each naming 3934 to
3938; ADR-0209 records the rule.

Deviations:

- **A base from before the check holds the marker to nothing.** The
  Scope first let a marked path pass when the base had it under the
  marker *or under no comment*. Under the group rule, `main` reads the
  lines after 2231's two reasons and the RFC 6902 one as covered by
  them, so this PR's own markers over those lines would fail. The rule
  now skips a base that has any bare argued path (only a base from
  before the check has one); the Scope and step 2 say so.
- The cover with no comment is `Cover::Bare`, not `Cover::None` (clearer
  beside `Option`); an empty `//` block covers as no comment.
- Five fixtures of `api/tests.rs` gained a reason, as the check now asks
  of them; one test asserts `run` reports a missing reason.
- From CodeRabbit's review: the tokenizer reads nested `/* */` comments
  to their outer end, and the reader finds a crate or a list with a
  comment between its `:` and its bracket (a test each). A list opens at
  its `[`, so a comment before the bracket is no reason for it, and a
  line holding a `/* */` comment is no blank line. And CI's
  `changes` filter now sets `crates` (the `api` job) for a PR that
  changes only `tools/exhaustive.ron` or `tools/constructors.ron`: such a
  PR skipped the job, so neither the marker's base rule nor the `open`
  list's ran on it (`.github/workflows/changes.yml`).

Guard: `the_real_file_gives_every_argued_path_a_reason` and the `api` job's `exhaustive::reasons` fail an argued path with no reason, and a marked path the base had reasoned
Book: none, an xtask check of the repository's own list; no game-facing item changed.
Skills: none, the skill pack is untouched; the repository's `write-ticket` and `work-ticket` sentences name the check.
Coordinated: no overlap reported by the ten sessions told (3921, 3924, 3925, 3926, 3927, 3928, 3931, 3939, 3768, 3571); 3904 (no session) gets an either-order clause.
Follow-ups: 3934, 3935, 3936, 3937, 3938
