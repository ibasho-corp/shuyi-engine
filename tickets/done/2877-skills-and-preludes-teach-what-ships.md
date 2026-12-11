---
id: "2877"
title: "The skill pack, the preludes, the module list, the MCP tools and the glossary teach what 1.0 ships, and a public API change asks for a `Skills:` line"
type: infra
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-05
---

# 2877 — The skill pack, the preludes, the module list, the MCP tools and the glossary teach what 1.0 ships

## Context

Found by the retro of PRs #720–#830 (2026-12-04). Several PRs added
public items that the first release (2005) ships. The book and the
contract followed them, but other homes in the docs map
(`docs/README.md`, *People making games*) were left behind, mostly by a
handoff to a ticket that comes after the release. Each claim was checked
on `main` at 0839c3e5:

- **The stage-field skill says fixed point isn't built.** #800 (2139)
  shipped `Fx`, `FxVec2`, `FxRect` and `Angle` in `shuyi-core`
  ([ADR-0191](../../docs/adr/0191-the-numeric-core-fixed-point-vectors-rects-and-angles.md)),
  in the core's prelude. `skills/shuyi-stage-field/SKILL.md:59-61`
  still lists "Fixed-point numbers for those steps' positions and
  speeds" under *What is coming*. Its step 3 (lines 79–80) tells a game
  to count "in parts of a pixel (256 to the pixel) in an `i32`". 2139
  left the skill to 1119 (tier 2, after the release), and its completion
  notes have no `Skills:` line. #823 (2170) then edited step 4 of the
  same file for `Arena` and left lines 59–61 as they were.
