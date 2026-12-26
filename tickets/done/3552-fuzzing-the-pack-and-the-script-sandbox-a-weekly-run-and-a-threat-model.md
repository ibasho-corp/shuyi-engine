---
id: "3552"
title: "Fuzzing the pack and the script sandbox, a weekly run that keeps the corpus, and a threat model for untrusted files"
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["2020"]
nick_input: none
completed: 2026-11-29
---

# 3552 — Fuzzing the pack and the script sandbox, a weekly run, and a threat model

## Context

2020 split at its size line (its *Size* paragraph): it built the fuzz
harness, the `formats` target, the pull request's job and the kept inputs
([ADR-0172](../../docs/adr/0172-fuzzing-in-ci-every-registered-format-the-pack-and-the-script-sandbox.md)),
and left the rest to this ticket, After MVP (`docs/decisions.md`,
2026-11-28: "if its session splits it, only the first part joins the
MVP").

What 2020 left:

- `shuyi_assets::fuzz` (`crates/assets/src/fuzz.rs`) has `fixtures()`,
  `registry()` and `formats()`; the registry holds `Packed<K>` for every
  kind `pack/tests.rs`'s `every_kind()` bakes, by its `baked!` list.
- `.github/workflows/fuzz.yml` runs a matrix over the targets, today
  `[formats]`, on pull requests only, 60 seconds, from the seeds alone
  (no cache). `changes.yml`'s `assets` output decides it.
- `docs/formats.md` has *Fuzzing*; ADR-0172 names this ticket for the
  `pack` and `script` targets, the weekly run and the threat model.

**The code exists.** 2020's pull request wrote all of it first, then moved
these parts out: its commit `a37e4176d7077927216cf92a96de6a13e02b52ce`
(on the PR's history; `git fetch origin
a37e4176d7077927216cf92a96de6a13e02b52ce` if it isn't local) holds the
pack driver and its tests, `pack::resum`, the script driver and its
tests, the replays, the kept inputs, the targets, the weekly steps and
the *Untrusted files* section. Restore each from there (`git show
a37e4176:<path>`), and check it against `main` as it is then.

**Why it matters:** a mod's pack and a mod's script are bytes the game
didn't ship; the property tests explore shapes written by hand, and
nothing feeds the sandbox random text. And without a weekly run, each run
starts from the seeds: coverage found one week is lost.

## Nick input

None.

## Scope

**In:**

- **The pack target.** In `crates/assets/src/fuzz.rs`:
  - `pub const STAMP: &str = "fuzz"`, a `BAKED` list of the kinds' names
    made by the `baked!` macro beside `register_baked`;
  - `fuzz::pack(input)`: `pack::info`, `Index::read`, `Raw::read` and
    `Pack::open` on `input` as it is; then `input` read as a plan
    (`planned`: the first byte modulo 4 files `f0`…`f2`, each a content
    byte, raw for 0 or baked as `BAKED[b % BAKED.len()]`, a length byte
    and its bytes, a byte missing being 0; then groups of three bytes,
    an offset (`u16` little endian) and a mask XORed into the body after
    the 24-byte header), written with `pack::write`, changed, the
    header's checksum made right again, and opened; each file of a pack
    that opens walked alone at its own path, twice, compared. Never
    `Pack::into_layer`;
  - in `crates/assets/src/pack.rs`: `HEADER` `pub(crate)`, and
    `pub(crate) fn resum(bytes: &mut [u8])` under `cfg(any(test, feature
    = "fuzz"))`, which `pack/tests.rs`'s `resummed` calls;
  - its unit tests: a few hand-written plans make packs that open before
    a change; a change at the body's last byte leaves `pack::info`
    reading and the file refused; each opened file goes through the walk
    twice; a baked `Table` reaches its kind's baked format;
  - `fuzz/fuzz_targets/pack.rs` and its `[[bin]]`; the job's matrix gets
    `pack`, seeded from its kept inputs;
  - `crates/assets/tests/fuzz-regressions/pack/`, starting with
    `header-only` (a pack header with nothing after it), replayed by
    `tests/it/fuzz.rs`'s `fuzz_pack_takes_every_kept_input`; the
    folder's README names both folders.
- **The script target.** `shuyi-script` gets a `fuzz` feature (`fuzz =
  []`, adding no dependency), a dev-dependency on itself with it, and
  `crates/script/src/fuzz.rs` (`#[doc(hidden)] pub mod fuzz`):
  - `fuzz::script(input)`: skipped unless UTF-8; compiled with
    `Runtime::new(Limits::new())` as `fuzz.rhai`, run on a small view of
    its own (an integer, a list, a map, text) read back as `Value`, and
    `main` called when `has_function("main")`; twice, on two runtimes,
    the results compared;
  - unit tests: one script per limit of `Limits` (each stops there), a
    script that doesn't compile, text that isn't UTF-8, the fixture
    scripts of `crates/script/tests/scripts/`;
  - `crates/script/tests/fuzz-regressions/` with its README, starting
    with `deep-expression` (deeper than `expression_depth`), replayed by
    `crates/script/tests/fuzz.rs`;
  - `fuzz/fuzz_targets/script.rs`, `shuyi-script` in `fuzz/Cargo.toml`
    (by path, with `fuzz`) and the lock; the matrix gets `script`, seeded
    from its kept inputs and every tracked `*.rhai`; `changes.yml`'s
    `assets` counts `crates/script/`;
  - `crates/xtask/src/api.rs`: `shuyi-script`'s features become
    `["fuzz"]`.
- **The weekly run.** `fuzz.yml` gains `schedule` (`0 6 * * 0`, Sunday,
  away from Monday's mutants) and `workflow_dispatch`; on those, 900
  seconds per target; the corpus restored from the newest cache
  (`actions/cache/restore`, a key per target with the run id, restored
  by its prefix) on every run, and on those runs only `cargo fuzz cmin`
  then `actions/cache/save` (pinned as `actions/cache` v6.1.0,
  `55cc8345863c7cc4c66a329aec7e433d2d1c52a9`). The weekly run differs
  from the pull request's only in its time, `cmin` and the saved cache.
- **The threat model**: `docs/formats.md`'s `## Untrusted files`, before
  *Fuzzing*, with its four lists (untrusted; promised for registered
  formats, the pack and the script sandbox; not promised; read but not
  fuzzed here, each with what tests it), as in commit `a37e4176`;
  *Fuzzing* says what `pack` and `script` run and how to replay a
  script's crash (`cargo test -p shuyi-script --test fuzz`); the docs
  map's formats row names *Untrusted files*.
- **Either order:** with 2005, 2849 and 1132 (parked): if `SECURITY.md`
  exists, link *Untrusted files* from it (2849's *What counts*); if not,
  the ticket that writes it adds the link.

**Estimated size:** about 600 lines (code 300, tests 200, docs 100).

**Out (do not do):**

- anything 2020 built; changing the `formats` target or the registry;
- changing `shuyi-script`'s `Limits` or its language;
- network messages (1140 adds its own target).

## Implementation steps

1. Read ADR-0172, ADR-0023, ADR-0093, `crates/assets/src/fuzz.rs`,
   `pack.rs`, `crates/script/src/lib.rs` and `limits.rs`, and
   `.github/workflows/fuzz.yml`.
2. Restore the pack driver, `pack::resum`, their tests, the target and
   the kept input from commit `a37e4176`; run the tests.
3. Restore the script driver, its feature, tests, replay, kept input and
   target; the `api.rs` line; regenerate `fuzz/Cargo.lock` from the
   root's (copy it, then `cargo tree --manifest-path fuzz/Cargo.toml`).
4. Add the weekly run's triggers and steps to `fuzz.yml`.
5. Write *Untrusted files*; settle the either-order clauses that name
   this ticket (1132, 2005, 2849).
6. Let the PR's jobs run; fix what they find as 2020's step 7 says.

## Acceptance criteria

- [x] `fuzz (pack)` and `fuzz (script)` ran on the PR for 60 seconds
      each and passed (links in the PR description).
- [x] `fuzz::script` gives a value or a `ScriptError`, the same twice,
      for a script that hits each of `Limits`' seven limits (unit tests).
- [x] Every file in `crates/assets/tests/fuzz-regressions/pack/` and
      `crates/script/tests/fuzz-regressions/` runs through its driver in
      `cargo test --workspace`, on stable.
- [x] `fuzz.yml` has the weekly `schedule` and `workflow_dispatch`; the
      weekly run differs from the PR run only in its time, `cmin` and
      the saved cache.
- [ ] ~~a `workflow_dispatch` run saved a corpus (link).~~ (not done:
      GitHub dispatches only a workflow the default branch has, so it
      runs after the merge: `gh workflow run fuzz.yml`)
- [x] `docs/formats.md` has *Untrusted files* with the four lists.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/assets/src/fuzz/tests.rs`): the plans above.
- Unit (`crates/script/src/fuzz.rs`): the scripts above.
- Integration: the replays of both new `fuzz-regressions/` folders.
- CI: `fuzz (pack)` and `fuzz (script)` on the PR; one
  `workflow_dispatch` run.

## Completion notes

**Done.** Restored from 2020's commit `a37e4176`, checked against `main`
at `873b44ff`:

- **The pack target.** `shuyi_assets::fuzz` gains `STAMP`, `BAKED` (made
  by the `baked!` macro), `planned`, `pack` and `pack_in`; `pack.rs`'s
  `HEADER` is `pub(crate)` and `resum` (test or `fuzz`) is what
  `pack/tests.rs`'s `resummed` calls. Four unit tests (the plans, the
  last byte changed, two walks per file, a baked `Table`), and one that
  `pack` takes nothing and a bare magic. `fuzz/fuzz_targets/pack.rs`,
  its `[[bin]]`, and `crates/assets/tests/fuzz-regressions/pack/header-only`,
  replayed by `fuzz_pack_takes_every_kept_input`.
- **The script target.** `shuyi-script`'s `fuzz` feature (no dependency),
  a dev-dependency on itself with it, `#[doc(hidden)] pub mod fuzz` with
  `fuzz::script` and four unit tests (each of the seven limits, text that
  doesn't compile or isn't UTF-8, the view and `main`, the fixture
  scripts); `crates/script/tests/fuzz-regressions/deep-expression`,
  replayed by `crates/script/tests/fuzz.rs`; the target, `fuzz/Cargo.toml`
  and its lock (the root's copied, then `cargo tree`); `changes.yml`'s
  `assets` counts `crates/script/`; `api.rs` lists `fuzz`.
- **The weekly run.** `fuzz.yml`: `schedule` (`0 6 * * 0`) and
  `workflow_dispatch`, 900 seconds off a pull request, the corpus
  restored by prefix on every run, `cmin` and `actions/cache/save`
  (v6.1.0) only off a pull request.
- **The threat model.** `docs/formats.md`'s `## Untrusted files` before
  `## Fuzzing`, its four lists re-checked against `main` (every path it
  names exists; 3079 and 1140 are open); *Fuzzing* lists the three
  targets, the weekly run, and the script's replay command; the docs
  map's formats and fuzz rows.
- **Either order:** `SECURITY.md` doesn't exist, so 1132, 2005 and 2849
  now say the ticket that writes it links *Untrusted files*.

**Deviations:**

- `fuzz::formats` keeps `main`'s `-> usize` (2020's PR added it after
  `a37e4176`), so the replay takes `fn(&[u8]) -> T`, and the tests that
  `main` added there (`the_driver_takes_nothing_at_all_through_every_format`,
  `a_map_reads_the_sample_terrains_and_no_other`) stay; `a37e4176`'s
  `the_drivers_take_the_kept_inputs_and_nothing_at_all` is
  `the_pack_driver_takes_nothing_at_all_and_a_bare_magic`.
- ADR-0170 in `a37e4176` is ADR-0172 on `main`; restored files say so,
  and the new ones name this ticket.
- `main`'s `docs.rs` metadata (2872) is kept: `shuyi-script`'s list is
  `["fuzz"]`, as its `API_CRATES` entry, and `api/tests.rs`'s
  `CONFIGURATIONS` says the same. **`shuyi-assets`' list gains `fuzz`
  too:** 2872 and 2020 crossed, and `main` fails
  `each_crates_docs_rs_list_is_its_entry` for it; this PR's `xtask`
  tests can't pass without the one line.
- The fuzz job also sets `ASAN_OPTIONS=detect_leaks=0`. `pack`'s first
  run on the PR fuzzed its 60 seconds clean, then AddressSanitizer's own
  check at exit reported the engine's deliberate leaks (66 bytes) as a
  crash, which libFuzzer's `-detect_leaks=0` doesn't cover.
- The weekly run's `cmin` step fails on cargo-fuzz's `Failed to minimize
  corpus` line: 0.13.2 prints it when libFuzzer fails, then exits 0
  (`project.rs`), which would have saved the corpus and skipped the crash
  upload (a review comment on the PR).
- For the mutants job: `fuzz::pack` returns how many files it walked and
  `fuzz::script` whether the text compiled (the targets drop both, as
  `formats`' does); `planned` drops its `body > 0` guard, which no input
  reaches (the index always holds the stamp); and tests cover a change
  that undoes itself and wraps round the body, and `resum` on a bare
  header and on fewer bytes.
- *Untrusted files* leaves out `a37e4176`'s sentence on the in-house
  sound crates: `main`'s give-up check (ADR-0068) refuses a doc naming
  them outside its footprint, and giving up would have to cut it.
- *Untrusted files* is a `##` section before `## Fuzzing`, as this
  ticket says, not `a37e4176`'s `###` *Fuzzing* under it.
- The `workflow_dispatch` run can only start once `fuzz.yml` with the
  trigger is on `main` (GitHub dispatches only workflows the default
  branch has): that criterion is met after the merge, by hand
  (`gh workflow run fuzz.yml`). No ticket: one command after merging.

Size: 707 counted lines (code 396, tests 175, docs 136).

Follow-ups: none

No break. `shuyi-script` gains a feature no game turns on, and both new
items sit in `#[doc(hidden)]` modules outside semver.

Book: none, the new items are the engine's own fuzz drivers, hidden from
the docs; no game uses them.

Skills: none, no schema, template, format or problem code changes; a
format still joins the fuzz registry as *Fuzzing* says.

Game: nothing to adopt, the game names no fuzz driver
(`gh search code --repo Zafnok/visions-of-shuyi 'shuyi-script'` finds
only docs and tickets).
