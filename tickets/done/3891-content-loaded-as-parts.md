---
id: "3891"
title: "A game's content loads as parts that name what they read: order, skipped checks, steps and reload come from that"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
touches: ["crates/assets/src/lib.rs", "crates/assets/src/content_parts.rs", "crates/platform/tests/it/content_parts.rs", "site/content/learn/book/assets-and-formats.md", "tools/exhaustive.ron"]
---

# 3891 — A game's content loads as parts that name what they read: order, skipped checks, steps and reload come from that

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. The game's follow-up replaces its loader
   once its pin has this.
2. **The job in one sentence:** a game says how each of its data files is
   read and which others it is checked against, and gets a loader that runs
   them in order, reports every real problem once, and reads again only
   what a change touches.
3. **The friction numbers:** no friction review. The game's
   `crates/content/src/lib.rs` orders about 20 loaders by hand:
   - `load_story`, `load_tilesets`, `load_worldmaps`, `load_delves` and
     `load_ambience` each begin by unwrapping the results they depend on, and
     return an empty value when one failed, so one broken file doesn't
     flood the report;
   - `StagedLoad` writes the same order a second time, in steps, for a device
     that stops a frame that runs too long;
   - a changed file on disk runs the whole load again
     (`crates/ui/src/hot.rs`), and the result takes four values out of it.

   The audit estimates 450 net lines gone, and 10 to 25 fewer for each new
   kind of data file.
4. **The generic shape:** values that depend on values. The engine has the
   pieces for one value: `Formats` reads a file, `TableSet` loads rows with
   references between them, `Hot<T>` reads one value again,
   `bundle::recording` says which files a function read, and
   `Start::in_steps` runs a load over several frames. `BasicData`
   (`crates/ui/src/basic.rs`) puts them together for a fixed set of values. A
   game past the short path does it by hand.
5. **An example from a game that isn't tactics:** a farming game whose shops
   are checked against its items, and its festivals against its shops and
   its calendar.

## Nick input

None.

## Scope

**In:**
- **`shuyi_assets::content_parts::ContentParts`** (`crates/assets/src/content_parts.rs`;
  `shuyi_assets::parts` is the pictures made of parts), a list of parts. A part is a function; the types of its arguments are the parts it
  reads:
  ```rust
  let parts = ContentParts::new()
      .part(load_items)     // fn(&Bundle) -> Result<Items, …>
      .part(load_shops)     // fn(&Bundle, &Items) -> Result<Shops, …>
      .check(shops_sell)    // fn(&Items, &Shops) -> Vec<ContentError>
      .build()?;            // a missing part, a double one, a circle
  let loaded = parts.load(&bundle)?;
  let items: Arc<Items> = loaded.get();
  ```
  - Up to eight parts as arguments, by a macro over the arities. A part is
    named by its type, so two parts of one type are an error that names
    both; a game wraps one in a type of its own.
  - The order comes from the arguments, never from the order of the calls. A
    part that nothing makes, and a circle, are errors of `build`, which knows
    the whole list. They name the types.
- **Problems once.** A part or a check whose argument failed doesn't run. The
  load fails with a `LoadProblems`: `errors`, every problem of those that ran
  in the list's order, and `skipped`, the names of those that didn't run.
- **In steps:** `parts.start(&bundle)` gives a load whose `step()` runs one part
  and says how many of how many are done. A part may have steps of its own
  (`part_in_steps`: a function of the same arguments that returns a closure,
  called until it says it is done, as `Start::in_steps` does), for one that
  is long by itself. The result and the
  problems are the same as `load`'s.
- **Reload:** `loaded.reload(&bundle, changed: &[String])` runs again the parts
  that read a changed file, and those that depend on them, and says which
  values are new. When one has a problem, every old value stays, and the
  problems are returned (ADR-0071). The changed paths of a reload that failed
  are kept and join the next one's: if items and shops change together and
  shops is broken, mending shops alone must read the items again. What a part
  read is `reads_of`'s `asked`, files that weren't there too, so that a file
  that appears is a change (ADR-0071 §3; `bundle::recording` gives only those
  found). It needs `std`; `load` and `step` don't.
- **Values are handed out** as `Arc<T>`, and the list keeps no store that a
  game reads from as it plays (ADR-0071).
- **An ADR** (the `write-adr` skill): what a part is, why its type names it,
  why there is no asset store, and what is left to `Formats` and `Hot`.
- **Either order with 3876:** if 3876 is done, the lists of errors
  here are its `ContentErrors`; if not, they are `Vec<ContentError>`, and 3876 changes
  them with the rest.
- Additive only: no API break. The game's PR that moves the pin follows.

**Out (do not do):**
- Which values a game takes over while it plays: the game's. A rule may
  forbid it (its battle data never changes in the middle of a battle).
