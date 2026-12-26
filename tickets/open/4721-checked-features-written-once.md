---
id: "4721"
title: "An engine crate's checked features are written once, in its manifest: a new feature is two edits in one file"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/xtask/src/api.rs", "crates/xtask/src/api/tests.rs", "crates/xtask/src/docs_rs.rs", "crates/xtask/src/api_text.rs"]
---

# 4721 — An engine crate's checked features are written once

## Context

From the audit of 2026-12-22; two auditors found it apart. Upkeep, not
speed.

Which features a crate's public API is checked with stands in four places,
five for two of the crates:

1. the manifest's `[features]`;
2. the manifest's `[package.metadata.docs.rs] features`;
3. `API_CRATES` (`crates/xtask/src/api.rs:120-261`, 142 lines);
4. `CONFIGURATIONS` (`crates/xtask/src/api/tests.rs:1914-2000`, 87 lines), a
   second copy "spelled out here rather than read from `API_CRATES`";
5. `CORE_SEMVER` and `UI_LISTING` (`:1905-1910`).

Tests hold them equal: `each_crates_docs_rs_list_is_its_entry` asserts that
2 is 3, order included, and
`every_crate_has_one_configuration_on_both_sides_and_in_both_tools` asserts
that 3 is 4. So 3 to 5 say nothing that 2 doesn't. The test that finds a
real mistake is another one:
`every_feature_of_each_crates_manifest_is_chosen_or_left_out`. It stays.

`Features` is an enum with the one variant `Only` (`api.rs:71-76`), which
each reader takes apart with a `let`.

2872 (done) made `API_CRATES` the source and the docs.rs table its copy,
since the API check came first. 2041 (done) spelled `CONFIGURATIONS` out to
have a second opinion. Since then the coverage test holds the choice, and
`packages()` (`api.rs:938`) already reads `cargo metadata --no-deps` for both
sides, whose JSON holds each package's `metadata` table. So the list can be
read with no extra process.

## Nick input

None.

## Scope

**In:**
- **The docs.rs table is the one list.** `Package` gains `checked:
  Vec<String>`, read from the package's `metadata.docs.rs.features`. The
  head's list is used for both sides, filtered by what each side declares,
  as today.
- **`API_CRATES` becomes the names alone**, in today's order, with the
  comments that say why a crate is there. It stays a list by hand, because
  `publish/tests.rs:411` compares the published crates with it: a crate that
  falls out by mistake must still fail. The `18` in the tests goes, since
  `check_catalog` compares it with the workspace.
- `ApiCrate` and `Features` go. The two functions that make the tools'
  arguments take `&[String]`.
- **A shipped crate with no docs.rs table is an error** that names the
  crate. An empty list is not: five crates have none to check today.
- The readers move over: `api_text.rs` (`site_crates`, `:756-820`),
  `docs_rs.rs` and their tests.
- **The reasons move to the manifests:** why `shuyi-app` and `shuyi` leave
  out `in-house-sound`, why `fuzz` and `testing` are in. `LEFT_OUT` stays
  beside the coverage test. The comment every manifest has over its table
  says that this list is the API check's too.
- **Tests:** `CONFIGURATIONS`, `CORE_SEMVER` and `UI_LISTING` go. One run
  over a made workspace of three crates (no feature, two features, one of
  `UNCHECKED`) checks the exact commands on both sides. The `rustdoc-args`
  and `targets` half of `each_crates_docs_rs_list_is_its_entry` stays.
- An ADR that amends ADR-0038 (the catalog's features) and says why 2872's
  and 2041's choice is turned round. `run-gates`' `reference/api.md` and
  `reference/docs-rs.md`, and the usage text, follow.
- **Either order with 4204:** if 4204 is done, its `crates_to_check` gives
  names; if not, 4204 writes it over names.
- **Either order with 4602** (`shuyi-app` and `shuyi` gain `flac` and
  `mp3`): if 4602 is done, nothing to do (its features are in the tables
  already); if not, 4602 edits the manifests alone.
- **Either order with 3825:** if 3825 is done, nothing to do (its new
  `schema` features are in the tables already); if not, 3825 edits the
  manifest alone.

**Out (do not do):**
- Which features are checked. A feature that docs.rs can't build would need
  an exception of its own; none does today.
- Which crates are listed on a PR (4204 does it), and what a removed crate
  counts as (3960 does it).

**Estimated size:** about 200 lines fewer in the end (estimated by both
auditors from the ranges above, less the new reader and test).

## Implementation steps

1. Record today's commands: run `cargo xtask api` with the tests' fake
   runner over the real metadata, and keep the list of `cargo public-api`
   and `cargo semver-checks` command lines. Keep the output of `cargo xtask
   docs-rs --features-flag` too.
2. `Package::checked` and the error. `metadata_json_with` in the tests
   (`:79-117`) makes its packages from `API_CRATES`' features: let it write
   the `metadata` table.
3. Move the readers, then delete.
4. Compare step 1's two records.
5. The manifests' comments, the ADR and the references.

## Acceptance criteria

- [ ] The command lines and the features flag of step 1 are the same before
      and after, for all 18 crates (compared as sets; said in the notes).
- [ ] A feature added to a manifest's `[features]` alone fails one test,
      which names the crate and the feature. Added to the docs.rs list too,
      everything passes with no edit in `crates/xtask`.
- [ ] A shipped crate with no `[package.metadata.docs.rs]` fails `cargo xtask
      api`, naming it.
- [ ] `git grep -nE 'CONFIGURATIONS|CORE_SEMVER|UI_LISTING|Features::Only' crates/xtask`
      finds nothing.
- [ ] `pr-size` shows fewer lines than before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: `packages` on a package with a list, an empty list, no table and no
  `docs.rs` key.
- Unit: the made workspace's commands, with a feature on one side only.
- The coverage test, over the manifests alone.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
