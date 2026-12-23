---
id: "3960"
title: "`cargo xtask api` fails a removed listing line no ticket names, and a `Breaking:` line names each item it covers"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3960 — `cargo xtask api` fails a removed listing line no ticket names, and a `Breaking:` line names each item it covers

## Context

CI's `api` job (`cargo xtask api`, `crates/xtask/src/api.rs`,
[ADR-0038](../../docs/adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md),
tickets 2010 and 2041) makes sure each break of the public API is named
before the game moves its pin. This ticket is a follow-up of 2010, which
2005 waits for: it joins 2005's `blocked_by` as one (Nick, 2026-12-14).
Two gaps let a break through:

1. **A removed listing line that `cargo-semver-checks` doesn't flag is
   only a warning.** ADR-0038 §5 says so ("never a failure"), and
   *The verdict as a label* labels such a PR `api: added`. `lost_lines`
   (`api.rs:1207-1221`) writes the warning, and `verdict`
   (`api.rs:564-575`) says `Added`. In #935 (ticket 3785), `shuyi_cli::mcp::host::serve`'s
   writer went from `impl core::io::write::Write` to `impl
   core::io::write::Write + 'static`, which breaks a caller that passes
   a borrowed writer. The semver check found nothing. The `api` job of
   CI run 49199194943 (job 151352517991) printed
   `**Warning:** shuyi-cli: 1 removed line(s) cargo-semver-checks didn't
   call breaking: read them`, then `**Pass:** no semver finding`, and the
   PR got `api: added`. 3785's notes have a `Breaking:` line for it only
   because its author chose to write one. The retro of PRs #838–#941
   found this once in 31 PRs with an `api` run. ADR-0038's
   *Consequences* already says the semver check "is a floor, not a
   proof: some trait-bound and generic changes pass it".
2. **A `Breaking:` line is matched by crate, not by item.** `rule`
   (`api.rs:1223-1300`) collects `named_crates` (`api.rs:1456`) from
   the ticket's `Breaking:` lines and passes when every breaking
   *crate* is named. One line for one item of `shuyi-ui` covers every
   other break in `shuyi-ui` in the same PR, so the changelog
   (`cargo xtask changelog`, 2804) and the game's pin review miss them.

A precedent is already in the code: ticket 3506 made each line an
`UNCHECKED` crate's listing loses a finding of its own,
`LISTING_LINE_REMOVED` (`listing_line_removed`, `api.rs:270-300`), "a
break as a semver finding is". This ticket does the same for every
crate, for the lines no semver finding covers.

ADR-0038's *Alternatives considered* turned down "only
`cargo-public-api`'s diff" because "every removed line would be a
break, a signature that only grew a generic default too". That is
still true, and it is why the semver findings stay the main signal. A
removed line counts as a break only when no finding covers it. A
removal that really breaks nothing (a generic default added) costs one
`Breaking:` line saying no game code changes, the way ADR-0038 §7 and
ADR-0105 already handle a wrong finding. This changes ADR-0038 §5, §6
and *The verdict as a label*, so it gets a new ADR that amends them
(below).

**The game:** its `engine-watch` crate reads each engine PR's labels
and `Breaking:` lines (`gh search code --repo
ibasho-corp/visions-of-shuyi 'api: added'` finds
`crates/engine-watch/src/fetch.rs` and `render.rs`; the game pins
`670e4f93`). A PR like #935 then lands under its *Breaking* heading,
which is the point. Nothing in the game has to change.

**Either order with 4204:** if 4204 is done, the removed-line check runs over the crates `api` lists (a crate not in the diff's closure has no removed lines); if not, 4204 keeps this check over the crates it lists.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

A third gap: a removed crate is never compared. `compare_crates`
(`api.rs:799-825`) walks the head's `API_CRATES` and only looks names up
in the base's packages, so a crate the PR deletes or renames is never
visited, and `check_catalog` makes the PR take its entry out. A crate the
umbrella doesn't re-export (`shuyi-server`, `shuyi-embed`,
`shuyi-alloc-count`) then goes with `api: none`; a re-exported one shows
only as lost lines of `shuyi`.

Amended 2026-12-22 (audit): a removed crate is a break too.

## Nick input

None.

## Scope

**In:**
- **Removed lines become breaks.** For every crate with a base listing
  (not `new`), each removed listing line that no semver finding covers
  becomes an item of a `listing_line_removed` finding, as `UNCHECKED`
  crates' lines already do. A finding covers a removed line when the
  line's item path equals the path of one of the finding's items, or
  sits under it (a finding on `struct shuyi_core::Foo` covers the
  removed `pub fn shuyi_core::Foo::new(…)` line). The finding for a
  contract schema break (`contract_schema_break`) covers no lines.
