---
id: "3824"
title: "One address for a value in a data file: `compare` takes a JSON Pointer, and `ron_text`'s edits go through `apply`"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3824 — One address for a value in a data file

## Context

Found by the retro of PRs #838–#941 (2026-12-14). [ADR-0084](../../docs/adr/0084-one-description-of-a-games-types.md)
§5: "A path to one value is a JSON Pointer (RFC 6901)". The contract
keeps that everywhere but in one input, and `ron_text` has two ways to
edit a file where one is enough. Checked on `main` at 18d91cffd:

- **`compare` names a field another way.** Its input's `field` is struct
  field names joined by `.` (`hero.jump`): `CompareInput`
  (`crates/cli/src/contract/clip.rs:262-275`), read by `field_path`
  (`clip.rs:447-458`) and set by `ron_text::set_field` (`clip.rs:556`);
  its schema says the same (`crates/cli/schemas/compare.input.json:35-36`),
  and so do `docs/contract.md:471,488-490`, the CLI's help
  (`crates/cli/src/lib.rs:204`, `clip.rs:623`) and the MCP tool's
  description (`crates/cli/src/mcp.rs:1134`). Every other address in the
  contract is a JSON Pointer: `scene --path` (`docs/contract.md:351,360`),
  `patch`'s ops (3773, #919, `crates/cli/src/contract/patch.rs:148`), and
  `compare`'s own answer, whose `numbers[].path` is a pointer (`/hero/y`,
  `clip.rs:283`). A dotted name can't reach a list's item, a map's entry,
  or a field whose name holds a `.` (`r#a.b+c`, which 3819 made readable).
- **`ron_text` edits two ways.** `apply` (3417) takes `Edit`s at
  `Pointer`s and covers every edit (the module doc, `crates/assets/src/ron_text.rs:52-89`):
  a struct's field set or added, a list's item added (`-` after the last),
  a map's entry set, added or removed. Beside it are four edits by a
  `&[&str]` path, each parsing and splicing on its own:
  `append_to_list` and `set_field` (2244, `ron_text.rs:1159,1187`), and
  `set_entry` and `remove_entry` (#904, written for 2273,
  `crates/assets/src/ron_text/edit.rs:827,846`). A bug of the parser's
  class has been found in them one at a time (3818, 3819, 3821, 3823),
  and each is one more body to check.
- **Who calls the four.** In the engine: `MapText::write_back` (2273, #939)
  calls `set_entry` three times, `remove_entry` once and `set_field` four
  times (`crates/assets/src/grid_map/write.rs:227-464`), and `compare`
  calls `set_field`. The retro's note that `set_entry` and `remove_entry`
  had no caller but tests was true of #904 and is no longer: #939 uses
  them. In the game (pinned at engine `670e4f93`; `gh search code --repo
  ibasho-corp/visions-of-shuyi`, 2026-12-14): `set_field` in
  `crates/content/src/battle/tune.rs:185` and `append_to_list` in
  `crates/bots/src/skirmish.rs:12`; no `set_entry` or `remove_entry`. So
  all four stay public, with their signatures: they become shorthands for
  one `apply`. The game's `.claude/skills/work-ticket/references/live-tuning.md:46`
  names `cargo shuyi compare … --field <field>`: its pin bump changes
  that line.
- The contract's version rises only on a break ([ADR-0150](../../docs/adr/0150-the-contracts-version-rises-only-on-a-break.md),
  `docs/contract.md`, *What the version promises* and *Changing an input
  or an answer*); it is 62 on this commit (`crates/cli/src/contract.rs:96`).
  Renaming an input field breaks a client, so this is a raise. A field
  `path` beside `field` would be additive, but keeps the two addresses
  this ticket removes, so it isn't done.

`grep -rnw` over `tickets/open` (2026-12-14): 2294 plans scene overrides
through `ron_text::apply` (no conflict: it gains nothing and loses
nothing here); 2517 keeps `append_to_list`'s and `set_field`'s tests green
(they stay green here); 3761 changes where `compare` writes its GIF
(`out`), not its input's address; 3818 and 3823 fix the parser and white
space under all five functions, which keep working through `apply` in
either order. No open ticket plans a public `Pointer` constructor.

## Nick input

None.

## Scope

**In:**
- `Pointer::from_segments(segments: impl IntoIterator<Item = impl Into<String>>) -> Pointer`,
  public: a pointer from unescaped segments (`["legend", "a/b"]` shows as
  `/legend/a~1b`), so a caller holding names and keys never escapes them
  by hand. `Pointer` stays `#[non_exhaustive]`; this is an additive item.
