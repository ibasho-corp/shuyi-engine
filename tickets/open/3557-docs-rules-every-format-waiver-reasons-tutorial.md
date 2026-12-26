---
id: "3557"
title: "The docs rules fire on every format's source, a waiver names its rule and its reason, and a change to the template's base reaches the book's project"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3557 — The docs rules fire on every format's source, a waiver names its rule and its reason, and a change to the template's base reaches the book's project

## Context

Found by the retro of PRs #489–#680 (2026-11-28). The docs gate
(`cargo xtask docs-rules`, ticket 3534, ADR-0149) reads
`tools/docs-rules.ron`: a change to a rule's `triggers` changes one of
its `homes`, or the done ticket's notes have a line starting with the
rule's `mark` saying why not. Three holes let drift through in the
window:

1. **The format rules see three files.** `format-skills`,
   `format-book` and `format-doc` (`tools/docs-rules.ron`, about lines
   85, 94 and 103) trigger on `docs/formats.md`,
   `crates/assets/src/format.rs` and `crates/assets/src/**/formats.rs`
   only. About 25 files of `crates/assets/src` hold an `impl Format for`
   or an `impl AssetKind for` (`grep -rlE "impl(<[^>]*>)? (Format|AssetKind) for" crates/assets/src`),
   among them `atlas.rs`, `sfx.rs`, `parts.rs`, `palette.rs`,
   `font.rs`, `credits.rs`, `lighting.rs`, `names.rs`, `onebit.rs`,
   `picture_set.rs` and `tileset/def.rs`. And a kind's fields can live
   outside its format's file: `AudioManifest` is declared in
   `crates/assets/src/audio.rs` (about line 97), its kind and format in
   `audio/formats.rs`. So 3248 (#617) added the manifest's
   `volume_curve` (`audio.rs`, about line 134; ADR-0158) and no rule
   fired: `docs/formats.md` doesn't name it (0 hits), though the book
   does (`site/content/learn/book/saves-and-settings.md`, about line 98).
2. **A bare waiver passes, and one serves four rules.** `waived()`
   (`crates/xtask/src/docs_rules.rs`, about lines 197–209) takes the first
   notes line that starts with the mark, so `Skills: none` with no
   reason passes. Four rules share `Skills:` (`contract-skills`,
   `template-skills`, `format-skills`, `problem-code-skills`), three
   share `Book:` (`contract-book`, `template-book`, `format-book`), and
   the `api` job's book rule uses `Book:` too (`crates/xtask/src/api.rs`,
   about lines 1276–1277). One line written for one rule waives the
   others. 17 done tickets carry the same boilerplate ("no schema,
   template, format or problem code changes"), and 2378 (#627) waived
   the skill pack because it "names no cue rule": the drift itself as
   the reason.
3. **Any one home satisfies `template-book`.** Its homes are
   `site/content/learn/**`, `site/snippets/**` and `site/tutorial/**`
   (`tools/docs-rules.ron`, about line 68), so a template change that
   touches a chapter leaves the book's project behind. Step 1 still
   imports `use shuyi::core::Made;`
   (`site/tutorial/01-new/crates/game/src/lib.rs`, line 18; the
   template's is `use shuyi::core::prelude::Made;`,
   `templates/shuyi-default/base/crates/game/src/lib.rs`, line 20), and
   has no `files/audio.ron` or `files/sfx/` (the template's base has
   both under `crates/game/files/`). 2850 plans a check that keeps step 1
   equal to a new game.

## Nick input

None.

## Scope

**In:**

- **Every format's source is a trigger.** The three format rules'
  `triggers` list each file that declares a built-in format, its kind,
  or a type its file is read into (a glob per file or folder, kept
  short where a folder is all formats). A test fails when one is
  missing:
  - **the registry's built-in kinds:** for every kind and format of the
    registry that holds every standard format (`Formats::full()` if it
    exists, else `Formats::standard()`), with every feature of
    `shuyi-assets` on, the file of the format's type and the file of its
    kind's type (`std::any::type_name`, its module path read as a file
    under `crates/assets/src`, `x.rs` or `x/mod.rs`) is matched by each
    of the three rules' triggers, `format-doc`, `format-skills` and
    `format-book`, and the test names the rule a file is missing from. The type names come from the registry
    (a list kept beside each `KindList` when a format is registered);
    prefer a way that adds no public item, and if it needs one, make it
    `#[doc(hidden)]` and say in the notes how CI's `api` job saw it;
  - **the formats a game registers:** every file under
    `crates/assets/src` (outside `tests`) with an `impl … Format for` or
    an `impl AssetKind for` is matched too (a scan of the files, for the
    formats `standard()` leaves to the game: dialogue, grid maps,
    keymaps, …), by each of the three rules.
    **Either order with 3832:** if 3832 is done, formats are also
    written through `binary_format!`, `text_format!`, `phantom_format!`
    and `codec_formats!`: the scan matches those invocations as it
    matches an `impl … Format for`; if not, nothing to do here (3832
    teaches the scan the macro names).
- `docs/formats.md`'s audio manifest section names `volume_curve`
  (`Decibels`, the default, or `Linear`; one curve for every group;
  ADR-0158), with the manifest's other top-level fields.