- **A removed crate is a break.** After `compare_crates`' loop, each
  package of the base that `is_shipped` accepts and the head lacks gets a
  `CrateApi` with one finding, `crate_removed`, whose item is the crate's
  name. A `Breaking:` line that names the crate names it. A crate that
  becomes a repository tool counts too. `exhaustive::check` must still
  ask to take a removed crate's rows out of `tools/exhaustive.ron`. The
  new ADR says all this.
- **The label:** `verdict` says `Breaking` for any finding, this kind
  included. `lost_lines` and its warning go: the lines are breaks now,
  listed in *The breaks*.
- **Per-item `Breaking:` lines.** `rule` passes only when each break
  item is named by a `Breaking:` line that names its crate. A break
  item is each item of each finding (a removed line counts as the item
  it declares). An item is named when a name in the line's `<item>`
  field is a contiguous run of the item's path segments, relative to
  the crate. So `serve`, `host::serve` and `mcp::host::serve` all name
  `shuyi_cli::mcp::host::serve`, and `Foo` names `Foo::new` (a type or
  module names everything under it). A name must say which item it
  means: when it equals one break item's whole relative path, it names
  that item (and what is under it) only, so `Pos` names
  `shuyi_core::Pos` and not `shuyi_core::grid::Pos`. Otherwise, a name
  whose runs end at two different paths among the crate's break items
  (`Config` in `audio::Config` and `ui::Config`) names neither, and the
  failure asks for a qualified name. A `contract_schema_break` finding's
  items are schema names, not paths: it is named, as today, by a line
  that names `shuyi-cli`.
- **The failure** lists each unnamed item under its crate, with an
  example line for each:
  `Breaking: shuyi-cli: mcp::host::serve: <what a game changes>`.
- A new ADR (the `write-adr` skill; `- **Amends:** ADR-0038 §5, §6 and
  *The verdict as a label*`). It says what changed and why, answers
  ADR-0038's alternative as the Context does, and gives the matching
  rule. ADR-0038's own text stays as it is: its changed-by link is
  generated (ADR-0205).
- Docs (the `document` skill): the `work-ticket` skill, §5 (now "CI's
  `api` job fails a break whose crate no line names"): one line per
  item, and the item named as the rule reads it.
  `tickets/README.md`'s *Breaking changes* if its wording says crate.
  The `dependency-upkeep` skill's step 3, which says the `api` job fails
  a Dependabot PR that breaks the API, needs no change. Run `pwsh -File
  scripts/sync-agent-skills.ps1`.

**Out (do not do):**
- Changing which crates or features are listed (2040, 2041), the
  semver tool's version, or `parse_semver`.
- The golden-value breaks (2035) and the release check against
  crates.io (2028).
- Checking old done tickets' `Breaking:` lines: the rule reads only the
  PR's own ticket.

**Estimated size:** about 980 lines (code 380, tests 450, docs and ADR 150).

**Split:** past 1,000 lines, split off the per-item matching (steps 3–4)
into a new ticket, keeping the removed lines as breaks matched by crate.

## Implementation steps

1. **An item's path.**
   - From a removed listing line: for an `impl … for <Type>` line, the
     `<Type>` path. Otherwise, the first path that starts with the
     crate's lib name (`-` turned to `_`), up to `(`, a space, a
     `!` (a macro's) or a lone `:` (a field line's `name: Type`), never
     a `::`, skipping a type's generic arguments as `listed_path` does
     (`api_text.rs:449`), so `…::FrameInput<A>::held(&self)` gives
     `…::FrameInput::held` (a test of it): the path of
     `pub fn shuyi_assets::audio::MusicSwitch::new(…)` is
     `audio::MusicSwitch::new`, and of `pub macro shuyi::files!` is
     `files`, so `Breaking: shuyi: files: …` names it (a test with that
     line, as `listed_path`'s cases in `crates/xtask/src/api_text/tests.rs`
     have it).
   - From a semver item such as `method shuyi_core::Foo::bar`: the first
     token that starts with the crate's lib name and `::`, with
     `without_file` already applied (the shapes are in `failures`' tests
     in `crates/xtask/src/api/tests.rs`).
   - Return the path relative to the crate, as segments. A line or item
     with no crate path (a blanket `impl<T> … for T`, the crate root, a
     lint whose item names no path) has no item path: any `Breaking:`
     line naming its crate names it.
2. **Removed lines become breaks.** In `compare_crates`
   (`api.rs:780`), after the findings are known (where
   `unchecked_findings` already runs for `UNCHECKED` crates, `:815`),
   add a `LISTING_LINE_REMOVED` finding to each other crate whose
   removed lines aren't covered (rule in the Scope). One function does
   it for every crate: an `UNCHECKED` crate simply has no semver
   finding, so all its removed lines are items, as today. The finding's
   items stay the whole listing lines, so the summary shows each one.
   Delete `lost_lines` and its `warnings` plumbing if nothing else uses
   them (grep `api.rs`, `api_text.rs` and `.github/workflows/`). Update
   the summary's table if a column's meaning changed.
   After the loop, add the `crate_removed` entries the Scope describes.
3. **Names in a `Breaking:` line's `<item>` field.** The field is the
   text after the crate list's `:` and up to the next `: ` (a colon
   followed by a space, so a path's `::` doesn't end it), trimmed. When
   it holds backticks, the names are the backticked spans. Otherwise
   they are its parts split at commas outside `{}`, `<>` and `()`.
   From each name, drop the attributes (`#[…]`), the generics (`<…>`),
   the call parentheses and a leading crate lib name; expand
   `a::{b, c}` to `a::b` and `a::c`; keep only names made of
   identifier segments joined by `::`. Keep `breaking_lines` in
   `tickets.rs` as the one reader of the lines (ADR-0038 §6).
