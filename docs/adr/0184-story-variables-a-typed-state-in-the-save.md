# ADR-0184: Story variables: a typed state the game keeps in its save, declared, set and tested in `.dlg`

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 2140 (this), 2141 (event sequences and quests over
  it), 2202 (Yarn Spinner and Ink map onto it), 2721 (`VnState` keeps one),
  2728 and 2731 (the mystery module reads one)
- **Amends:** ADR-0016 §2 (`VnState`'s variables are a `StoryState`) and
  §5 (the check is "never declared")
- **Governs:** `crates/core/src/story.rs`, `crates/assets/src/dialogue.rs`,
  `crates/ui/src/dialogue/player.rs`

## Context

A story remembers what happened: the player met the smith, paid the toll,
has 3 keys. Before 2140 the engine kept none of it:

- `.dlg`'s only condition was `@if <character>`, settled when a scene
  starts (game ADR-0055): `Scene::resolved` drops every `@if` block's
  other part before the first line plays.
- `DialoguePlayer` kept the portraits, the caption, the music and the
  game's `Stage`, and nothing a line sets and a later line reads.
- `shuyi_core::save` names a save's version; what a save holds is the
  game's, and there was no story type to put in it.

ADR-0016 §2 assumed `VnState` would hold "the dialogue variables `.dlg`
already has", and §5 checks "a variable read before any line sets it".
2202 must map Yarn Spinner's and Ink's variables onto something. The two
formats agree on the shape: Yarn declares a variable and its default with
`<<declare $name = value>>`, its type fixed by the default, and writes
variables with a `$` sigil; Ink declares one with `VAR name = value` at a
file's top. Both offer `true`/`false`, numbers and strings, `and`, `or`,
`not`, comparisons and arithmetic.

The core is pure and deterministic, with no floats in a simulation
(ADR-0002 §2, ADR-0032), and a turn game's state changes only through
commands (`AGENTS.md` rule 5).

## Decision

### 1. One story state, in the core, kept in the game's save

`shuyi_core::story` (pure, `no_std`):

- **`VarName`**: `$`, then a lowercase letter, then lowercase letters,
  digits and `_`, at most 32 bytes. The sigil is Yarn's, so a bare id
  in a test stays a character's id.
- **`Value`**: `Bool`, `Int(i64)` or `Text` (ASCII in `.dlg`). No float:
  a fractional number is refused where it is read.
- **`StoryDecls`**: each variable's default, whose type is the
  variable's. Built in code (`StoryDecls::new().bool(..).int(..)`) or
  read from `@var` lines.
- **`StoryState`**: a `BTreeMap<VarName, Value>`, serialized as a map, so
  a game puts `story: StoryState` in its own save type and `state_hash`
  sees stable bytes. `StoryDecls::start()` is every default;
  `StoryState::complete(&decls)` adds the defaults a save made before a
  variable was declared lacks, so declaring a variable needs no new
  `SaveFormat::VERSION`.
- **`Change`**, `StoryState::changes_since` and `StoryState::apply`: a
  turn game sends what a scene set as one command, and the state changes
  only through it.
- **`Expr` and `Test`**: `true`, `false`, whole numbers, `"text"`,
  `$name`, a bare id (that character is there), `not`, `and`, `or`,
  parentheses, `== != < <= > >=`, and `+` and `-` on numbers, which
  saturate at the `i64` bounds. At most 16 levels (each operator, and each
  pair of parentheses the parser enters). Each is parsed from text,
  type-checked against `StoryDecls` (`Expr::kind_in`, `Test::check`), and
  evaluated with `Test::holds(&StoryState, &dyn Fn(&CharacterId) ->
  bool)`. A variable the state lacks (never declared, or a hand-edited
  save) makes its comparison false and its arithmetic 0, and reads as
  false alone: evaluating never panics.

### 2. `.dlg` declares, sets and tests them

- `@var $name <literal>`, at a file's top, before its first scene:
  declares a variable and its
  default. Files' declarations merge; one name declared with two
  defaults is an error naming both files and lines. `parse_dlg_file`
  reads them into `DialogueFile::story`, and `Scripts::story` holds the
  merge.
- `@set $name = <expr>` where a step goes: `Step::Set`, played when
  playback reaches it.
- `@if <test>` where the test is more than one bare id: `Step::IfTest`,
  tested **when playback reaches it**, after the `@set` lines before it.
  `@if scout` stays `Step::If`, settled when the scene starts as before
  (game ADR-0055 is unchanged). A test that mixes the two (`@if scout and
  $trust > 2`) is an `IfTest`, and `Scene::conditions` lists its
  characters too. Any one word that reads as an id is a character, as
  it always was: `@if true` asks whether a character called `true` is
  there, and `@if 7th` whether `7th` is. A test that is one word is
  written in parentheses, `@if (true)` or `@if (3)`, and `print_scene`
  writes it so.
- `Step` is `#[non_exhaustive]` from this change on: a game's match over
  it ends with `_`, and later steps break nothing.

### 3. Checked with file and line

`check_scene_in` (and `ScriptsCheck`, over every file's declarations)
reports a variable read or set but never declared, a type that doesn't
fit (`$gold == true`; `@set $met = 3` for a true-or-false), and an `@if
<test>`'s parts that leave different screens, captions or directives in
force, as an `@if <character>`'s do. A fractional or out-of-range number
and a test past 16 levels are parse errors. With declarations in place,
ADR-0016 §5's "a variable read before any line sets it" is "a variable
never declared": every declared variable has its default from the start.
`check_scene` alone checks against no declarations.

### 4. Played over a story

`DialoguePlayer::with_story(scene, hooks, present, &story)` plays a scene
over a copy of the game's story: `story()` is the copy as the scene has
left it, `story_changes()` what it set. An `@if <test>` it reaches is
replaced in its copy of the scene by the part that plays. `new` plays
over an empty story; `from_text_box_with` plays the `@set` lines before
the box it starts at. `ParsedScene::text_boxes_with` and
`text_box_at_with` walk a scene the same way, for a preview's Lines tab,
whose Switches tab gets a switch for each true-or-false variable the
scene's tests read.

## Consequences

- A game keeps its story in its save as plain data, and a turn game
  applies a scene's changes as one command: replays and `state_hash`
  see them.
- 2202 maps Yarn's `<<declare>>`, `<<set>>` and `<<if>>`, and Ink's `VAR`,
  `~ x = …` and conditions, onto these lines; 2141 builds event
  sequences and quests over the same state; 2721's `VnState` keeps one.
- The game's exhaustive matches over `Step` break once (a `Breaking:`
  line in 2140), and no later step breaks them.
- Story text in a test is ASCII; a writer can't compare against a
  non-ASCII text literal. A translated name is a `{token}`, not a
  variable.
- No `@elif`, functions, random numbers or floats: a writer reads a test
  at a glance, and anything more is the game's code (`shuyi-script`
  stays for rules).

## Alternatives considered

- **Every `@if` tested at playback** — would change when an `@if scout`
  is settled, which game ADR-0055 relies on (a block's lines are no part
  of the scene for those absent, read or skipped). Only the new kind is
  tested at playback.
- **Variables in the player only, not in the core** — a turn game's
  state could not hold them, and `state_hash` and replays would miss
  them.
- **Rhai (`shuyi-script`) for tests** — a script language where a writer
  needs a few operators; its values include floats, and its errors are
  found when it runs rather than by `shuyi check`.
- **Undeclared variables, typed where first set** — Yarn moved from this
  to `<<declare>>` for the same reason: a typo becomes a new variable,
  and "read before set" can only be checked path by path.
