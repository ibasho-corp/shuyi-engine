---
id: "3798"
title: "A game that names the engine's default features by hand learns when they change: a default added or removed needs a fixed `Behaviour:` line, and `shuyi changes` points at the game's `Cargo.toml` line it misses"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 3798 — A game that names the engine's default features by hand learns when they change

## Context

A game that builds for the Playdate turns the engine's default features
off and names the ones it keeps. Visions of Shuyi does: its root
`Cargo.toml` (at engine pin `670e4f93ee87a85ad379f5b9a7269bb49eba16b5`,
read with `gh api repos/ibasho-corp/visions-of-shuyi/contents/Cargo.toml`)
has `default-features = false` on `shuyi-core`, `shuyi-assets`,
`shuyi-ui`, `shuyi-platform`, `shuyi` and `shuyi-app`, each with a
hand-written `features = [...]`.

**It already went wrong once.** 3084 (done 2026-12-05) made
`in-house-sound` a default of `shuyi` and `shuyi-app`, and wrote it in
prose: `tickets/done/3084-…md:218`, "a game that turns the default
features off plays on quad-snd unless it names `in-house-sound` with the
kits it keeps". The game's pin move to `670e4f93` (visions-of-shuyi
#1008, merged 2026-12-12) set `default-features = false` and listed
`shuyi`'s defaults as `["std", "app", "system-languages", "grid",
"dialogue", "cinematic", "bots"]` and `shuyi-app`'s as
`["system-languages", "dialogue"]`: `in-house-sound` was missing, so the
game went on playing through quad-snd without a word. game#1241 added it
afterwards. The game's `engine-pin` skill runs `cargo shuyi changes
--to <main>` and reads every `Behaviour:` line; among 50 engine PRs' lines,
that one sentence was passed over.

So the announcement exists but is free prose with nothing that points at
the game's line, and nothing makes the next default change announce
itself at all. The defaults today (`crates/*/Cargo.toml`, `[features]
default`): `shuyi` `["std", "app", "system-languages", "grid",
"dialogue", "cinematic", "bots", "in-house-sound"]`, `shuyi-core`
`["std", "bots"]`, `shuyi-assets` `["std"]`, `shuyi-ui` `["std", "grid",
"dialogue", "cinematic"]`, `shuyi-platform` `["std", "grid", "dialogue",
"bots"]`, `shuyi-app` `["system-languages", "dialogue",
"in-house-sound"]`.

**Where the warning goes.** `shuyi changes` (`crates/cli/src/contract/changes.rs`,
ADR-0169, ADR-0171) is what a game runs when it moves its pin, and it
already reads the game's `Cargo.toml` files to find migrations' `find`
strings (`changes/walk.rs`). `shuyi doctor` checks the machine, not a
game, and nothing runs it at a pin move. So: the engine's `api` job
makes every change of a default list write a `Behaviour:` line in one
fixed form, and `shuyi changes` reads that form and names the game's
`Cargo.toml` line that turns the crate's defaults off without the new
feature.

## Nick input

None.

## Scope

**In:**
- **The fixed form**, one line per feature:
  ``Behaviour: <crate>[, <crate>…]: default features gain `<feature>` ``
  or ``… lose `<feature>` ``, optionally followed by `: <more>`.
  `tickets/README.md`'s *Breaking changes* says it, beside the
  `Behaviour:` line.
- **The guard, in `cargo xtask api`** (`crates/xtask/src/api.rs`, with
  `--pr-branch`): for each crate of `API_CRATES`, it reads `[features]
  default` from the base's and the head's `Cargo.toml`; each feature
  added or removed needs a line of that form in the PR's ticket naming
  the crate and the feature, or the run fails, printing the line to
  write. If `cargo-semver-checks` also reports a removal as a break,
  its `Breaking:` line is asked as today; the `Behaviour:` line is
  asked either way.
- **`shuyi changes` points at the game's line.** For each entry's
  `Behaviour:` line of the `gain` form, it reads the game's `Cargo.toml`
  files (the ones `walk.rs` already lists, with `toml_edit`, which
  `shuyi-cli` has) and finds each dependency on a crate the line names
  (by its `package =` when it has one, else its key; in
  `[workspace.dependencies]` and every `[*dependencies]` table, dev,
  build and `[target.….…]` ones included) with `default-features =
  false` and a `features` list without the feature. A member's `{
  workspace = true, features = [...] }` adds its features to the
  workspace's entry: the feature named there counts as named, and the
  site is the workspace's line. Each becomes a site under the entry:
  file, the line holding `default-features = false`, crate and feature.
  A feature reached only through another feature (`app`) doesn't count
  as named. The text answer prints it as
  "`Cargo.toml:39`: `shuyi` has its default features off and doesn't
  name `in-house-sound`, which the engine's default build now has: name
  it to keep that build, or leave it off". A `lose` line has no site (a
  game that names the feature keeps it).
- The answer's new field is additive (its entry type is
  `#[non_exhaustive]`, ADR-0039 kind 6), so the contract's `VERSION`
  stays (ADR-0151); the schema snapshot and `docs/contract.md` gain it.
- Docs: `docs/change-feed.md` (the `behaviour` row says the form), the
  shipped skill that runs `shuyi changes` (`skills/shuyi-new-game`,
  which names it; and any other the worker finds with `grep -rn "shuyi
  changes" skills`), and the book's page on agents' tools
  (`site/content/learn/book/tools-for-agents.md`) if it lists the
  answer's fields.

**Out (do not do):**
- `shuyi doctor` (it checks the machine; 3747 changed its `rust`
  check).
- Reading the old free-prose lines (3084's): only the fixed form is
  read.
- The game's side: its `engine-pin` skill reading the new sites, and its
  workflows' `apt-get` lines (report 4.10's other half) are game tickets,
  written in the game repository.
- A changed feed (`changes.json`): the line's text already carries
  what `shuyi changes` reads.

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

## Implementation steps

1. `api.rs`: a pure `default_changes(base: &str, head: &str) ->
   (Vec<String>, Vec<String>)` over two `Cargo.toml` texts (the `toml`
   crate xtask has), and the check against the PR's ticket's
   `behaviour_lines` (`crates/xtask/src/tickets.rs`), next to the
   `Book:`/`Skills:` rules (`book_rule`, about line 1332), skipped as
   they are without `--pr-branch` or a ticket. A line may name more
   crates than changed; each (crate, feature) needs one line naming
   both; a rename is a `gain` and a `lose`.
2. `tickets/README.md`, *Breaking changes*: the fixed form.
3. A new `changes/defaults.rs`: parse the form from a `Line`'s text
   (its own parser: xtask and `shuyi-cli` share no crate, so both are
   tested on the same example lines, those of step 2); a `defaults`
   field on the entry (`Vec<DefaultSite>`, `#[non_exhaustive]`,
   `#[serde(default)]`), one site per entry that has a matching line; the
   sites from the game's `Cargo.toml` files; the text answer's line.
4. The schema snapshot, `docs/contract.md`, `docs/change-feed.md`, the
   skill pack.

## Acceptance criteria

- [x] A PR that adds `foo` to `shuyi`'s `default` fails `cargo xtask api
      --pr-branch` without ``Behaviour: shuyi: default features gain `foo` ``
      in its ticket, and passes with it; the same for a removal and
      `lose`.
- [x] `shuyi changes --feed <fixture>` on a game whose `Cargo.toml` is
      the Visions of Shuyi line of #1008 (`shuyi` with
      `default-features = false` and no `in-house-sound`), with an entry
      ``Behaviour: shuyi, shuyi-app: default features gain `in-house-sound` ``,
      lists that `Cargo.toml` line as a site, in the JSON and the text.
- [x] A game that names the feature, or keeps the default features on,
      gets no site.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `default_changes` on added, removed, reordered (no change) and
  absent `default` lists.
- Unit: the api rule with a fake ticket, with and without the line, and
  with a line naming the wrong crate.
- Unit: the form's parser (`gain`, `lose`, two crates, a trailing `:
  …`, a free-prose line that isn't it).
- Unit: the `Cargo.toml` sites: an inline table, a
  `[dependencies.shuyi]` table, `[workspace.dependencies]`, a member
  with `workspace = true` (its site is the workspace's line), and
  `default-features` absent or `true` (no site).
- Snapshot: `changes`' text answer with a site, beside the existing
  snapshots in `crates/cli/src/contract/changes/snapshots/`.

## Completion notes

`cargo xtask api --pr-branch` now asks each feature a default list gains
or loses for its `Behaviour:` line (ADR-0336), and `shuyi changes` lists
the `Cargo.toml` lines that miss a gained one, under each entry's
`defaults`.

Deviations:

- The default lists are read from `cargo metadata`, which the api job
  already runs on both sides, not by parsing the two `Cargo.toml` texts
  with `toml`; `default_changes` takes the two lists.
- An ADR (0336) records the fixed form, which the ticket didn't plan.
- No guide changed: no direction, module or move was added.
- The branch started from 3728's (`shuyi changes`' `walk.rs`).

Guard: `a_run_reads_the_default_features_of_both_sides` and
`a_default_feature_gained_or_lost_needs_its_behaviour_line`, and the api
job itself on each PR.

Coordinated: no peers told (the conductor's instruction)

Behaviour: shuyi-cli: `changes` lists, in each entry's new `defaults` field and its text, the lines of a game's `Cargo.toml` that turn a crate's default features off without a feature they gained

Game: nothing to adopt, its engine-pin review may read the new sites in a ticket of its own.

Follow-ups: none
