---
id: "3955"
title: "The site publishes again: llms.txt links the API text of the crates api-text writes, from one list of the site's crates, and a PR's CI fails when the two disagree"
type: bug
milestone: MVP
tier: 0
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3955 — The site publishes again: llms.txt links the API text of the crates api-text writes, from one list of the site's crates, and a PR's CI fails when the two disagree

## Context

**What broke.** `pages.yml` has not deployed the website since
2026-12-05. Its last successful run is 47472942639 (head `d67df23f`,
PR #837). Every run after it failed or was cancelled. Over
2026-12-05 to 2026-12-14 that was 49 failed, 57 cancelled and 2
successful (the two on 2026-12-05 before #841). In each failed run,
the `build` job fails at the step *Write the docs for agents*
(`cargo xtask llms --public site/public …`) with this error, and
`deploy` is skipped:

```text
error: llms.txt:169: https://shuyi.dev/api/shuyi_guard.txt names no file in site/public
llms: 1 error(s)
```

The first failed run is 47481362083 (2026-12-05 04:58 UTC), the push of
`3d72f9448`, PR #841, ticket 3741 (`tickets/done/3741-floor-guards-as-checks.md`).
The latest run checked, 49205880231 (head `1ce5fb37b`, 2026-12-14),
fails the same way. Its message has `llms.txt:171`. So the whole site has
been frozen at 2026-12-05 for nine days: Learn, the API docs, `llms.txt`
and `llms-full.txt`, and the change feed. `https://shuyi.dev/changes/changes.json`
answers `Last-Modified: Sat, 05 Dec 2026 04:05:45 GMT`, its newest
commit is `d67df23f`, and every PR from #838 to #941 is missing from
it. The game found this from its pin (2026-12-14): see 3796 for what
`cargo shuyi changes` answered.

**Why.** Three places each decide which crates the site documents, and
#841 changed one of them:

- `site/check-build.sh` (line 90 on): every `shuyi*` package under
  `crates/` has a row in `site/data/api.toml`, *except one whose
  `Cargo.toml` says `publish = false`*. #841 added that exception for
  its new crate `shuyi-guard` (`crates/guard`, a tool of this
  repository, `publish = false`).
- `cargo xtask api-text` (`crates/xtask/src/api_text.rs`,
  `site_crates`): writes `/api/<crate>.txt` for each crate of
  `site/data/api.toml` (each must be in `api::API_CRATES`). `shuyi_guard`
  isn't there, so no `shuyi_guard.txt` is written.
- `cargo xtask llms` (`crates/xtask/src/llms.rs`, `api_crates`, about
  line 1501): lists **every** `shuyi` and `shuyi-*` package in
  `crates/*/Cargo.toml` in `llms.txt`'s *API* section, each linking
  `api/<lib>/index.html` and `api/<lib>.txt`. It doesn't read the
  `publish = false` exception or `api.toml`. It still lists
  `shuyi_guard`, and its link check (`llms.txt:…: … names no file`) fails
  the build.

`shuyi_guard/index.html` exists, because `cargo doc --workspace --lib`
builds every library. Only the `.txt` is missing, which is why only that
link fails.

**Why no PR caught it.** CI's `site` job (`.github/workflows/ci.yml`,
about line 2077) runs `cargo xtask llms` over a Zola build. Its comment
says it checks "every llms.txt link resolving but the API docs'
(pages.yml builds those)". The API links are checked only in
`pages.yml`, on `main`, after the merge. Nothing reads a failed Pages
run there either: open ticket 3580 watches CI alone. The site stayed
broken until the game noticed that the feed was stale.

**The class.** A link that `llms.txt` (or another page) makes to a file
that only `pages.yml` writes, from a list of its own, can drift from the
list that writes the file. A PR's CI never sees the drift, and `main`
then stops publishing in silence. Earlier tickets searched:
`tickets/done` for `api.toml`, `names no file`, `llms.txt` and `Pages`,
and `git log -i --grep=pages`. 3589 (`tickets/done/3589-site-links-over-https.md`)
fixed a different failure of the same Pages build (an `http://` base
URL) and guarded it in `pages.yml`. The guard ran only on `main`, which
is this class's second half. No ticket kept the crate lists together.

## Nick input

`None.`

## Scope

**In:**
- **One list, one name.** `site/data/api.toml` becomes the only list of the
  crates whose API the site documents. A row's `name` is the crate's
  rustdoc name: its `[lib] name` when its `Cargo.toml` sets one, else
  its package name with `_` for `-` (as `api.toml`'s header says, and
  as `llms.rs`'s `api_crates` reads it today). One function maps a
  package to that name, and the reader (`site_crates`, which today
  matches `api::API_CRATES` by the package name alone), `llms`'s list
  and the membership check all use it. `llms.rs`'s `api_crates` reads
  it, as `api_text::site_crates` does, instead of walking `crates/`.
  The description `llms.txt` shows stays each package's `description`
  from its `Cargo.toml`, looked up by the row's name. A row naming no
  package under `crates/` is an error. Make `api_text`'s reader `pub(crate)`
  and call it from `llms.rs`, rather than parsing `api.toml` a second
  time.
- **Membership stays checked in one place.** `site/check-build.sh`'s
  loop (every published `shuyi*` package has a row) moves into Rust,
  beside the reader, with the same `publish = false` exception. Call it
  from `cargo xtask llms`, which the `site` job runs on every PR, so a
  PR that adds an engine crate and no row fails there. Delete the shell
  loop, so the rule lives once.
- **A PR's CI checks the API links' shape.** In the `site` job's run
  (no `--public` API folder), `cargo xtask llms` checks that each
  `api/<lib>/index.html` and `api/<lib>.txt` link in `llms.txt` names a
  crate of `api.toml`. Today it skips those links. With the one list
  this holds by construction. The check is the guard that fails if a
  second list ever comes back.
- **A failed Pages run on `main` is reported.** **Either order with
  3580:** if 3580 is done, add `Pages` to the `workflows:` of its
  `main-red.yml` and extend its fixtures with a failed Pages run; if
  not, nothing to do (3580 watches Pages too, as its Scope says).
- **The site catches up on its own.** Once a Pages run passes, the next
  feed entry covers `d67df23f..<head>` in one range: `cargo xtask
  changes` reads the live feed's last commit as `--previous`
  (`crates/xtask/src/changes.rs`, `log_args`). The feed's docs already
  say that an entry spans skipped or failed builds
  (`docs/change-feed.md`). After the merge, check the first green Pages
  run's feed: its newest entry's `from` is `d67df23f…` and its `to` is
  the merge. Write the run id in the completion notes.

**Out (do not do):**
- Documenting `shuyi-guard`'s API on the site: it is a tool of this
  repository (`publish = false`), and 3741 chose to leave it out.
- `llms-full.txt`'s budget. Run 49205880231 warned that it is 1,899
  bytes under its 400,000 (`FULL_BUDGET_BYTES`). That is a warning by
  design (2876), not this failure.
- `cargo shuyi changes`' answer when the pin is past the feed: 3796.
- Re-running the failed runs by hand: the next push to `main` deploys.

## Implementation steps

1. `crates/xtask/src/api_text.rs`: make the reader of `site/data/api.toml`
   (`SiteCrates`, `site_crates` or a smaller function returning the
   rows' names and `text`) `pub(crate)`.
2. `crates/xtask/src/llms.rs`, `api_crates`: build the list from those
   rows. Each row's `lib` is its `name`. Its description is the
   `Cargo.toml` `description` of the package under `crates/*/` whose
   rustdoc name (Scope: `[lib] name`, else the package's name with `_`
   for `-`) is the row's name. `site_crates`' match against
   `api::API_CRATES` goes through the same function. So does the
   rustdoc JSON lookup: `rustdoc_index::build` reads
   `json_path(target_dir, &package.replace('-', "_"))`
   (`crates/xtask/src/rustdoc_index.rs`, about line 314). Rustdoc
   names that file after the library, so a crate with a `[lib] name`
   of its own (`shuyi_window.json` for `shuyi-app`) would not be found.
   Pass the rustdoc name in from `api_text::run`.
   Keep the sort by `lib`.
3. In `api_text.rs`, beside the reader, add the membership check
   ported from `site/check-build.sh`. It is called from `llms`'s `run`
   alone (`cargo xtask api-text` keeps its own checks), so the rule
   lives once: every package under
   `crates/*/Cargo.toml` named `shuyi` or `shuyi-*`, without
   `publish = false` in its own `[package]`, has a row; each row names
   such a package. Run it in `llms`'s `run`, both with and without
   `--full-only`, and report each miss in the same words the shell used
   (`site/data/api.toml has no row for <package> (its API docs,
   /api/<lib>/)`), and a row naming no package as `site/data/api.toml:
   the row <name> names no shuyi package under crates/`.
4. In `llms`'s link check (about line 1775), when `--public` has no
   `api/` folder (CI's `site` job), stop skipping the API links. Check
   that each one names a crate of the list instead.
5. Delete the loop from `site/check-build.sh`, and update the comments
   in `ci.yml`'s `site` job and in `api.toml`'s header that describe
   the checks.
6. Before asking for the merge, run the Pages build on the branch:
   `gh workflow run pages.yml --ref <branch>`. Its `build` job must pass.
   Its `deploy` job may be refused off `main` by the `github-pages`
   environment, and that is expected. Download its `github-pages`
   artifact and read `changes/changes.json`: the newest entry's `from`
   is `d67df23f…`. Write the run id and what the feed held into the
   completion notes.

## Acceptance criteria

- [x] `cargo xtask llms` lists exactly `site/data/api.toml`'s crates in `llms.txt`'s *API* section. `shuyi_guard` is not listed.
- [x] A scratch workspace with a published `shuyi-*` crate and no row fails `cargo xtask llms` with the "has no row" message. One whose crate says `publish = false` passes.
- [x] A row naming no package fails with an error naming the row.
- [x] With the API folder absent, an `llms.txt` API link to a crate of no row is an error (a unit test of the link check).
- [x] `site/check-build.sh` no longer checks the rows, and nothing else does it twice.
- [x] A `pages.yml` run dispatched on the branch passes its `build` job. Its id is in the completion notes.
- [x] That run's artifact has `changes/changes.json` whose newest entry starts at `d67df23f5df39e4056d76260946cafc43f952853` and ends at the dispatched commit, the `GITHUB_SHA` the run wrote into `to`. That sha is in the completion notes with the run id.
- [x] A crate whose `[lib] name` differs from its package's name is one row under its rustdoc name, accepted by `api-text`, `llms` and the membership check alike.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/llms/tests.rs` or `api_text`'s): the list read
  from a fixture `api.toml` plus `Cargo.toml`s; the membership check's
  three cases (a missing row, a `publish = false` crate, a row naming no
  package); a crate with a `[lib] name` of its own (the fixture's
  `shuyi-app` with `[lib] name = "shuyi_window"`, in `llms/tests.rs`)
  read, listed and found by its rustdoc name in all three, and
  `rustdoc_index::build`, run over a fake `Runner` with
  `target/doc/shuyi_window.json` in place, reading that file; the link check failing on an API link to a crate of no row.
- Snapshot: `xtask__llms__tests__llms-txt.snap` changes only where the
  list does.

## Completion notes

What was done:

- `crates/xtask/src/api_text.rs` now reads the list once for everyone:
  `site_rows` (the rows of `site/data/api.toml`), `engine_packages`
  (every `shuyi`/`shuyi-*` package under `crates/`, with its rustdoc
  name, description and `publish`), `rustdoc_name` (the `[lib] name`,
  else the package's name with `_` for `-`), `row_package` and
  `check_rows`, the membership check ported from `site/check-build.sh`
  in the shell's words. `site_crates` matches a row to its package by
  rustdoc name, then to `api::API_CRATES` by package name.
- `rustdoc_index::build` takes the library's rustdoc name and reads
  `target/doc/<lib>.json`; `api_text::run` passes the row's name.
- `crates/xtask/src/llms.rs`: `api_crates` builds the *API* section from
  `api.toml`'s rows, each with its package's `description`; `run` calls
  the membership check first, with and without `--full-only`; with no
  `api/` folder the link check holds each `api/<lib>/index.html` and
  `api/<lib>.txt` link to a crate of the list instead of skipping it, and
  any other link into `api/` is an error there.
- The loop is gone from `site/check-build.sh`; `api.toml`'s header, the
  `site` job's comment in `ci.yml` and `site/README.md` say where the
  check lives now.
- 3580 is still open, so nothing was added to a `main-red.yml`: its
  clause on this ticket now says it watches `Pages` itself.

The Pages run on the branch: run 49227487061, dispatched on
`t3955-pages-one-crate-list` at `cb4ea4ecb12b25ec46dc60f1ab31021017a69301`.
Its `build` job passed. Its `deploy` job was refused by the environment
as expected (`Branch "t3955-pages-one-crate-list" is not allowed to
deploy to github-pages due to environment protection rules.`). Its
`github-pages` artifact (id 16723879547) holds `changes/changes.json`
whose newest entry runs from `d67df23f5df39e4056d76260946cafc43f952853`
to `cb4ea4ecb12b25ec46dc60f1ab31021017a69301`: 115 commits, #841 first,
then every PR to #944 and this branch's commit. Its `llms.txt` links 18
crates' text and no `shuyi_guard`. After the merge, the first push to
`main` deploys, and its entry starts at the same commit.

Deviations:

- The test of the membership check in a scratch workspace is a unit
  test of `llms::run` over the llms fixture (a `publish = false`
  `shuyi-guard` with no row passes; without `publish = false` it fails
  with the shell's message, with and without `--full-only`; a stray row
  fails), plus `check_rows` over scratch workspaces in `api_text`'s
  tests. Not a run of the binary.
- The snapshot `xtask__llms__tests__llms-txt.snap` did not change: the
  fixture's `api.toml` lists the same three crates the walk found.
- Locally, the machine's commit memory was near its limit while other
  sessions built (Windows error 1455, rustc and clippy crashing on
  untouched crates); the xtask tests and clippy ran with `-j 2` and
  `-j 4`.

Book: none, the public API is unchanged (xtask only, which ships no API).
Skills: none, no schema, template, format or problem code changed (`cargo xtask docs-rules`: ok).
No break.
Guard: `a_published_crate_with_no_row_fails_and_an_unpublished_one_passes` and `an_api_link_to_a_crate_of_no_row_fails_without_the_api_folder` (llms tests), `every_published_package_has_a_row_by_its_rustdoc_name` (api_text tests): `cargo xtask llms`, which CI's `site` job runs on every PR, now fails a crate list that drifts from `api.toml` and an API link to a crate of no row, before the merge rather than in `pages.yml` on `main`.
Coordinated: 3796 (both edit `.github/workflows/ci.yml`, different jobs; either lands first); 3946 (both edit `site/README.md`, different rows; its `run-gates/reference/site.md` should name `cargo xtask llms` for the row check); 3822, 3795, 3792, 2181, 3823, 3794, 3791 told, no overlap.
Follow-ups: none
