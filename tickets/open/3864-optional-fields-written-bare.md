---
id: "3864"
title: "An optional field is written bare in every data file a game writes in RON: one rule, not one per reader"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3864 — An optional field is written bare in every RON data file

## Context

Found by the audit of 2026-12-22, by reading. Whether an optional value
is written `x` or `Some(x)` depends on which function a module happens to
read its file with:

| Written bare | Must be `Some(…)` |
| ------------ | ----------------- |
| `audio.ron`, `.sfx.ron`, quests, part sets, one-bit maps, target profiles, a language's `ui.ron`, `play.ron` and the ship bar's cues (`parse_ron_implicit_some`) | `lang.ron` (`wide_font: Some("zh-Hans")`, `lang.rs:811`) |
| tilesets, tips and a still's `todo` (a helper per field) | corner recipes (`wobble`, `rim`, `outside`, `inside`, `corners/recipe.rs:356`) |
| | voice manifests and casts (`direction`, `voice.rs:300`, `:371`) |
| | a playtest's targets (`min: Some(1)`, `floor: Some(50)`), read with `ron::from_str` |
| | every table of a game's own through `Ron<T>` |

The two rules meet in one feature. A language's `ui.ron` takes
`max_cells: 12`, and the `lang.ron` beside it needs `Some(…)`. A
`terrain-tiles` file takes `size: (16, 24)`, and the corner recipe beside
it needs `rim: Some((…))`. An agent who learned one file writes the next
one wrong, gets a parse error, and edits it again.

RON has a switch for it, `implicit_some`. With it on, `ron` 0.12.3 still
tries `None`, then `Some(`, and only then reads the value bare
(`deserialize_option`, its `src/de/mod.rs:564`). So every file that loads
today still loads. No ticket covers it: 2515 only notes that some kinds
are read that way.

## Nick input

None.

## Scope

**In:**
- **`parse_ron` and `parse_ron_seed`** (`crates/assets/src/ron.rs`) read
  with `implicit_some` on. So do `Ron<T>`, `load_ron` and every engine
  kind.
- **`parse_ron_implicit_some`** stays, deprecated, and calls `parse_ron`.
  The engine's own calls move to `parse_ron`.
- **The playtest's files** are read with `parse_ron` where a game's tools
  read them: `examples/hello-grid/src/tools.rs:530` and `:719`,
  `examples/snake/src/tools.rs:158`, and
  `skills/shuyi-balance-bots/example/bots.rs:110`. Their errors gain a
  line and a column.
- **Everything we show is bare**: `playtest.ron` and `balance.ron` of the
  examples and the skill, `skills/shuyi-balance-bots/SKILL.md:72-76`,
  `skills/shuyi-dialogue/references/voices.md:18`,
  `site/content/learn/book/assets-and-formats.md:253`,
  `site/content/learn/book/frame-and-skins.md:247`, `:248`, `:273` and
  `:278`, `docs/formats.md:610` and `:784`, and the doc comments of the
  crates that show one.
- **The rule, once**, in `docs/formats.md`, *The rules*: an optional field
  is left out or written as its value; `Some(…)` reads too.
- Additive, so no `Breaking:` line. A `Behaviour:` line: a game's own
  tables read through `parse_ron` or `Ron<T>` take the bare form too.

**Out (do not do):**
- The fields that take only the bare form (tilesets, tips, a still's
  `todo`): they keep their helpers. Bare is the rule and they read it.
  3836 changes how the tileset's are kept.
- Files nobody writes by hand, read with a plain `ron::from_str`: saves,
  settings, session and perf records, the reveal kit, `font/atlas.ron` as
  the font tool writes it.
- The engine's own files: `template.ron`, `evals/`, a skill's
  `example.ron`.
- What the writers print.

## Implementation steps

1. Look for what could read differently: an `Option` in an `Option`, an
   untagged enum, and an enum with a variant named `None` or `Some`, in a
   type `parse_ron` reads. The audit found none in `shuyi-core`,
   `shuyi-assets` or `shuyi-ecs`. The worker searches the game's data
   types at its pin too, and says what it found.
2. Turn the switch on, deprecate the alias, move the calls.
3. Move the three playtest readers.
4. Write the guard, then change the files, the docs and the skills.
5. Run `cargo xtask skill-examples` for the skills touched.

## Acceptance criteria

- [ ] **The guard:** a table test reads, for every RON kind of
      `fuzz::registry()` with an optional field, and for the voice files,
      the corner recipe and a playtest's targets, one file with the field
      bare. It lists the kinds with none, so a kind added without a row
      fails it.
- [ ] The same files with `Some(…)` read to equal values, but for the
      three helpers of **Out**.
- [ ] `Option<Option<T>>` round-trips through `ron::to_string` and
      `parse_ron` for `None`, `Some(None)` and `Some(Some(x))`.
- [ ] A world's dump with optional components loads as before
      (`shuyi-ecs`'s tests, unchanged).
- [ ] `rg "Some\(" -g "*.ron" examples skills` finds no optional field of
      a game's data file.
- [ ] The examples' playtests answer as before.
- [ ] The completion notes have the `Behaviour:` line, and what the game's
      types showed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `parse_ron` with a field left out, bare, `Some(…)` and `None`; a
  type error in a bare field at its line.
- Integration: the guard's table; the skill's worked example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
