---
id: "3811"
title: "A game on the short path adds its modules' formats and import settings, which its data, bake and check read with"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3811 — A game on the short path adds its modules' formats and import settings

## Context

Found by 3518's outside module (`tools/outside-module/`). A module's
`[package.metadata.shuyi]` names "the function a game's `formats()`
calls to add the module's formats" (`formats`, ADR-0041 §2;
`shuyi_probe::formats` registers a format and a section of import
settings). A game on the short path (ADR-0036) has no `formats()` to
call it from:

- `BasicData::formats()` (`crates/ui/src/basic.rs`) is a fixed list;
- `BasicTools::bake` (`crates/cli/src/basic.rs`) hands the bake
  `BasicData::<A, T>::formats()`, and `Bake::bake` runs
  `formats.check_import_settings(bundle)` over every `.meta` file
  (`crates/assets/src/pack/bake.rs`), so a file of the module's section
  (the probe game's `greeting.probe.meta`, `(shout: (shout: true))`) is
  "a section no one registered", and a release export of the game
  fails.

The probe game reads its own part with a `Formats` of its own in its
`Own` function, which works at run time and leaves the bake to fail.

Not a break: a method is added; a game that doesn't call it sees nothing
change.

## Nick input

`None.`

## Scope

**In:**
- `BasicGame::formats(add: fn(&mut Formats) -> Result<(), RegisterError>)`,
  none until said: what it adds goes on top of `BasicData::formats()`
  wherever a short-path game's formats are made (its data's load, its
  `Own` reads through `BasicData`, `BasicTools::bake`, and the check of
  2571 when it lands).
- `Own<T>` reads with those formats: it takes `(&Formats, &Bundle)`, or
  the formats reach it another way the session chooses, recorded in the
  ticket's notes. If that changes `Own`'s signature it is a break, and
  this ticket moves to MVP and into 2005's `blocked_by` before its code.
- The probe game calls `BasicGame::formats(shuyi_probe::formats)`, and
  its test bakes its files with `BasicTools` (`shuyi-cli` as a
  dev-dependency) without an error.

- **Either order with 3849:** if 3849 is done, register each module's `Packed<K>` so its `BasicGame::bakes` hook bakes them too; if not, nothing to do (3849 bakes the formats this ticket registers when it lands).

**Out (do not do):**
- `shuyi add` writing the call into a game: 2526.
- **Either order with 2571:** if 2571 is done, its check reads the
  formats this adds; if not, nothing to do here (2571 reads the
  `GameBake`'s formats, which this fills).

## Implementation steps

1. Add the method and carry the function into every place the scope
   names.
2. Tests in `crates/platform/src/basic/tests.rs` and
   `crates/cli/src/basic/tests.rs`: a game with a module's format and
   section loads and bakes; without the call the bake names the section.
3. The probe game.

## Acceptance criteria

- [ ] A short-path game that adds a module's formats bakes a `.meta`
      file of the module's section without an error (test).
- [ ] Without the call, the bake's error names the section (test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two bake cases; the data's load with the module's format.
- Integration: the probe game's bake.

## Completion notes

*(Filled in by the session that completes the ticket.)*
