---
id: "4735"
title: "Every shuyi command a new game's own texts name is one that exists, options included"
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

# 4735 — A new game's texts name real commands

## Context

0.1.1's release smoke test (4727, 2026-12-27, at 5c45d4e45) judged one miss
a *break*, "the docs were wrong", so the release waits for this ticket
(`docs/releasing.md`, *Before a release*, step 4).

The grid template's `crates/rules/AGENTS.md`
(`templates/shuyi-default/stages/top-down-grid/`, line 34) lists `cargo shuyi
frame-png stage.png --script "Enter Right"`. `frame-png` has no `--script`: it
answers `unknown option: --script` and exits 2. `--keys` is the option. The
agent copied the line, failed, and read the right one in the usage. 0.1.0
shipped the same line.

**Why no check saw it.** `shuyi check-skills` (`crates/cli/src/skills.rs`,
`commands_in`) checks that each `shuyi <command>` in the skill pack's code is
a command, never its options. Nothing checks the templates' texts at all.

**2556** (open) knows the line. It gives `frame-png` a `--script`, a wider
change to four parsers, which a patch release doesn't need.

## Nick input

None.

## Scope

**In:**
- The line says `--keys "Enter Right"`.
- Every other `shuyi` command that a new game's texts name: the Markdown
  files of `templates/` (the base, each stage, the private files' part and
  any other) and of `skills/`, which `shuyi new` and `shuyi add` copy. Fix
  each that names a command or an option that doesn't exist.
- **The guard,** a test in `crates/cli`: each `shuyi <command>` in the code of
  those files is a command, and each `--option` after it is one that the
  command's usage names. `contract::flags` has the parts: `usage(op)` and
  `flags_in`. An option that comes from the game (its start options, a
  feature: `web --<feature>`) is no error where the usage says that the
  command takes them. The test names the file, the line and the option.

**Out (do not do):**
- `frame-png --script`, the one list of step flags, and the rest of 2556. The
  handoff: 2556 no longer counts on this line, which holds before and after it.
- A new check in `shuyi check-skills`: it would fail a game's own skills
  at an engine update. The test is the engine's alone.
- The site's pages and the examples. The same wrong line isn't there
  (searched for `frame-png` with `--script` on 2026-12-27; the ROADMAP's row
  of 2556 and ADR-0005's early sketch are the only other places).
- Any change to the public API or to what a command does.

## Implementation steps

1. Write the test first. It fails on the line above, and lists the others.
2. Fix the texts.
3. A template's edit moves `crates/cli/src/template/plans.golden`: bless it,
   and read that its diff holds these files alone.

## Acceptance criteria

- [x] The test fails on the text as it was at 5c45d4e45, with the file, the
      line and `--script`, and passes after the fix.
- [x] It fails on a command that doesn't exist, in a template's text and in a
      skill's.
- [x] `cargo shuyi frame-png stage.png --keys "Enter Right"` draws a picture
      in a game made with `shuyi new --template grid`.
- [x] The completion notes have a `Guard:` line naming the test, and
      `Breaking: none`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard over the shipped texts, and its two failing cases.

## Completion notes

The grid template's `crates/rules/AGENTS.md` now says `frame-png stage.png
--keys "Enter Right"`. The guard found no other wrong command or option in the
Markdown files of `templates/` and `skills/`. It reads each command's usage as
`--help` prints it (`help::text`), and allows the grid stage's start option
`--seed` on the commands that take a game's options. Checked by hand: the
corrected line draws a picture in a game made with `shuyi new --template grid`.

Coordinated: 4727 (its `docs/releasing.md` steps are untouched here, and this
lands first), 4730 (no shared file; it lands after).

Guard: `every_command_and_option_a_new_games_texts_name_exists`
(`crates/cli/src/help/tests/named.rs`) reads every Markdown file under
`templates/` and `skills/`.

Breaking: none

Book: none, no command changed: only a template's wrong line.

Skills: none, the skill pack named no wrong command.

Follow-ups: none
