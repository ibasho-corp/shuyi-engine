---
id: "4737"
title: "A ticket that says `Breaking: none` is no break for the release check, the changelog and the change feed"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-27
---

# 4737 — A ticket that says `Breaking: none` is no break

## Context

**It stops the release of 0.1.1** (4727). At `afe93058`, the commit to tag,
`cargo xtask check-publish --bump` exits 1:

```text
error: v0.1.1 is a patch and holds a break: [4735] none. Release 0.2.0 instead (ADR-0264)
```

4735's completion notes say `Breaking: none`, as its acceptance asked.
`release.yml`'s `plan` job runs the same command on the tag, so the release
would be refused there, and a pushed `v*` tag can't be moved or deleted. A
rehearsal only warns.

`breaking_lines` (`crates/xtask/src/tickets.rs`) gives every line of the
notes that starts with `Breaking:`, whatever it says. Its readers:

- `changelog::read_entry` (`changelog.rs`) keeps the line, so the release
  check (`changelog/bump.rs`, 4726) counts it, and the changelog and the
  Release's text list it as a break;
- `changes::read_line` (`changes.rs`) drops it by a rule of its own, which
  misses `none; …`;
- `pr_body::says_none` (`pr_body.rs`) drops it by another;
- `api.rs`'s verdict reads the crates it names.

29 done tickets have such a line, all from before `v0.1.0`; 4735 is the first
one since. **4297, open, had the changelog's part of this written down**, and
4726 built the release check on the same function without it. This ticket takes
that part out of 4297.

## Nick input

None.

## Scope

**In:**
- **One rule for "none", in `crates/xtask/src/tickets.rs`:** a pure
  `says_none(line, mark)`. The text after the mark says none when its first
  word is `none`, in any case. A word is letters, digits, `_` and `-`, so
  `none`, `none.`, `none:`, `none,`, `none;` and `none (why)` are none, and
  `nonempty`, `none_of` and `none-such` are not.
- **`breaking_lines`, `behaviour_lines` and `security_lines` leave such a
  line out,** so every reader follows.
- `read_line`'s own check and `pr_body`'s own function go. `pr_body` calls the
  shared one for the lines of the pull request's body.
- Each caller is checked, and has a test where the list below says so.
- A text that tells people to write the line, only if it is wrong.

**Out (do not do):**
- **Filtering in `notes_lines`.** `Book: none, …`, `Skills: none, …`,
  `Follow-ups: none` and `Guard: none, …` are read through it, and there
  "none" is an answer (`docs_rules.rs`, `guard.rs`, `size.rs`,
  `ticket_commands.rs`).
- A `none` that waives a break the API gate found. That gate still asks for a
  real line that names the crate.
- The words after a "none" (2112: "none in the engine's crates. A game made
  from now on …"). The change feed drops them already, and no ticket done
  since `v0.1.0` has such a `Behaviour:` line.
- The changelog's areas and its count of pull requests: 4297 does them.
- Any published crate. `xtask` is never published.

## Implementation steps

1. Write the failing tests first: the table over `says_none`, and the release
   check over a ticket that says `Breaking: none`
   (`changelog/bump/tests.rs`, beside
   `a_patch_with_a_break_is_refused_at_the_tag_and_warned_about_in_a_rehearsal`).
2. Add `says_none`, and call it in the three readers of `tickets.rs`.
3. Take out the rules of `changes.rs` and `pr_body.rs`.
4. Read `api.rs`'s verdict with a found break and a ticket that says
   `Breaking: none`: it still fails, and still asks for the line.
5. Run the release check and the changelog as the acceptance says.

## Acceptance criteria

- [x] `Breaking: none`, `none.`, `None (why)`, `NONE, why`, `none; why` and
      `- Breaking: none: why` give no line. `Behaviour:` and `Security:` read
      the same.
- [x] `Breaking: nonempty: …`, `Breaking: none_of: …` and a real line beside
      a `none` line in the same notes still count.
- [x] `cargo xtask check-publish --bump` for a patch passes over a ticket that
      says `Breaking: none`, and still refuses one with a real break (tests).
- [x] On the branch, `cargo xtask check-publish --bump` exits 0 at 0.1.1, and
      warns only of 3052.
- [x] On the branch, with a local `v0.1.1` tag in a scratch clone that has no
      remote, `cargo xtask changelog --format keep-a-changelog --release
      0.1.1` has no `**Breaking:**` line.
- [x] `pr-body` accepts `Breaking: none` in a pull request's body, and still
      fails it over a ticket with a real break (tests).
- [x] The API gate fails a break it found when the ticket says only
      `Breaking: none` (a test).
- [x] `Book: none, …` and the other docs marks read as before.
- [x] This ticket's notes write `No break.`, not a `Breaking:` line, and have
      a `Guard:` line.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] `gates --fast` and `xtask`'s clippy and tests pass locally, with and
      without `--no-default-features`.

## Tests required

- Unit: a table over `says_none`; `breaking_lines`, `behaviour_lines` and
  `security_lines` over notes that hold a none line and a real one;
  `changes::read_line`'s callers on `Behaviour: none; …`; `pr_body` and the
  API verdict as above.
- The release check and both changelog formats, over a ticket whose only line
  says none.

## Completion notes

`says_none` in `crates/xtask/src/tickets.rs` is the one rule, and
`breaking_lines`, `behaviour_lines` and `security_lines` leave such a line
out. `changes::read_line` and `pr_body` lost their own rules. `read_line`
now returns a `Line`, not an `Option`: nothing is left for it to refuse.
The API gate's code didn't change; a test shows that a line that says none
never waives a break it found. 2523's sentence saying `breaking_lines`
returns the none lines is corrected.

Deviation: `the_classes_name_real_commands_and_the_split_readers`
(`workflows/reuse.rs`) already failed without the `engine` feature, on the
engine-only `check-imports`. The last acceptance line needs that run, so the
test now allows a command a light build leaves to the engine.

No break.

Book: none, only `xtask` changes, which is never published.

Skills: none, no skill tells anyone how a none line is read.

Coordinated: 4730 (it owns its `check_known_bugs` in `tickets.rs` and its
skill lines; this ticket edits neither, and merges first).

Coordinated: 4727 (no workflow changes here).

Follow-ups: none

Guard: `a_none_line_is_no_line_of_any_of_the_three_marks`,
`a_line_that_says_none_is_no_break_at_the_tag`,
`a_line_that_says_none_is_in_neither_format`,
`a_tickets_none_lines_are_not_in_the_feed` and
`a_line_that_says_none_never_waives_a_break`
