---
id: "3903"
title: "Before the first release, shuyi-cli's growable types outside the contract are under ADR-0039: its `open` types moved or argued"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3556"]
nick_input: none
completed: 2026-12-04
---

# 3903 — Before the first release, shuyi-cli's growable types outside the contract are under ADR-0039: its `open` types moved or argued

## Context

3556 (done) did ADR-0195's first part: the constructor check reads
`Result<Self, _>`, `Option<Self>` and `private` types, the deprecated
aliases are gone, and the errors, outputs, events and problems and the
contract's answers moved under ADR-0039. It split the rest one crate a
ticket, as its **Split** said, at 1,500 counted lines: this ticket is
`shuyi-cli`'s, outside `shuyi_cli::contract` (3556 moved the contract's answers).

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
(amending ADR-0039's *When*): before a crate's first release, every
exhaustive public struct and enum is either **moved** under ADR-0039
(`#[non_exhaustive]` and a constructor that takes no two neighbouring
numbers, ADR-0151; or private fields with `#[must_use]` setters, kind 8)
or **argued** (`plain`, `closed` or `private` in `tools/exhaustive.ron`,
with a `//` comment above its line saying why it can't grow, in words a
reader can check). Nick's decision of 2026-11-14 (*no run of breaking
versions after the MVP*, quoted in 2005's Context) is why: each type
that ships exhaustive and grows later is a major version.

**The open types**, as `tools/exhaustive.ron` lists them under `open`
when 3556 merged: 57 paths, 55 names:

`Against`, `Agent`, `Answer`, `Answered`, `Applied`, `Atlas`,
`BitmapFont`, `Build`, `BuildInputs`, `Catalog`, `CheckKeys`,
`CheckText`, `Choice`, `Concerns`, `Credited`, `Dirs`, `EngineFile`,
`Entry`, `ExportCx`, `ExposedEntry`, `ExposedFile`, `ExposureReport`,
`FileKind`, `Finding`, `FindingKind`, `FontAtlas`, `FramePngCell`,
`Frontmatter`, `GameProgram`, `GlyphTile`, `GlyphTiles`,
`Identity`, `Job`, `Machine`, `ModuleCrate`, `Node`, `Options`, `Pack`,
`Planned`, `Question`, `Reply`, `Request`, `RunCx`,
`Searched`, `Skill`, `SkillCopy`, `StartOption`, `Step`,
`TargetSetting`, `Template`, `Tools`, `Unwanted`, `Violation`, `Web`,
`WideFont`. `Finding` here is `shuyi_cli::export::disclosure::Finding`,
not the contract's (3556 moved that one).

Read the list again from the file when you start: a PR that grew a type
in between moved it already.

**What the game names** (3556's search, 2026-12-03): the game's tools
(`crates/tools/src/skirmish.rs`, `crates/tools/src/game_tools.rs` and
its tests) implement `GameTools` and call the contract's operations;
which of this list they build or match is this ticket's first search.

**What the search found** (the game's `origin/main` at `687b14b1`,
2026-12-04, `git grep`): the game builds six of these by literal and
matches none. `crates/tools/src/content_layer.rs` builds a `CheckKeys`
with `..keys.clone()`; `crates/tools/src/game_tools/tests.rs` builds
`lang_status::Options` and `WideFont`; `crates/tools/src/lettering.rs`
builds a `BitmapFont`; `crates/tools/src/skill_pack.rs`'s tests build a
`Skill` and a `Pack`. It assigns `frame_png::Options`' fields, which
still compiles. Nothing outside `shuyi-cli` in this repository builds
or matches one: the workspace checks with all 55 types marked.

**Decided** (technical, `AGENTS.md`): 53 names move, at 55 types (the
three `Options`). Two are argued `plain`: `catalog::Answered`, a
concern's id and its answer's id, and `skills::Skill`, a folder's name
and its files. Constructors only where the game builds a type and no
`default()` serves: `BitmapFont::new(cell_w, cell_h)` (a width then a
height, listed in `tools/constructors.ron`), `WideFont::new(set, path)`
and `Pack::new(skills)`. `CheckKeys` and `lang_status::Options` are
ADR-0039 kind 4: `default()` or a clone, then fields assigned.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- Every `open` type of `shuyi-cli`, at each of its paths, moved or argued
  (ADR-0195), the errors and the answers first if any are left.
- Each constructor added follows ADR-0151, and each name is US-spelled
  (ADR-0170, `cargo xtask api-text --check`).
- The book's chapter on public types and `skills/`' text on building
  engine types, where they show a type built by literal that now has a
  constructor (the `document` skill).

**Out (do not do):**

- The engine's own `_` arms beyond what the build needs: 2097.
- Splitting `shuyi-cli` into a contract crate: 3517.
- Traits (ADR-0039 kind 7) and struct-like enum variants (kind 6's last
  sentence).
- Pruning duplicate re-export paths: each path is moved or argued as it
  is.

**Estimated size:** about 1,600 lines (code 750, tests 450, data 200, docs 200), counted from the steps and doubled.

**Split:** past 1,500 lines, finish the module in progress and open the PR; split the modules not yet done into a new ticket, `blocked_by` this one, milestone MVP, added to 2005's `blocked_by`.

## Implementation steps

1. For each name, at each of its paths: grep `tickets/open`
   (`grep -rnw '<Name>' tickets/open`): a ticket that adds a field or a
   variant now adds it to a `#[non_exhaustive]` type, and needs no change.
2. Decide moved or argued, by ADR-0039's kinds: a view, a config, an
   input, a report or a kind of thing grows; a value whose fields are its
   whole meaning, or a closed set, may be argued. Argue a type only with a
   reason a reader can check.
3. A moved type: `#[non_exhaustive]`, and a constructor when another crate,
   a template, an example, a snippet, a skill or a game builds it (ADR-0039
   kinds 2 to 4; ADR-0151 for its arguments, which `cargo xtask api`
   checks against `tools/constructors.ron`). Fix each literal and each
   exhaustive match in other crates, `templates/`, `examples/`,
   `site/snippets` and `skills/`, adding only the `_` arms the build needs
   (2097 checks the engine's own arms after the MVP).
4. Take each moved path out of the crate's `open` list, and move each
   argued one to its kind with its comment. At the end the crate's
   `open` list is gone.
5. Write a `Breaking:` line and a `migration` block for every break of
   the public API a moved type makes, whether or not the game uses it
   today (one line per crate where one sentence covers them, as
   `tickets/README.md` allows). Then search the game at the pin the PR
   sees (`gh search code --repo ibasho-corp/visions-of-shuyi '<Name>'`,
   or a checkout's `git grep` at `origin/main`): each literal, each
   struct pattern without `..` (in a `let`, or an arm of a match that has
   a `_` arm too), and each match of a moved enum without a `_` arm, it
   writes is a `find` of its block. Code that still compiles after the
   move (a value built by a function, a pattern with `..`) is none.

## Acceptance criteria

- [x] `shuyi-cli` has no `open` list in `tools/exhaustive.ron`.
- [x] Each type that left `open` for `plain`, `closed` or `private` has a
      `//` comment above its line saying why.
- [x] Each moved type a game builds has a unit test building it through
      its constructor (so its mutants die).
- [x] Completion notes: a `Breaking:` line with a `migration` block for
      each break a moved type makes, the game's literals and matches as
      its `find`s.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one test per moved type that a game builds, building it through
  its constructor.
- Integration: `crates/ui/tests/it/growing_types.rs` (or the crate's own
  `tests/`) gains a case for a moved enum a game matches, with its `_`
  arm.

## Completion notes

**What was done.**

- **53 names moved, at 55 types** (the three `Options`): each is
  `#[non_exhaustive]` (ADR-0039 kinds 2 to 6). The workspace, the
  templates, the examples, `site/`, `skills/`, `evals/` and
  `tools/outside-module` build none by literal and match none of the
  enums: `cargo check --workspace --all-targets` passed with all 55
  marked, and a grep of the rest found no literal.
- **Two argued `plain`**, each with its `//` comment in
  `tools/exhaustive.ron`: `catalog::Answered` (a concern's id and its
  answer's id, the pair ADR-0041 names) and `skills::Skill` (a folder's
  name and its files; what a skill says of itself is in its SKILL.md).
  `shuyi-cli` has no `open` list.
- **Constructors where the game builds a type** and no `default()`
  serves: `BitmapFont::new(cell_w, cell_h)` (no glyph yet; a width then
  a height, listed in `tools/constructors.ron`), `WideFont::new(set,
  path)` and `Pack::new(skills)`, each with a unit test. `CheckKeys` and
  `lang_status::Options` are kind 4: `default()` or a clone, then fields
  assigned; their `Default` is derived and has no mutants.
- **`crates/cli/tests/it/growing_types.rs`** builds the game's six types
  from outside the crate as the game will, and matches `SkillCopy` with a
  `_` arm. The game matches none of the moved enums, so that case stands
  for any game that does.
- **The game's search** (step 5): `git grep` of the game's `origin/main`
  at `687b14b1` (2026-12-04). It builds `CheckKeys`,
  `lang_status::Options`, `WideFont`, `BitmapFont`, `Skill` and `Pack`
  by literal; `Skill` stays `plain`. It assigns `frame_png::Options`'
  fields and names `bake::Job` as a type, which still compile.

**Deviations.**

- **No constructor for `Searched`**, which `TunableStage::search`
  returns: only `Tunable<S>` implements the trait, here and in the game.
  No ticket: a game that implements `TunableStage` itself gets
  `Searched::new` in the PR that needs it (ADR-0039 *When*).
- **The local `cargo xtask api`** ran the exhaustive and constructor
  checks clean; its one error was `cargo semver-checks` failing to make
  its placeholder manifest for `shuyi-platform` on this machine (a path
  it couldn't canonicalize), which CI's `api` job runs.

Book: none, no chapter of the book builds or matches a `shuyi-cli` tool type that moved (searched `site/content/learn` and `site/snippets`).

Playdate: none, the Playdate exporter only gained `#[non_exhaustive]` on `Dirs`, `Step`, `Tools` and `audio::Job`: what it builds and how is unchanged.

Templates: none, `Template`, `Question`, `Answer` and `Applied` only gained `#[non_exhaustive]`: `template.ron`'s format and the composer are unchanged.

Skills: none, no schema, template, format or problem code changed, and no skill builds a moved type by literal (searched `skills/`).

Breaking: shuyi-cli: the tool types outside the contract are `#[non_exhaustive]`: `catalog::{Catalog, Choice, Concerns, ModuleCrate, SkillCopy}`, `export::{ExportCx, RunCx}`, `export::archive::Entry`, `export::disclosure::{BuildInputs, ExposedEntry, ExposedFile, ExposureReport, FileKind, Finding, FindingKind}`, `export::identity::Identity`, `export::live_link::{Node, Unwanted, Violation}`, `export::playdate::{Dirs, Step, Tools}`, `export::playdate::audio::Job`, `font_atlas::{Atlas, BitmapFont, WideFont}`, `frame_png::Options`, `game::Searched`, `lang_status::Options`, `mcp::{FramePngCell, StartOption}`, `mcp::host::{Reply, Request}`, `mcp::install::{Agent, Machine, Planned}`, `notices::{Build, EngineFile}`, `project::{CheckKeys, CheckText, Credited, FontAtlas, GameProgram, GlyphTile, GlyphTiles, TargetSetting, Web}`, `skills::{Against, Frontmatter, Pack}`, `template::{Answer, Applied, Question, Template}` and `web::Options`: a game builds them through their constructors or `default()` and assigns fields, and matches the enums with a `_` arm.

```migration
since: 0.1.0
what: A check-keys rule set is built from a clone or default(), then its fields assigned.
old: "CheckKeys { rust: .., ..keys.clone() }"
new: "let mut rules = keys.clone(); rules.rust = ..;"
before: |
  let rules = shuyi_cli::project::CheckKeys {
      rust: Vec::new(),
      ..keys.clone()
  };
after: |
  let mut rules = keys.clone();
  rules.rust = Vec::new();
find: ["project::CheckKeys {"]
```

```migration
since: 0.1.0
what: lang-status's options start from default(), then the part or the file is assigned.
old: lang_status::Options { only, file }
new: lang_status::Options::default(), then options.only and options.file
before: |
  let dialogue = report(&lang_status::Options {
      only: Some(Part::Dialogue),
      file: None,
  });
after: |
  let mut options = lang_status::Options::default();
  options.only = Some(Part::Dialogue);
  let dialogue = report(&options);
find: ["lang_status::Options {"]
```

```migration
since: 0.1.0
what: A wide font is built with WideFont::new(set, path).
old: WideFont { set, path }
new: WideFont::new(Option<String>, PathBuf)
before: |
  options.wides = vec![shuyi_cli::font_atlas::WideFont {
      set: Some(WIDE.0.to_owned()),
      path: root.join(WIDE.1),
  }];
after: |
  options.wides = vec![shuyi_cli::font_atlas::WideFont::new(
      Some(WIDE.0.to_owned()),
      root.join(WIDE.1),
  )];
find: ["font_atlas::WideFont {"]
```

```migration
since: 0.1.0
what: A bitmap font is built with BitmapFont::new(cell_w, cell_h), with no glyph yet.
old: BitmapFont { cell_w, cell_h, glyphs }
new: BitmapFont::new(u32, u32)
before: |
  let mut ink = BitmapFont {
      cell_w,
      cell_h,
      glyphs: BTreeMap::new(),
  };
after: |
  let mut ink = BitmapFont::new(cell_w, cell_h);
find: ["BitmapFont {"]
```

```migration
since: 0.1.0
what: A skill pack is built with Pack::new(skills); a Skill is still built by literal.
old: Pack { skills, not_skills }
new: Pack::new(Vec<Skill>)
before: |
  Pack {
      skills: vec![skill("shuyi-gates", &[("SKILL.md", "gates\n")])],
      not_skills: Vec::new(),
  }
after: |
  Pack::new(vec![skill("shuyi-gates", &[("SKILL.md", "gates\n")])])
find: ["not_skills: Vec::new()"]
```

```migration
since: 0.1.0
what: A match of a moved enum keeps a `_` arm, and a pattern of a moved struct ends in `..`; the game writes neither today.
old: "match copied { SkillCopy::Copied(_) => .., SkillCopy::AlreadyThere(_) => .., SkillCopy::NoSkills => .. }"
new: "match copied { SkillCopy::Copied(_) => .., SkillCopy::AlreadyThere(_) => .., SkillCopy::NoSkills => .., _ => .. }"
before: |
  let said = match copied {
      SkillCopy::Copied(_) | SkillCopy::AlreadyThere(_) => "kept",
      SkillCopy::NoSkills => "no skills",
  };
  let Node { depth, name, features } = node;
after: |
  let said = match copied {
      SkillCopy::Copied(_) | SkillCopy::AlreadyThere(_) => "kept",
      SkillCopy::NoSkills => "no skills",
      _ => "newer",
  };
  let Node { depth, name, features, .. } = node;
```

Coordinated: 3741 (told of the files this PR writes; no answer by the push, and its PR #841 touches none of them)

Follow-ups: none
