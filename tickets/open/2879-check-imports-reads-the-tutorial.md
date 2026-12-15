---
id: "2879"
title: "check-imports reads the book's project, and its steps name the engine through the preludes"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2879 — check-imports reads the book's project, and its steps name the engine through the preludes

## Context

Found by 2877. ADR-0161 says a game names an engine item through a
prelude, or a deeper path `tools/imports.ron` allows with why, and
`cargo xtask check-imports` (`crates/xtask/src/imports.rs`) holds the
code a game learns from to it: its `ROOTS` are `templates`, `examples`,
`site/snippets` and `skills`, and since 2877 it also reads the code
spans and `rust` blocks of the book's pages and the skills.

The book's project is not read. Its ten steps are tracked under
`site/tutorial/` (`01-new` to `10-ship`, 138 `.rs` files; steps 02–10 are
made from `01-new` and a patch each, `site/tutorial-steps/patches/`,
ADR-0168, ticket 2858). Their code imports past the preludes: `rg -o
"shuyi(_[a-z]+)?::[a-z_]+(::[A-Za-z_]+)?" site/tutorial -g '*.rs'` counts
32 `shuyi::core`, 17 `shuyi::core::Pos`, 10 `shuyi::core::Made`, and
`shuyi_cli::contract::*`, `shuyi::platform::harness`, `shuyi::ui::grid`,
`shuyi::ui::screens`, `shuyi::ui::storage` and others. Each chapter
then tells the reader the line its step writes (`use shuyi::core::Pos;`
in `box-pusher/03-walk.md`), so 2877 allowed `shuyi::core` in
`box-pusher/03-walk.md`, `04-push.md` and `05-undo.md` (the entry in
`tools/imports.ron` whose why says the two move together, naming this
ticket).

## Nick input

None.

## Scope

**In:**
- **check-imports reads `site/tutorial`**: add it to `ROOTS` in
  `crates/xtask/src/imports.rs`, and say so in the module's docs and
  `tools/imports.ron`'s header.
- **The steps' code names the engine through the preludes**: each path
  it finds is fixed (`use shuyi::core::prelude::{Dir, Grid, Pos};`,
  `shuyi::prelude::grid::…`, `shuyi_cli::prelude::…`,
  `shuyi::prelude::test::…`) or allowed in `tools/imports.ron` with why,
  as the examples' are (a step's `in` is its folder, or
  `site/tutorial` for all ten). Step 1 is held as the others are: the
  entries scoped to the template's or the examples' files that step 1's
  files name too gain `site/tutorial` in their `in` (today
  `shuyi::platform::AppInfo`, whose `in` lists each `app_info.rs`
  `cargo shuyi app-info` writes, and `shuyi::app`, whose `in` names the
  template's `lib.rs`), or the code moves to a prelude's path. Fix
  `01-new` and its files first, then
  each patch with `cargo xtask tutorial-steps --write` and, where a patch
  stops applying, `--record` (the `run-gates` skill, *The tutorial's
  steps*).
- **The chapters say the lines their steps write**: the `use` lines the
  box-pusher chapters quote follow the code, and the `shuyi::core`
  entry 2877 added for `box-pusher/03-walk.md`, `04-push.md` and
  `05-undo.md` comes out (check-imports fails an entry nothing names).

**Out (do not do):**
- Step 1 matching what `shuyi new` makes today: 2850.
- Any change to what a step's game does.

**Either order with 2850:** if 2850 is done, step 1's files are copies
of the template's, whose deep imports are allowed only at the
template's paths: give those entries `site/tutorial` too, as the scope
says, with steps 02–10; if not, do the same for step 1's files as they
are, and 2850 then keeps them passing as it copies the template in
(its clause with this ticket says so).

## Implementation steps

1. Add `"site/tutorial"` to `ROOTS`, run `cargo xtask check-imports`,
   and list what it finds.
2. Fix `site/tutorial/01-new`'s paths; run `cargo xtask tutorial-steps
   --write`.
3. Fix each later step's paths in its folder, `--record` its patch, and
   regenerate the locks with `--locks` if they move.
4. Allow, with why, what a prelude can't hold; take the `shuyi::core`
   entry out; update the chapters' quoted `use` lines.
5. Run `cargo xtask check-imports`, `cargo xtask tutorial-steps --check`
   and the steps' tests.

## Acceptance criteria

- [ ] `cargo xtask check-imports` reads `site/tutorial` and passes.
- [ ] No `tools/imports.ron` entry allows `shuyi::core` for a page of
      the book's project.
- [ ] `cargo xtask tutorial-steps --check` passes: each step is its patch.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `the_repository_passes` (check-imports) covers the new root.
- Snapshot / integration: `cargo xtask tutorial-steps --check`, and the steps'
  own tests in CI's tutorial job.

## Completion notes
