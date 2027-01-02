---
id: "3876"
title: "Every loader's error is ContentErrors, so `?` and `{e}` work on a failed load"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/assets/src/error.rs", "crates/assets/src/format.rs", "crates/ui/src/basic.rs", "docs/formats.md"]
---

# 3876 — Every loader's error is ContentErrors

## Context

From the audit of 2026-12-22.

`shuyi_assets::ContentErrors` is a list of problems with `Display` and
`Error` (`crates/assets/src/error.rs:128-141`). Nothing returns it: a search
finds the name in its own file, one re-export and `tools/exhaustive.ron`.
The loaders return `Result<_, Vec<ContentError>>`: `Format::decode`,
`Formats::load`, `BasicData::load`, `BasicGame::data`, `grid_map::parse` and
the `own` function each short-path game writes (`shuyi_ui`'s `Own<T>`).

A `Vec` has neither `Display` nor `Error`. So `game.data()?` in a function
that returns `Box<dyn Error>` doesn't compile, and neither does
`panic!("{e}")`. Each caller writes the same lines instead:

```rust
let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
lines.join("\n")
```

Opened on 2026-12-22, outside tests: `shuyi-app` (`facts.rs:61`,
`lib.rs:971`), `shuyi-platform` (`basic.rs:383`), `shuyi-cli`
(`basic.rs:115`), Hello, Grid (`lib.rs:160` and `:622`, `rules.rs:93`,
`tools.rs:412`, `playdate.rs:23`) and the grid template that every new grid
game starts from (`top_down_grid/tools.rs:206`). The auditor counted about
15 with those of `shuyi-cli`'s `import.rs`, `target.rs` and
`glyph_tiles.rs`, Trails and the book's steps 09 and 10.

The gain is modest, about 60 lines and a first `?` that compiles, and the
change is wide: the type stands 242 times in 105 `.rs` files, tests, book
steps and evals included. It is worth doing while a break costs only its
migration block: after 0.1.0 it breaks every game's `own` and every custom
format in a release of its own.

## Nick input

None.

## Scope

**In:**
- **The type.** `ContentErrors` keeps its list private and has `new()`,
  `push`, `into_vec`, `From<ContentError>`, `From<Vec<ContentError>>`,
  `FromIterator`, `Extend`, `IntoIterator` (owned and borrowed) and
  `Deref<Target = [ContentError]>`. It works in `no_std` with `alloc`, as
  today.
- **Its text** is one problem a line, each as `ContentError` prints it, with
  no count line and no indent. That is what every copy above prints, so no
  message or snapshot changes. `display_lists_all_errors` pins today's form,
  which nothing shows, and changes.
- **Who returns it:** every public function and trait method that returns
  `Result<_, Vec<ContentError>>` today, `Own<T>` and the files `shuyi new`
  writes among them (`crates/cli/src/template/stages.rs`).
- **The hand-written joins go**, in the crates, the examples, the templates,
  the book and the evals.
- An ADR that amends ADR-0007's sketch of `Format` and ADR-0042's generated
  `own`. `docs/formats.md`, the skills' examples and the compile-message
  fixtures (`crates/xtask/compile-messages/`) follow.
- `tools/exhaustive.ron`: the type moves to `private`, with why.
- `Breaking:` lines with their blocks. A game's `own` that ends in
  `Err(vec![…])` adds `.into()`, and `find` names that string.
- **From 2247 (done):** its `pub(crate)` `all_ok` (`error.rs`) returns
  `Result<T, Vec<ContentError>>`; this ticket changes it to return
  `ContentErrors`, and `near` and `Entries` stay.

- **A public ending for a game's loaders** (added 2026-12-31, from an audit of
  the game): `ContentErrors::or(self, value) -> Result<T, ContentErrors>`,
  `value` when the list is empty. It takes the place of the `pub(crate)`
  `all_ok`. The game writes `if errors.is_empty() { Ok(value) } else {
  Err(errors) }` 24 times in that exact form (its `main` at `d3f0d2e92`), and
  every short-path `own` ends so.
- **From 3891 (done):** the parts, the checks and the steps of
  `crates/assets/src/content_parts.rs` take and give `Vec<ContentError>`
  (`ContentParts::part`, `part_in_steps` and `check`, `PartStep::Done`,
  `LoadProblems::errors`, the two `From`s into the list). This ticket makes
  them `ContentErrors` with the rest.

**Out (do not do):**
- `GameTools::check`, which returns the list as its *answer*, and types that
  hold problems beside a value: they stay `Vec`.
- The word that marks a warning (3815 does it, in `ContentError`'s own
  `Display`, which this text goes through).
- The `String` errors of `BasicGame::ctx` and `GameTools` (4589 does it).

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150),
nearly all of it one-line edits.

**Split:** past 1,200 lines, land `ContentErrors` and the crates first, with
the examples and templates that must follow to compile, and split off the
removal of the joins in the evals and the book into a new ticket.

## Implementation steps

1. The type, its impls and its tests, with nothing using it.
2. Change `Format`, `TextFormat`, `Kinds` and `Formats`, and let the
   compiler lead through `shuyi-assets`, then `shuyi-ui`, `shuyi-platform`,
   `shuyi-app` and `shuyi-cli`. A body that collects into `errors:
   Vec<ContentError>` may keep its `Vec` and end in `Err(errors.into())`.
3. The examples, the templates, the outside module, the evals' references
   and the book's steps (`cargo xtask tutorial-steps`). Bless
   `plans.golden`.
4. The joins, then the guard.
5. The ADR, the docs, the skills, the `Breaking:` lines.

## Acceptance criteria

- [ ] A doc test loads through `Formats` with `?` in a function that returns
      `Result<_, Box<dyn core::error::Error>>`, and prints a failure with
      `{e}`.
- [ ] No message snapshot changes but `ContentErrors`' own test.
- [ ] **Guard:** a test reads the crates' sources, the examples and the
      templates, and fails on `Vec<ContentError>>` as a `Result`'s error and
      on the two-line join above.
- [ ] `cargo build -p shuyi-assets --no-default-features` still builds.
- [ ] A game made with each template passes its own gates (CI's
      `templates`).
- [ ] The `Breaking:` lines have their migration blocks, and the notes say
      what a search of the game found (`gh search code --repo
      ibasho-corp/visions-of-shuyi 'Vec<ContentError>'`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Display` on none, one and two problems, a warning among them; each
  conversion; `Extend` keeps the order.
- Doc test: the `?` above.
- The guard, with a planted line that fails it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
