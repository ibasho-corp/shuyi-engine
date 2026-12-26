---
id: "2842"
title: Every entry-point type has a tested example
type: infra
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 2842 — Every entry-point type has a tested example

## Context

A Rust developer learns a crate from its crate root and its main types
on docs.rs. Bevy, macroquad, tokio and std put a runnable example on
each of them. Ours have exact prose and no usage. A blind-spot audit of
the engine (2026-11-23) found this, and this ticket checked it again:

- **No example on the types a game starts from.** `TurnRules`
  (`crates/core/src/turn.rs:27`), `BasicGame`
  (`crates/platform/src/basic.rs:46`) and the `shuyi` crate root
  (`crates/shuyi/src/lib.rs`, a bullet list) have no code fence at all.
  `TickSim` (`crates/core/src/tick.rs:187`) and `Harness`
  (`crates/platform/src/harness.rs:105`) have one in their module's `//!`
  doc, none on the item. `Screen` (`crates/ui/src/screen.rs:46`) has one
  on a method (line 125), none on the trait. `Ctx`
  (`crates/ui/src/ctx.rs:267`), the platform's `Frame`
  (`crates/platform/src/platform.rs:192`), `ActionSet`
  (`crates/assets/src/keymap/action_set.rs:41`), `run_game`
  (`crates/app/src/lib.rs:792`) and `Bundle`
  (`crates/assets/src/bundle.rs:527`) have none on the item either.
- **docs.rs would hide most of the agent-facing API.** docs.rs builds
  default features on `x86_64-unknown-linux-gnu`, offline. No crate has
  a `[package.metadata.docs.rs]` (`grep -rn "docs.rs\|docsrs" crates
  --include=Cargo.toml` finds nothing). So these would be missing:
  shuyi-platform's `harness`, `link`, `heap`, `capture` and `schema`;
  shuyi-ui's `raster`, `schema` and `toy`; shuyi-assets' `png`, `golden`
  and the format features (`jpeg` to `mp3`); shuyi-alloc-count's `global`; and the
  `shuyi` front door's `script` and `schema`. Nothing labels an item with
  the feature it needs.
- **`all-features = true` would fail.** shuyi-app's `in-house-sound`
  brings CPAL's `links = "alsa"` beside quad-snd's. That builds only
  through the root `Cargo.toml`'s `[patch.crates-io] alsa-sys`
  (ADR-0075), and a published crate carries no patch. 3079 (parked)
  removes quad-snd and with it the patch; until then the feature stays
  out of any docs.rs list.
- **The feature lists already exist.** `API_CRATES` in
  `crates/xtask/src/api.rs:110` holds, for each engine crate, the
  features the API gate checks (tickets 2040, 2041), with
  `in-house-sound` left out for this very reason. docs.rs should show
  what the API gate judges, so this ticket reads that one list.
- **Nothing imitates docs.rs.** The `docs` gate
  (`crates/xtask/src/gates.rs:350`) and CI's `docs` job run `cargo doc
  --workspace --no-deps` with default features on the pinned stable.
  `pages.yml:92` builds `/api/` the same way. So a broken intra-doc link
  in a feature-gated item is never seen.
- **The release leaves it out.** 2005's Out says "`docs.rs` beyond what
  `cargo publish` gives", and its book step adds each crate's docs.rs
  link beside its `/api/` link (2802, done). The links would point at
  pages missing half the API.

The milestone is MVP: Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`, 2026-11-28, *the first release's guards*), and 2005 waits for it.

## Nick input

None.

## Scope

**In:**
- A tested example on each item of a list of entry points, kept as data
  in `tools/doc-entry-points.ron`: `shuyi` (the crate root),
  `shuyi::prelude`, `run_game`, `BasicGame`, `Screen`, `Ctx`,
  `TurnRules`, `TickSim`, `Harness`, the platform's `Frame`, `ActionSet`
  and `Bundle`.
- A short whole game at the `shuyi` crate root (about 20 lines), adapted
  from `site/snippets/src/quick_start.rs`, with its files in a
  `Layer::table` so it needs no folder.
- `cargo xtask check-doc-examples`: it fails when an item of the list has
  no Rust code fence in its own doc comment.
- What docs.rs shows (the metadata, the labels, the `docs-rs` command
  and job, `/api/`) went to 2872 at this ticket's **Split** point.
- No public type is added. Only doc comments and manifests change in the
  engine crates.