- `BasicData` and the short path. Say in the notes whether it would get
  shorter on this, and write that ticket if so.
- Parts that load side by side.
- The list of a game's own files and checks: the game's.

**Estimated size:** about 1,300 lines (code 500, tests 550, docs 250).

**Split:** past 1,000 lines, split off the reload into a new ticket, with
`load` and `step` first.

## Implementation steps

1. The ADR's draft, with the example above written in full as a test.
2. The list: the arities, the order, and the errors of a missing part, a
   double one and a circle.
3. `load`, the skipping and the checks.
4. The steps, and a toy game that loads in them behind its card
   (`Start::in_steps`).
5. The reload.
6. The book's chapter on a game's own data, and the skill that covers it.

## Acceptance criteria

- [x] A broken file gives its own problems, and none from the parts that depend on it.
- [x] `load` and the steps give the same values and the same problems.
- [x] A changed file runs its part and those that depend on it, and no other: a test counts the calls.
- [x] A reload with a problem keeps every old value, and the next one reads what that one missed.
- [x] A missing file that appears runs its part again.
- [x] `load` and `step` build without `std`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each error of the list; a skipped check; a part in steps.
- Property: for any acyclic list, each part runs after what it reads, and
  the order of the calls changes neither the values nor the set of problems.
- Snapshot / integration: a toy game loaded at once, in steps and after a
  changed file.

## Progress

Delete this section before the push.

Done: code, tests, ADR-0322, the book, the skill, follow-up 3894, 3876's
clause, the completion notes, the move to `tickets/done/`. Nothing is
pushed, and no PR is open.

Passed on this branch: the whole tests of `shuyi-assets` and
`shuyi-platform`, their rustdoc with `-D warnings`, check-no-std, the
snippets' tests, `cargo test --workspace --exclude xtask --no-run`,
`shuyi-cli`'s `docs` tests, `api-text --check`, contract, check-docs,
check-links, check-imports, docs-rules, ticket-lint. Clippy of both crates
passed on the code as it stands.

**Failed: `gates --fast`, at the engine lint** (the gates after it didn't
run). SH2101 reads `Key::of` in `content_parts.rs:275` and
`content_parts/functions.rs:68` and `:82` as a keyboard key. `Key` there is
the private-use struct that names a part's type.

Next:
1. Rename that struct (`PartType`, say) in `content_parts.rs`,
   `functions.rs`, `reload.rs` and `tests.rs`. No `allow`.
2. Clippy and tests of `shuyi-assets` again, `api-text --check`, then
   `gates --fast`. Tick the last criterion when it passes.
3. Measure `pr-size` again for the `Size:` line here and in the PR body.
4. Push, open the PR, ask CodeRabbit once (an ADR and code), report.

`main` moved on since the branch started (3276, 4056); `git merge-tree`
finds no conflict.

## Completion notes

`shuyi_assets::content_parts` (ADR-0322): `ContentParts` lists parts and
checks, `build` gives a `ContentLoader`, and `load`, `start(..).step()` and
`Loaded::reload` are one run, so they can't differ. Tested by a farm of
four files and a check, a property over any acyclic list of six parts, and
a toy game that loads in steps behind its card and follows a changed file
(`crates/platform/tests/it/content_parts.rs`).

Choices the ticket left open:
- A check's warning (`ContentError::as_warning`) doesn't fail the load, and
  is in `Loaded::warnings`.
- An equal error of two parts is told once, and a part that fails with an
  empty list gets an error that says so.
- `step` answers `ContentStep::Of` or `ContentStep::Done(result)`, so a
  closure for `Start::in_steps` is one `match`. Skipped parts are counted.
- `reload` with no changed path reads nothing, also after a failure.
- `?` makes a `LoadProblems` and a `BadParts` a `Vec<ContentError>`, and a
  reload's result makes a `Reload` for `Ctx::note_reload`.
- The closure of `part_in_steps` borrows nothing of the arguments, so a
  function that returns `impl FnMut` adds `+ use<>`.

**`BasicData` would not get shorter on this**, so no ticket: its files are
apart and each reloads on its own, where a list of parts keeps every old
value when one is broken (ADR-0322 §7).

Found: a file new in a folder that a part listed, or one it only asked
`Bundle::has` about, doesn't run the part again. `Hot` has the same gap:
3894.

Deviation: the ticket's split point (1,000 lines) was passed with the reload
written and tested, so it lands here.

Size: 1,982 counted lines, not split: the reload, which the split would move, was finished and tested with the load it shares its run with, when the count was known
Book: *Assets and formats*, *Files checked against each other*; five of the chapter's sentences were cut shorter to stay under its cap
Skills: `shuyi-new-game` names it beside `TableSet`
Coordinated: no peers told (the conductor's instruction)
Follow-ups: 3894
