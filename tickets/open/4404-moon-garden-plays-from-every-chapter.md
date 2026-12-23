---
id: "4404"
title: "Moon Garden plays from every chapter of the book, beside its data files, as a step's game does"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4403"]
nick_input: none
completed:
---

# 4404 — Moon Garden plays from every chapter

## Context

From the audit of 2026-12-22. All ten chapters of the book teach on Moon
Garden. Its code is the crate `book-snippets` (`site/snippets/`). A step of
the book's project has three things on its page that a chapter has not
(`site/templates/chapter.html:39-73`, only for a page with `extra.step`):
*Play this step*, *Its whole project*, and a folded playground where a
reader changes the step's data files and runs the game again.

2828 (done) left Moon Garden out in one line, "Moon Garden has no
playground", and no open ticket covers it. So a reader of a chapter sees
the garden in still pictures only. Of the chapters' eight edits, five are
of data files (`en.ron`, `keymap.ron`, `palette.ron`, `garden.ron` twice)
and could be tried in the page.

What is in the way, read from the code:

- `book-snippets` depends on `shuyi-cli` always (`site/snippets/Cargo.toml`).
  Outside tests only `quick_start::tool_program` uses it. A web build must
  not carry the tools.
- Its project file is `project/shuyi.ron`, written for a game in a folder
  of its own (`package: "moon-garden"`), which chapter 9 shows by anchor.
  `cargo shuyi web` in `site/snippets/` finds none.
- `copy-playground.sh` copies files for Hello, Grid and for the steps of a
  page with `project = true`, and `pages.yml` builds the web games of
  `examples/*/` and of the ten steps.

4403 gives the crate its binary, `moon-garden`.

## Nick input

None.

## Scope

**In:**
- **The crate builds for the web.** `shuyi-cli` becomes optional, behind a
  feature `tools` that the tool program and the tests turn on, as
  `examples/hello-grid/Cargo.toml` does. A `shuyi.ron` in `site/snippets/`
  names the real package and binary, with `web` and `notices` parts.
  `project/shuyi.ron` stays as the page's text.
- **Every chapter page** (`extra.chapter`) gets a short row: *Play Moon
  Garden*, and *Its whole project*, a link to `site/snippets` in the
  repository. No Codespace button: the book's Codespace builds steps.
- **One folded playground** on the chapters that ask for a data edit, over
  `en.ron`, `keymap.ron`, `palette.ron` and `garden.ron`, with
  `playground-macros.html`'s macro as it is. A `try_it` of `step = "book"`
  whose edits are all of those files gets its *Try this here* button.
- **One game, one address:** `/learn/book/moon-garden/play/`, its files
  beside it. No copy a chapter.
- `pages.yml` builds it with the examples' loop's checks (`NOTICES.txt`).
  CI's `web-render` boots it once, as it boots each example.
- `site/README.md` and the `run-gates` skill's pages that list what is
  built for the web.

**Out (do not do):**
- Editing Moon Garden's Rust in the page or in a Codespace: 2838 is about
  exercises that edit Rust.
- A playground on a chapter that asks for no data edit.
- Changing the snippets' text or anchors.
- How the ten steps are built for the web: 4295 changes that loop. Moon
  Garden is a member of the workspace, so it builds in the workspace's
  target folder, as the examples do.

## Implementation steps

1. The feature: `shuyi-cli` optional, `#[cfg(feature = "tools")]` on
   `tool_program` and its `use`, `required-features` on the example
   `snippet-tools`, and the feature in `cargo xtask tutorial-tries`' build
   of the book's game (`crates/xtask/src/tries.rs`). Check that the README's
   snippet (`ANCHOR: readme`) is unchanged.
2. `site/snippets/shuyi.ron`, then `cargo shuyi web --release` there. If the
   build fails or needs more than step 1, write what stopped it in the notes
   first: the size of this ticket rests on it.
3. `chapter.html`, `try_it.md` and `copy-playground.sh`. `check-build.sh`
   checks a page with a playground already: extend it to these.
4. `pages.yml` and CI's `web-render`. Note the seconds each adds.
5. The twins (`crates/xtask/src/llms.rs`): a chapter's twin links the game
   and its folder, as a step's does.

## Acceptance criteria

- [ ] On a built site, each of the ten chapters links a page where Moon
      Garden plays, and the folder of its code.
- [ ] In a browser, the `garden.ron` edit of chapter 3's or 5's try changes
      the number of plots after **Run**, and a broken file shows its
      problem (tried by hand, in the notes).
- [ ] `check-build.sh` fails a chapter whose playground names a file that
      `copy-playground.sh` didn't copy.
- [ ] `cargo tree -p book-snippets --no-default-features --target
      wasm32-unknown-unknown` lists no `shuyi-cli`.
- [ ] `cargo xtask tutorial-tries --check` passes with every picture
      unchanged.
- [ ] The notes give the build's size and the seconds added to Pages and to
      `web-render`.
- [ ] The book's chapter is updated (2802): this ticket is that change.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the chapter's twin holds the two links; `tries.rs` builds the book's
  game with its tools.
- CI: `web-render` boots Moon Garden; the `site` job's `check-build.sh`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