**Out (do not do):**
- The README's code sample: 2843 makes the README a front door. It may
  reuse the crate root's game.
- Small standalone task programs (`examples/cookbook/`): 2786 writes
  them. This ticket writes rustdoc examples on the entry-point types.
- `#[doc(alias)]` and a plain-text API per crate: 3413 (done); domain
  preludes: 3438.
- Examples on items outside the list. The list grows in the ticket that
  adds a new entry point.
- Removing ticket numbers, game tickets and other repository process
  from rustdoc. 2034 removed the dead `docs/design` citations and the process
  outside `shuyi-ui`, and 3538 did `shuyi-ui` and the check; the wider
  cleanup is not this ticket's.
- Publishing. 2005 publishes; docs.rs builds on publish.
- Any change to the stable docs gate's own command, beyond adding the
  check to its steps.

**Estimated size:** about 1,400 lines (code 450, tests 400, docs 550).
The docs are the examples themselves, about 25 lines each.

**Split:** past 900 lines, split off steps 6–9 (the docs.rs metadata,
the `docs-rs` command and job, and `/api/`) into a new ticket, and keep
the examples and their check here.

## Implementation steps

1. **The list.** Write `tools/doc-entry-points.ron`: for each entry, the
   crate, the item's path and the source file it is declared in. Start
   with the twelve in the Scope. A comment at its head says a new entry
   point joins the list in its own ticket.