- `set_field`, `append_to_list`, `set_entry` and `remove_entry` keep their
  signatures, docs and error variants (`NoStruct`, `NoList`, `NoMap`,
  `NoEntry`, `NotAValue`, `Parse`). Each becomes: `parse` and
  `one_value` of its value, item and key, as now (so `Parse` and
  `NotAValue` stay); a check of what is at `path` by `Node::at`, as now,
  giving the same error (`Node::at` decides, not the pointer's walk,
  which also looks through `Some` and a value's own name); then one
  `Edit` through `apply`, its `AtEdit { index: 0, error }` answered as
  `error`. The pointer is `Pointer::from_segments` of `path`'s names and
  the last segment:
  - `set_field`: `Edit::add` at `path` + `name`;
  - `append_to_list`: `Edit::add` at `path` + `-`;
  - `set_entry`: `Edit::add` at `path` + `key`;
  - `remove_entry`: `Edit::remove` at `path` + `key`.
  A field or entry that is there keeps being replaced whole. `add` there
  is a `replace` (`edit.rs`, `add`), which writes inside a `Some(…)`
  unless the new value is an option, so `set_field` of `7` at `a` in
  `(a: Some(5))` would give `(a: Some(7))` where today it gives `(a: 7)`.
  So for `set_field` and `set_entry` on a field or entry that is there,
  the edit is `Edit::replace` at `path` + `name` (`key`), with a last
  segment `Some` when its value is a `Some(…)`: that segment names the
  `Some` itself (the module doc, *Pointers*).
  `set_entry` and `remove_entry` keep choosing the entry by `map_at`'s
  match (its key text equal to `key`'s), where a pointer segment
  chooses otherwise: a segment `r#k` names a string key `"r#k"` first
  (`pointer.rs`, `map_slot`, 403–439), so in `{r#true: Some(5),
  "r#true": Some(9)}` the edit for key `r#true` must change the raw
  key's entry, and with only `"r#true"` there `set_entry` adds an
  `r#true` entry and `remove_entry` gives `NoEntry`, as today; a test
  of each. A pointer segment can't say that: `Edit::add` at `r#true`
  in `{"r#true": 9}` takes the string key (`map_slot`), and `new_key`
  writes a bare `r#k` as a string key (`edit.rs`, 523–562). So `apply`
  gains a way to edit a map's entry by its exact key, beside the
  pointer's (how is the worker's choice; the pointer's own reading
  and `apply`'s undo are unchanged, and the tests above use it).
  Their own parsing and splicing go. Where `apply` writes a different
  text than the function did, the function's existing tests decide: the
  pointer is built so they pass unchanged, or the difference is a
  `Behaviour:` line (as each now also refuses a text or a value the `ron`
  crate doesn't read, which `apply` checks and they didn't).
- `compare`'s input: `field` becomes `path`, a JSON Pointer into the file
  (`/hero/jump`; `""` is refused: the root isn't a setting). The CLI's
  `--field <name>` becomes `--path <pointer>`. The value is set by
  `ron_text::apply`: `Edit::replace` when `Node::at_pointer` finds a value
  there, else `Edit::add` (a missing field or map entry is added, as
  `field` added a missing field; a list index past the end is refused
  with `apply`'s message). `set_value` parses the text with
  `ron_text::parse` to find the value. Codes, as today's
  `a_setting_that_isnt_there_or_isnt_ron_is_refused` has them: a `path`
  that isn't a pointer (`Pointer::parse` fails), or is the root (`""`,
  which `Pointer::parse` takes, `Pointer::is_root`), is refused
  before the game starts, `SH0001` (`WRONG_ARGUMENTS`), with the message
  prefixed `path: `; an edit that fails on the file's text (the pointer
  reaches nothing `add` can make, or a value isn't RON) fails inside
  `session_edited`, so `code_of` answers `GAME_ERROR`
  (`crates/cli/src/game.rs:759`), its message prefixed `path: `.
- The contract's version rises by one over `main`'s, with its
  `versions.json` line and the regenerated schemas.

**Out (do not do):**
- Removing any of the four functions: the game calls two, and
  `MapText::write_back` reads clearer with `set_entry` than with a
  pointer it builds.
- Changing `MapText::write_back` (`grid_map/write.rs`): it keeps calling
  the four, which now go through `apply`.
- `patch`'s own `ron` parse before `apply`: 3818 (done) took it out.
- Sequences given as a map while quests are given as a slice
  (`SequenceRunner::run` takes `&BTreeMap<String, EventSequence<A>>`,
  `QuestLog::update` takes `&[QuestDef]`; [ADR-0216](../../docs/adr/0216-quests-are-conditions-over-story-variables.md)'s
  alternatives): 3826's, a separate change of `shuyi-core`'s API.

**Estimated size:** about 800 lines (code 300, tests 400, docs 100).

## Implementation steps

1. Read `ron_text.rs` (the module doc, `set_field`, `append_to_list`),
   `ron_text/edit.rs` (`apply`, `set_entry`, `remove_entry`, `map_at`)
   and `ron_text/pointer.rs` (`Pointer`, `Node::at_pointer`), and their
   tests (`ron_text/tests.rs`, `ron_text/edit/tests.rs`,
   `grid_map/tests/write.rs`).
2. Add `Pointer::from_segments` and its test (a segment with `/` and `~`
   round-trips through `Display` and `Pointer::parse`).
3. Rewrite the four as the Scope says. Run their tests unchanged; fix the
   pointer, not the tests, until they pass, and write a `Behaviour:` line
   for what can't be kept.
4. `compare`: rename `CompareInput::field` to `path` (its doc: "the value
   set, a JSON Pointer into the file (`/hero/jump`); a missing field or
   map entry is added"), drop `field_path`, set the value as the Scope
   says in a function of its own, `set_value(text: &str, path: &Pointer,
   value: &str) -> Result<String, String>`, which the `session_edited`
   closure calls, and rename the flag in `parse_compare_args` (`clip.rs:725`) and
   the help (`clip.rs:623`, `lib.rs:204`); the MCP description
   (`mcp.rs:1134`).
5. `cargo shuyi schema --out crates/cli/schemas`, `cargo xtask contract`,
   raise `contract::VERSION` and add the `versions.json` line
   (`docs/contract.md`, *Changing an input or an answer*).
6. Docs: `docs/contract.md`'s `compare` section; `docs/formats.md`'s
   editing section (`docs/formats.md:1403,1616-1640`: the four are
   shorthands for one `apply`); the `ron_text` module doc;
   `skills/shuyi-test/SKILL.md:155` and the book's
   `site/content/learn/book/tools-for-agents.md:165` (`--path
   /first_period`).

## Acceptance criteria

- [ ] `compare`'s tests in `crates/cli/src/contract/clip/tests.rs`
      (`a_value_against_itself_gives_two_identical_halves`,
      `two_values_differ_in_the_pictures_and_the_scenes_numbers`, …) pass
      with `path: "/step"` where they had `field: "step"`.
- [ ] `compare`'s edit, a function of the text, the pointer and the value
      (`set_value`), sets a list item's field (`/units/1/hp`), a map
      entry (`/legend/#`), and a field that is missing (added), each a
      unit test.
- [ ] An input with `field` is refused (`deny_unknown_fields`); `path: ""`
      and `path: "hero"` (no leading `/`) are refused with `SH0001`; a
      value that isn't RON still answers `GAME_ERROR`, as now.
- [ ] `--field` is no flag of `compare`'s; `--path` is.
- [ ] `contract::VERSION` is `main`'s plus one, and CI's `api` job passes
      with the `Breaking:` line.
- [ ] Every test of `set_field`, `append_to_list`, `set_entry` and
      `remove_entry`, and of `MapText::write_back`, passes unchanged;
      `set_field` of `7` at `a` in `(a: Some(5))` gives `(a: 7)`, and
      `set_entry` of `7` at key `1` in `{1: Some(5)}` gives `{1: 7}`,
      each a unit test.
- [ ] None of the four parses or splices text of its own: each is a check
      of the value at `path` and one call of `apply`.
- [ ] The completion notes have `Breaking: shuyi-cli: contract: compare:
      field is path, a JSON Pointer: --field hero.jump is --path /hero/jump`
      and its `migration` block, and the `Behaviour:` lines of step 3.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Pointer::from_segments` with `/` and `~`; `set_value`'s cases
  above and the refusals (`crates/cli/src/contract/clip/tests.rs`, where
  `a_setting_that_isnt_there_or_isnt_ron_is_refused` takes `path`).
- Property: for a struct text and a field name drawn as
  `ron_text/tests.rs`' `names()` draws them, `set_field` gives the text
  `apply` gives for the edit the Scope builds (`Edit::add`, or the
  `replace` of a field that holds a `Some`) at that pointer; the same for
  `append_to_list` and `-`. This keeps the shorthands shorthands.
- Snapshot / integration: the regenerated `compare.input.json`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