- **A waiver names its rule and gives a reason.**
  - Every rule of `docs-rules.ron` has a mark no other rule has, and a
    check (in the file's loader) fails a shared one. The shared marks
    take their rule's subject: `Skills (contract):`, `Skills
    (template):`, `Skills (format):`, `Skills (problem code):`, `Book
    (contract):`, `Book (template):`, `Book (format):`; the `api` job's
    book rule `Book (API):`. The loader's "a word and a colon" check
    reads such a mark.
  - `waived()` takes only `<mark> none, <why>` where `<why>` has at least
    three words, and its error says so and quotes the line it refused.
    `ways()` prints the rule's mark.
  - The `work-ticket` and `run-gates` skills, `tickets/TEMPLATE.md`'s two
    criteria, `tickets/README.md`, `docs/README.md` (rows of the skill
    pack, the map's rules and the book) and `site/README.md`'s row say
    the new marks. An amendment to ADR-0149 (the `write-adr` skill) says
    why one mark per rule and a reason.
- **A change to the template's base reaches the project.**
  `site/tutorial/**` leaves `template-book`'s homes.
  **Either order with 2850:** if 2850 is done, step 1 is made from the
  template and `cargo xtask tutorial-steps --check` is the rule for the
  project: add no rule, and name that check in the docs map's row; if
  not, add a rule `template-tutorial`
  (triggers `templates/shuyi-default/base/**`, home
  `site/tutorial/01-new/**`, mark `Book (tutorial):`), and change step
  1's import to `use shuyi::core::prelude::Made;`, carried to steps
  02–10 with `cargo xtask tutorial-steps --write` (ADR-0168); 2850 then
  replaces that rule with its check.
- **Either order with 3427:** if 3427 is done, its `contract-mcp` rule
  keeps its own mark and passes the unique-mark check (rename it only if
  it doesn't); if not, nothing to do (3427 adds the rule with a mark no
  other rule has, as this ticket's check asks).
- Shared skills change (`work-ticket`, `run-gates`): run `pwsh -File
  scripts/sync-agent-skills.ps1`, then `-Check` (`AGENTS.md`).

**Out (do not do):**

- Step 1's `files/audio.ron`, `files/sfx/` and every other file a new
  game has that step 1 lacks: 2850's.
- Teaching `volume_curve` and the cue rules in the skill pack: 3428's.
  **Either order with 3428:** if 3428 is done, its skill teaches
  `volume_curve` already: link that section to the new
  `docs/formats.md` text if it names none; if not, nothing to do (3428
  links to it when it lands).
- Formats outside `shuyi-assets` (saves in `shuyi-core`, bundles in
  `shuyi-ui`): their docs aren't `docs/formats.md`; a ticket if the
  session finds one drifted.
- Rewriting waiver lines in tickets already done: the gate reads the
  ticket of the PR only.

**Estimated size:** about 850 lines (code 200, tests 350, docs 300),
doubled from the steps.

## Implementation steps

1. Read `crates/xtask/src/docs_rules.rs` and its tests, `api.rs`'s book
   rule (about lines 1235–1290), `tools/docs-rules.ron`, ADR-0149, and
   `crates/assets/src/format.rs`'s `Formats`, `KindList` and
   `register_standard`.
2. Write the two format tests and see them fail on today's triggers;
   then list the files in the three rules until they pass.
3. `docs/formats.md`: `volume_curve`.
4. The marks: `docs-rules.ron`, the loader's unique-mark check, `waived`,
   `ways`, `api.rs`; their tests (a bare `Skills (format): none` fails;
   `Skills: none, …` no longer waives `format-skills`; a line with a
   reason passes; two rules with one mark fail the loader).
5. `template-book`'s homes, and the 2850 clause's branch.
6. The skills, the template, the READMEs, the ADR amendment; `pwsh -File
   scripts/sync-agent-skills.ps1` and `-Check`.
7. Run the gates.

## Acceptance criteria

- [ ] The registry test fails when a format's file or its kind's file
      is taken out of any one of the three rules' triggers, and passes on the new list (shown in
      the completion notes).
- [ ] The source scan fails on a file with an `impl Format for` that no
      trigger matches.
- [ ] `docs/formats.md` names `volume_curve`.
- [ ] No two rules (the `api` job's book rule among them) share a mark,
      and the loader fails two that do.
- [ ] A waiver without a reason of three words or more fails, and its
      message quotes the line.
- [ ] A change to `templates/shuyi-default/base/` that changes no file
      of the project fails, by `template-tutorial` or by 2850's check,
      whichever the clause chose; step 1's import is the template's.
- [ ] ADR-0149 is amended, and the skills, the template and the READMEs
      name the new marks; `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes
      waive each book rule the diff triggers with its new mark and a
      reason (`Book (format): none, <why>`, and likewise `Book
      (contract):`, `Book (template):`, `Book (API):` or `Book
      (tutorial):`), since this PR's gate reads the new marks.
- [ ] The skill pack (`skills/`) is updated for a changed schema,
      template, format or problem code, or the completion notes waive
      each skills rule the diff triggers with its new mark and a reason
      (`Skills (format): none, <why>`, and likewise `Skills
      (contract):`, `Skills (template):` or `Skills (problem code):`)
      (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the registry walk and the source scan; the unique-mark check;
  `waived` with and without a reason, and a line of another rule's mark.
- The tutorial's own checks (`cargo xtask tutorial-steps`) if step 1
  changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