- **New items are taught by paths no prelude holds.** ADR-0161 says a
  game names an engine item through a prelude, or a deeper path
  `tools/imports.ron` allows with why; `cargo xtask check-imports`
  holds the code of the templates, examples, book snippets and skill
  examples to it. These items are in no prelude
  (`crates/core/src/lib.rs:143-158`, `crates/platform/src/lib.rs`'s
  `prelude`):
  - `Arena` and `Id` (#823);
  - `AnimationClip`, `frame_at` and `AnimationSet` (#830);
  - `SortKey` (#822);
  - `Json` and `Csv` (#733, #744).

  The book names `Arena<T>` as `shuyi_core::Arena`
  (`site/content/learn/book/rules-as-commands.md:283`), and so does
  `skills/shuyi-stage-field/SKILL.md:85`. That path fails
  check-imports in code. Nothing failed only because no snippet uses it:
  the check reads `.rs` files only (`crates/xtask/src/imports.rs:24`,
  `ROOTS`). #800 put `Fx` in the prelude precisely because check-imports
  refused the book's snippet (2139's completion notes). The book's and
  the skills' prose hold about 120 code spans of the form
  `shuyi…::…` today (`rg -o '`shuyi(_[a-z]+)?::[A-Za-z_:]+'
  site/content/learn/book skills -g '*.md'`).
- **`shuyi modules` says the clips are parked.** `docs/modules.ron:68`
  has one answer, `movers` ("movers and drawn clips", by `default`,
  `parked`, tickets 1122 and 2231). 2231 (#830) shipped the clips, in
  1.0 by Nick's decision of 2026-12-01 (`docs/decisions.md`, *what 1.0
  is for*). 1122's movers are tier 2. The answer bundles the two, so an
  agent asking `shuyi modules` at 1.0 is told clips are parked.
  `docs/modules.md:58` says the same.
- **The MCP `playtest` tool's description speaks of turn games only.**
  `crates/cli/src/mcp.rs:1181-1187` says "commands" and "turns". #759
  (2164) made `playtest` judge tick games with pilots, and
  `docs/contract.md:523` says so.
- **The glossary lacks three words the book now teaches**:
  - *story variable* (`games-and-screens.md:332-333`, #763);
  - *arena* (`rules-as-commands.md:280-290`, #823);
  - *fixed point* (`rules-as-commands.md:257-278`, with a `newcomer`
    box on the topic, #800).

  The terms check (`crates/xtask/src/book/terms.rs:5-9`) only reads
  bolded words, and none of the three is bold.
- **No gate asks for the skill pack when the public API changes.**
  `cargo xtask docs-rules` (`tools/docs-rules.ron`) asks for a skill
  only on a change to a schema, the template, a format or a problem
  code: paths. CI's `api` job already asks for the book on a listing
  change (`book_rule`, `crates/xtask/src/api.rs:1281`, ticket 2815),
  with a `Book:` line as the waiver. There is no `Skills:` twin, so
  2139 merged with neither a skill change nor a `Skills:` line.

## Nick input

None.

## Scope

**In:**
- **The stage-field skill** (`skills/shuyi-stage-field/SKILL.md`): *What
  exists* names `Fx`, `FxVec2`, `FxRect` and `Angle` (positions,
  speeds, areas and directions; `from_px`, `floor_px`), and *What is
  coming* drops fixed point. Step 3 counts in `Fx` and `FxVec2` in
  place of a hand-rolled `i32` at 256 to the pixel. Step 4 (the arena)
  names the path a game writes. **Either order with 1119:** if 1119 is
  done, it taught `Fx` and `Arena` there: check the text against this
  list and fix only what is left; if not, write it here, and 1119 then
  teaches only its example sim's inertia.
- **The preludes** (ADR-0161): each item above is in a prelude, or under
  an `allowed` entry of `tools/imports.ron` with why:
  - `Arena` and `Id` in `shuyi_core::prelude` (a rules crate names
    them);
  - `SortKey` beside `GlyphBuffer` in `shuyi::prelude`;
  - `AnimationClip`, `frame_at` and `AnimationSet` where a screen that
    draws a clip gets them (`shuyi::prelude`, or `shuyi::assets::anim`
    allowed as `shuyi::assets::ron` is);
  - `Json` and `Csv` allowed as `shuyi::assets::ron` is, behind their
    features.

  Adding a name to a prelude is additive, but a glob of two preludes
  that both export one name is ambiguous where it's used. `Id` is a
  common word, so check that no other prelude exports one, and say so
  in the PR.
- **Prose paths are held to the same rule**
  (`crates/xtask/src/imports.rs`): `cargo xtask check-imports` also
  reads the Markdown pages of `site/content/learn/book/` and `skills/`.
  Each inline code span or fenced `rust` block that names a path into an
  engine crate passes when:
  - the code check would pass it; or
  - it is a crate's root and one name (`shuyi_core::Arena`), and that
    name is one the same crate's prelude re-exports, read from the
    prelude's `pub use` lines with the lexer the check already uses.
    A deeper path (`shuyi_core::missing::Arena`) gets no such pass: the
    code check alone judges it.

  So `shuyi_core::Arena` passes once `Arena` is in the core's prelude.
  The failure names the page and line. The ~120 spans today are fixed,
  or allowed in `tools/imports.ron` with why.
- **The module list** (`docs/modules.ron`, `docs/modules.md`): the
  `movers` answer keeps its id (the wizard's and `new`'s default, which
  `crates/cli/src/contract/new/wizard/tests.rs` reads), is named
  "movers", and lists 1122 only. The shipped clips are no longer under a
  parked answer: 2231 joins `flat`'s tickets under *How is the world
  drawn?* (ready, the default engine). `docs/modules.md:58` says "The
  default engine's movers, or one of these". `cargo xtask check-modules`
  passes. **Either order with 1122:** if 1122 is done, `movers` is ready
  already: nothing to do but the name and `flat`'s tickets; if not,
  1122 sets `movers` ready when its kit lands, and its clause no longer
  speaks of the clips.
- **The MCP `playtest` description** (`crates/cli/src/mcp.rs`): a game
  that steps in time plays pilots, one a seat, its tries counted in
  steps. One sentence, kept under the tool list's size budget (3471's
  check). `docs/contract.md`'s *The MCP server* needs no change.
- **The glossary** (`site/content/learn/book/glossary.md`):
  - *Story variable*, under *Making games*, linking
    `games-and-screens.md`;
  - *Arena*, under *Shuyi*, linking `rules-as-commands.md`'s *Many
    things at once*;
  - *Fixed point*, under *Programming*, linking `rules-as-commands.md`'s
    *Positions and angles*.

  Each word is bolded where the page defines it, so the terms check
  holds it from now on.
- **A `Skills:` line for an API change**: `skills_rule` in
  `crates/xtask/src/api.rs`, beside `book_rule`, with the same shape. A
  PR whose public API changed (`verdict` is not `Label::None`) changes a
  file under `skills/`, or names no ticket's work, or its done ticket's
  `## Completion notes` hold a `Skills:` line (the `waived` helper
  `book_rule` uses). `run` calls it where it calls `book_rule`. The docs
  map's skill-pack row (`docs/README.md`) adds "a public item a game
  names" to its *update it on a change that …* and names the job's rule,
  as the book's row does.

**Out (do not do):**
- The book's project matching `shuyi new` (step 1's `stages::first`, no
  `created_with`): 2850, After MVP. Whether the first release waits for
  it is Nick's question, not this ticket's.
- The stage-field skill's worked example and leaving its `waits_for`:
  1119, 1120 and 1122 (1122's **From 1134** clause).
- The `shuyi-net` skill and online play's docs: 2854 and 2855.
- The shuyi-animate skill's worked example: 3759.
- One rect type and one clock for clips (2173, done): this ticket names
  `AnimationClip`, `frame_at`, `ImageRect`, `Rect::from` and
  `Ctx::clock_ms` as ADR-0198 left them.

**Estimated size:** about 1,400 lines (code 450, tests 350, docs and
prose fixes 600).

**Split:** past 900 lines, split off the prose path check (the fourth
**In** item and its fixes of the ~120 spans) into a new ticket of this
milestone and tier, added to 2005's `blocked_by`.

## Implementation steps

1. Read `docs/README.md` (*People making games*), ADR-0161,
   `crates/xtask/src/imports.rs`, `tools/imports.ron`,
   `crates/xtask/src/api.rs` (`book_rule`, `ways`, `waived`, and its
   call in `run`) and `crates/xtask/src/book/terms.rs`.
2. Add the preludes' names, or `allowed` entries, and run
   `cargo xtask check-imports`.
3. Fix the stage-field skill and run `shuyi check-skills`.
4. Write the prose half of check-imports with its tests, then fix or
   allow what it finds in the book and the skills (the **Split** line
   says where to stop).
5. Edit `docs/modules.ron` and `docs/modules.md`; run
   `cargo xtask check-modules` and `shuyi modules`.
6. Edit the `playtest` description; run the MCP tests
   (`crates/cli/src/mcp/tests.rs`) and the tool list's size check.
7. Add the glossary rows and the bold words; run the terms check and
   `cargo xtask check-links`.
8. Write `skills_rule` and its tests, call it, and update the docs map's
   row.

## Acceptance criteria

- [x] `rg -n 'What is coming' -A4 skills/shuyi-stage-field/SKILL.md`
      no longer names fixed point, and steps 3 and 4 name `Fx`,
      `FxVec2` and `Arena` by a path check-imports passes.
- [x] A Rust file under `skills/` naming `Arena`, `Id`, `SortKey`,
      `AnimationClip`, `frame_at`, `AnimationSet`, `Json` or `Csv` by a
      prelude's path, or an allowed one, passes `cargo xtask
      check-imports` (a unit test per item, or one table test).
- [x] check-imports fails a book page whose prose names
      `shuyi_ui::frame::glyph_buffer::SortKey` (deep, not allowed),
      naming its page and line, passes `shuyi_core::Arena` once
      `Arena` is in the core's prelude, and fails
      `shuyi_core::missing::Arena` (unit tests on Markdown text).
- [x] `cargo xtask check-imports` passes on the book and the skills.
- [x] `shuyi modules` lists no ticket of a done clip under a parked
      answer, and `movers` lists 1122 only.
- [x] The `playtest` tool's description names pilots and steps.
- [x] The glossary has *Story variable*, *Arena* and *Fixed point*,
      each word bold where its page defines it, and the terms check
      passes.
- [x] `skills_rule` fails a ticket PR whose listing changed, with no
      file under `skills/` and no `Skills:` line. It passes one with
      either, and a PR whose API didn't change (unit tests, as
      `book_rule`'s).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: check-imports on Markdown (a span, a fenced block, a path in a
  prelude, a deep path, a root path of an item the prelude re-exports);
  the new preludes' names; `skills_rule`'s four cases.
- Property: none.
- Snapshot / integration: the MCP tool list's snapshot or size test, if
  the description is in one; `shuyi check-skills`;
  `cargo xtask check-modules`.

## Completion notes

What was done:

- **The preludes.** `Arena` and `Id` are in `shuyi_core::prelude`;
  `SortKey` (beside `GlyphBuffer`) and the clips' `AnimationClip`,
  `AnimationSet` and `frame_at` are in `shuyi::prelude` (`shuyi-platform`'s);
  `shuyi::assets::json` and `shuyi::assets::csv` are allowed in
  `tools/imports.ron`, in every file, with why. No other prelude exports
  an `Id` (`shuyi::prelude` with its `grid`, `text`, `audio` and `test`,
  and `shuyi_cli::prelude` were read), so a glob of two preludes stays
  unambiguous. Tests: `the_prelude_names_the_arena_and_its_ids` (core),
  `the_prelude_names_a_clip_its_frame_and_a_sort_key` (facade), and
  check-imports' `the_items_taught_since_the_preludes_pass_by_their_paths`
  (one table test of the ten paths, against the real `tools/imports.ron`).
- **Prose paths.** `cargo xtask check-imports` reads every `.md` page under
  `site/content/learn/book/` and `skills/` (`PAGES`): each inline code
  span and each fenced `rust` block (pulldown-cmark, with the lexer the
  code check uses), each path on its page's line. A path passes as in
  code, or as a crate's root and one name its prelude re-exports, read
  from the prelude's own `pub use` lines (`prelude_names`: a `pub mod
  prelude` at the crate's root only, so `shuyi-assets`' private stand-in
  for `std`'s adds nothing; an alias as exported; no glob's names, no
  domain module's). An `allowed` entry's `in` names a page as
  it names a file, and a page that names an entry counts as its use. It
  found 99 spans: about 30 rewritten to the path a game writes (a
  prelude's, `shuyi_core::<name>`, or the facade's `shuyi::…` for a
  crate path), the rest allowed where their pages name them (the
  existing entries' `in` grew; 16 new entries, each with why).
- **The stage-field skill** names `Fx`, `FxVec2`, `FxRect` and `Angle` (and
  `Arena`, `Id`) under *What exists today*; *What is coming* no longer
  names fixed point; step 3 counts in `FxVec2` and step 4 names the arena
  through `shuyi_core::prelude`. 1119 wasn't done, so this ticket wrote it
  (1119's clause now says so).
- **The module list.** `movers` is named "movers" and lists 1122; 2231 is
  under `flat` (ready); `docs/modules.md` says "The default engine's
  movers, or one of these". `docs/guides/README.md`'s question and
  parked 2105's clause follow the name.
- **The MCP `playtest` description** adds one sentence: a game that steps
  in time plays pilots, one a seat, each try's turns and commands its
  steps. The tool list stays under its budget.
- **The glossary** has *Story variable* (Making games), *Arena* (Shuyi)
  and *Fixed point, fixed-point* (New to: Programming, in the *Making
  games* table, as *Hash* is: the glossary has no *Programming* table),
  each bold where its page defines it.
- **`skills_rule`** in `crates/xtask/src/api.rs`: `book_rule`'s twin, both
  now one `home_rule` over a `Home` (folders, name, part, mark). `run`
  calls it beside `book_rule` from the same `git diff`; a diff git
  couldn't give fails the book's rule only, said once. Its verdict is
  the summary's `**Skills:**` line. The docs map's skill-pack row names
  "a public item a game names" and the rule, and
  `the_skills_rules_name_the_folder_of_the_apis_skills_rule` holds
  `tools/docs-rules.ron`'s `Skills:` rules and `SKILLS_DIRS` together.

Deviations:

- The **Split** line said to split off the prose path check past 900
  lines: `pr-size` measures about 1,010 (it would split cleanly at the
  prose check, `imports.rs` and its spans' fixes). It wasn't split: the check and its
  fixes were finished and tested before the count passed the line
  (`work-ticket` §3, *A split keeps finished work*), and the split's other
  half would have been the same files.
- The book's project (`site/tutorial/`, the box-pusher's steps) imports
  `Pos`, `TurnRules` and `History` from `shuyi::core`'s root, and its
  chapters quote those lines, which the code check never read: the
  chapters' three spans are allowed (`shuyi::core`, in `03-walk.md`,
  `04-push.md` and `05-undo.md`), and 2879 makes check-imports read the
  steps' code and moves both to the preludes.

No ADR: the check extends ADR-0161's to the pages under the same rule,
and `tools/imports.ron`'s header and `imports.rs`' docs say how.

Follow-ups: 2879
Book: changed (the glossary, *Positions and angles*, *Many things at once*, the story variable's paragraph, and the spans check-imports found).
Skills: changed (the stage-field skill, and the spans check-imports found in nine skills).
Behaviour: shuyi, shuyi-platform: `shuyi::prelude` exports `SortKey`, `AnimationClip`, `AnimationSet` and `frame_at`; a game file that globs it and names one of these from another glob gets an ambiguity error (a local item of the name shadows it: the game's own `frame_at` functions and methods, in `flipbook.rs`, `guides/picture.rs`, `tileset/frames.rs`, `tileset/trees.rs` and `stage/bursts.rs` at its pin 0839c3e5, found by `gh search code --repo ibasho-corp/visions-of-shuyi frame_at`, are a local `fn` or methods).
Behaviour: shuyi-core: `shuyi_core::prelude` exports `Arena` and `Id` (no game file names them: `gh search code --repo ibasho-corp/visions-of-shuyi Arena` finds its skill copy and `pins.md` only).
Behaviour: shuyi-cli: `shuyi modules` names the bodies answer `movers` (was "movers and drawn clips"), its tickets 1122 alone, and lists 2231 under `flat`; the MCP `playtest` tool's description gains a sentence on pilots.
Game: nothing to adopt, additions only (no game file names a new prelude name through a second glob, as the `Behaviour:` lines' searches say).
Coordinated: no peers (`cargo xtask tickets peers` told none of the ten live sessions: none named a ticket yet)