4. **`rule`, per item.** For a work PR, collect each break item, one
   per distinct path in each crate (several removed lines with one path
   are one item to name). Mark it named when a `Breaking:` line names
   its crate and one of that line's names is a contiguous run of its
   segments, compared whole (`Foo` doesn't name `FooBar`), and the name
   is not ambiguous (the Scope's rule: a whole-path match wins, and
   runs ending at two different paths name nothing). A line
   naming several crates offers its names to each of them. Fail with
   the unnamed items, as the Scope says. The pass message counts the
   items named.

The new pure functions (an item's path, the names of a field, whether a
name names a path) go in a submodule, `crates/xtask/src/api/names.rs`,
beside `constructors.rs` and `exhaustive.rs`, with their own tests
there. `rule` and `compare_crates` call them.
5. Write the ADR, then the docs.

## Acceptance criteria

- [ ] #935's shape fails: a crate whose listing loses `pub fn shuyi_cli::mcp::host::serve(…, impl core::io::write::Write) -> u8` with no semver finding is labelled `breaking`. Its ticket passes only with a `Breaking:` line naming `shuyi-cli` and `serve` (or `host::serve`, or `mcp::host::serve`).
- [ ] A removed line covered by a semver finding is not a second break: a finding on `struct shuyi_core::Foo` plus removed lines for `Foo` and `Foo::new` asks for one name, `Foo`.
- [ ] Two breaks in one crate, with a `Breaking:` line naming only one of them, fail, naming the other item and an example line.
- [ ] A line naming `` `audio::{AudioConfig, MenuSound}` `` names both items, and a line naming a module names the items under it.
- [ ] A name never covers two unrelated breaks: with `Pos` and `grid::Pos` both removed, a line naming `Pos` leaves `grid::Pos` unnamed, and with `audio::Config` and `ui::Config` both removed, a line naming `Config` names neither and the failure asks for a qualified name.
- [ ] A `contract_schema_break` is still named by a line naming `shuyi-cli`.
- [ ] A PR with only added lines is `api: added`, as before.
- [ ] A base package the head lacks is labelled `breaking`, fails without
      a `Breaking:` line naming the crate and passes with one (the twin of
      `an_added_crate_missing_from_the_base_is_added`,
      `api/tests.rs:2273`).
- [ ] The new ADR amends ADR-0038 §5, §6 and *The verdict as a label*, and `cargo xtask check-docs` passes.
- [ ] The `work-ticket` skill says one `Breaking:` line names each item, and `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`api/names.rs`): an item's path from a `pub fn` line, an
  `impl … for` line, a blanket impl, a field line and a line with no
  crate path, and a path whose `::` the reader keeps
  (`audio::MusicSwitch::new`); names from a `<item>` field with and without backticks,
  with generics holding a comma, `#[non_exhaustive]` and a braced
  group; whole-segment runs (`Foo` names `Foo::new`, not `FooBar`);
  an ambiguous name (`Pos`, `Config` above).
- Unit (`crates/xtask/src/api/tests.rs`, with the fake `Runner` the
  tests already use): coverage of a removed line by a finding (equal,
  under, unrelated); `verdict` on removed lines with no finding
  (`Breaking`) and added lines only (`Added`).
- `rule`: each acceptance case above as its own test. The existing
  `rule` tests still pass, or each one changed says why in its name.

## Completion notes