2. **The check.** Add `crates/xtask/src/doc_examples.rs` and the command
   `cargo xtask check-doc-examples`. For each entry it finds the item's
   declaration in its file (`pub trait Name`, `pub struct Name`, `pub fn
   name`, `pub mod name`; the crate root's `//!` block for a crate). It
   reads the doc comment just above (`///` lines, or `#[doc = …]`). It
   passes a fence that is Rust: ```` ``` ````, ```` ```rust ````,
   ```` ```no_run ```` or ```` ```should_panic ````. It fails
   ```` ```ignore ````, ```` ```text ```` and no fence, each with the
   file and line. It also fails an entry whose declaration it can't
   find, so a rename can't drop an item silently. Add it to the `docs`
   gate's steps in `crates/xtask/src/gates.rs`.
3. **The crate root.** In `crates/shuyi/src/lib.rs`, add a `no_run`
   example: a `BasicGame` of one screen that draws a line of text and
   leaves on `UiAction::Cancel`, run by `run_game` from `main`. Its files
   are a `Layer::table` of the few files it needs. Under it, a second,
   tested example drives the same game one frame through `Harness`
   (shuyi's dev-dependency turns on `shuyi-platform/harness`). Keep both
   short; the rest of the crate doc stays as it is.
4. **The other examples.** One on each remaining entry, tested (not
   `no_run`) where it can run headless:
   - `TurnRules`: a counter game whose command adds one, applied and
     replayed, its state hash compared.
   - `TickSim`: the same counter, stepped with inputs.
   - `Screen` and `Ctx`: a screen that reads an action from `Ctx` and
     returns a `ScreenResult`.
   - `Harness`: start a game, press an action, read the scene.
   - `BasicGame`, `run_game`, `prelude`: the crate root's game in the
     shape each item shows (the builder calls; `main`; the one `use`).
   - The platform's `Frame`, `ActionSet` and `Bundle`: making one and
     the call a game makes on it (`Bundle::new` over a `Layer::table`
     and `Bundle::file`).
   An example on an item behind a feature compiles only with it: write
   it so it builds in `cargo test --workspace`, whose feature
   unification turns those features on today (check that it does; if a
   crate's doctests miss a feature, turn it on in that crate's
   dev-dependencies).
5. **The tests of the check.** In `doc_examples.rs`: an item with a Rust
   fence passes; `ignore`, `text` and no fence fail with the line; an
   entry whose item is gone fails; and the real list passes on the
   repository.
6–9. Split off to 2872 (the docs.rs metadata, the labels, the
   `docs-rs` command and job, and `/api/`), as **Split** says.
10. **Docs.** The run-gates skill names the new check. The contributor
    docs (as the docs map, `docs/README.md`, places a gate) say that a
    new entry point joins `tools/doc-entry-points.ron`.

## Acceptance criteria

- [x] Each of the twelve items in `tools/doc-entry-points.ron` has a Rust
      code fence in its own doc comment, and `cargo xtask
      check-doc-examples` passes.
- [x] Taking the fence off `TurnRules`, or changing it to ```` ```ignore ````,
      makes the check fail and name `crates/core/src/turn.rs` and the line.
- [x] The `shuyi` crate root shows a whole game, and one example drives it
      through `Harness` in `cargo test -p shuyi`.
- [x] Every example that is not `no_run` runs in `cargo test --workspace`.
- The docs.rs criteria (the metadata and its test, the `docs-rs` job, the
  `harness` label, `/api/`) went to 2872 with their steps.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `doc_examples.rs`: a Rust fence passes; `ignore`, `text`, no
  fence and a missing item each fail with the file and line; the real
  list passes.
- Doctests: every example of step 3 and step 4, run by `cargo test
  --workspace`.

## Completion notes

Done 2026-11-28.

- `tools/doc-entry-points.ron` lists the twelve entry points, each with
  its crate, its path and its file. `cargo xtask check-doc-examples`
  (`crates/xtask/src/doc_examples.rs`) finds each declaration, reads the
  `///` lines and `#[doc = "…"]` above it, across the attributes between
  (a `#[diagnostic::on_unimplemented(…)]` over several lines too) and
  plain comments, or the crate root's `//!` block, and fails
  ```` ```ignore ````, ```` ```text ````, no fence, a declaration it
  can't find and an item outside its entry's crate, each with the file
  and the line (`crates/core/src/turn.rs:93` for `TurnRules`). It is a
  step of the `docs` gate and of CI's `docs` job.
- The examples: `TurnRules`, a counter played to its end and rebuilt from
  its `History` to the same `state_hash`; `TickSim`, the counter stepped
  with inputs into a `TickRecord` and replayed to the same hashes;
  `ActionSet`, a game's four actions and `for_ui`; `Bundle`, a mod's
  layer over the game's; `Screen`, a title that quits on cancel, updated
  with and without the action; `Ctx`, made from a game's files and read;
  `Frame`, a backend's present matching what it shows; `Harness`, a game
  started, an action pressed, the quit read; `BasicGame`, the builder
  calls and the context made from it; `run_game`, a game's `main`;
  `prelude`, the one `use`; and the `shuyi` crate root, a whole game
  (*A whole game*) and its test through the Harness (`shuyi`'s new
  dev-dependency turns on `shuyi-platform/harness`). All run but the
  three that open a window (`no_run`: the crate root's game, `prelude`
  and `run_game`), and each crate's ran in `cargo test -p <crate> --doc`.
- Their files are the blank template's five
  (`templates/shuyi-default/base/crates/game/files/`) in a
  `Layer::table`, embedded with `include_bytes!` in hidden lines: a
  doctest resolves the path from its source file. Those paths are the
  repository's, and docs.rs builds no doctest.

Deviations:

- **Split at the ticket's Split point.** With steps 6–9 done the work
  measured 2,078 counted lines, so they went to 2872 with their
  acceptance criteria, their either-order clauses and their handovers,
  and the title lost "and docs.rs shows every public feature". This
  session had them working (every crate documented as docs.rs will on
  the pinned nightly, `Harness` labelled `harness`), and 2872 records
  what that found: a copy of the whole workspace can't drop the patch,
  `shuyi-app` can't resolve on docs.rs with `in-house-sound`'s
  dependencies, three intra-doc links behind features are broken, and
  that nightly's label says "crate features" for one. 2005 is now
  blocked by 2872 too: Nick's decision of 2026-11-28 put the docs.rs
  half in the MVP with the rest of this ticket.
- Step 4 named `ScreenResult` as what a screen returns: `update` returns
  a `Transition` (a `ScreenResult` is the value a screen pops with for
  the one below), and its action comes from the frame's `FrameInput`,
  given beside `Ctx`. The `Screen` example does that; `Ctx`'s reads its
  text, a colour and the console.
- The crate root's game is about 40 visible lines, not 20: a screen that
  declares its actions and draws a line takes half of them.
- The Harness examples press with `act`, an action handed to the game,
  so no example names a key (AGENTS.md rule 8).

Follow-ups: 2872

No break: doc comments, one dev-dependency of `shuyi`, and xtask.

Book: none, no public item changed: the examples are rustdoc, and the
book's quick start already teaches the same game.

Backends: none, `Frame` gained an example in its doc comment and nothing a
backend implements changed.

Nick input: none.
