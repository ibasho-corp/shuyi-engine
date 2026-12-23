---
id: "4295"
title: "The website's build compiles the engine for the web once for the book's ten steps, through the script CI uses"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4295 — Pages compiles the engine once for the book's ten steps

## Context

From the audit of 2026-12-22 (three auditors found it apart).

`pages.yml:189-200` runs `cargo shuyi web --release` inside each of
`target/exercises/<step>/`. A release web build remaps the workspace's root
to the package's name (`crates/cli/src/web.rs:285-288`,
`crates/cli/src/export/paths.rs:27-43`), and those flags are part of every
unit's hash. Ten folders give ten sets of flags, so macroquad, `serde` and
every engine crate compile for wasm32 ten times, although the steps share
`CARGO_TARGET_DIR`.

3502 (done, ADR-0224) found this cause and cured it in CI only: `ci.yml`'s
`web-tutorial` job (`:813-855`) builds each step in one folder,
`target/web-tutorial/box-pusher`. It left `pages.yml` out of its scope, and
4207's Out keeps "What `pages.yml` builds, or when". So the loop exists in
a good form and a bad one, and the site is late by the difference after
each merge.

Numbers, all from CI's loop: no Pages run was timed. 3502 measured the
builds at 54 to 60 s for a leg's first step and 19 to 25 s for each later
one, and ADR-0224 about 50 s a step in ten folders. So ten steps cost about
10 × 50 = 500 s today and 60 + 9 × 22 = 258 s from one folder: about 4
minutes less a Pages run, an estimate. A warm Pages cache may already hold
the outside crates for all ten folders, which would shrink it.

Both loops also run `cargo update -p shuyi -p shuyi-cli -p shuyi-app` for
each step. The `tutorial` job runs the same locks `--locked`, so they are
current already.

`web-tutorial` pays one more thing: it builds the full xtask only to copy
folders (`exercises --copy`, up to 2.7 minutes in the audit's
`ci-times.txt`). `usage.txt` doesn't mark `exercises` `| engine`, so the
light build, `cargo xtask-process`, runs it.

## Nick input

None.

## Scope

**In:**
- One script, `site/build-step-web.sh <copy> <out>`, that builds one step's
  copy from the one folder and moves its page to `<out>`.
- `pages.yml` and `ci.yml`'s `web-tutorial` call it. CI keeps its legs, its
  boot after each step, its seconds a step, and its naming of a failed step
  while the others go on.
- `web-tutorial` runs `cargo xtask-process exercises --copy`.
- One measured try: the CI legs without LTO (step 5).
- ADR-0224's consequence that `pages.yml` builds in other folders, amended
  by a short new ADR.

**Out (do not do):**
- A shared command for the examples' loop: 4207 takes one of its copies
  away, and the rest differ in what they check.
- Another profile for what the site publishes.
- When Pages runs (4294 does it).

**Either order with 4270** (a job that needs no engine calls the light
xtask, held by `check-workflows`): if 4270 is done, take `web-tutorial`'s
row out of its rule's table; if not, nothing to do (4270 writes none).

**Either order with 4207:** if 4207 is done, its check of the build's
output for a missing `wasm-opt` stays round the script's call in
`pages.yml`, and CI's legs, which have no Binaryen, stay without it; if
not, nothing to do (4207 puts its check round the script's call).

## Implementation steps

1. Read the last three Pages runs' step times (`gh run view <id> --json
   jobs`) and write down *Build the project's steps*' seconds, and whether
   the rust-cache step restored a cache.
2. `site/build-step-web.sh`, its commands chained with `&&` or under `set
   -euo pipefail`: empty `target/web-tutorial/box-pusher`; copy the step's
   copy in fresh; `cargo clean -p box-pusher --release --target
   wasm32-unknown-unknown`; `cargo shuyi web --release`; move `dist/web` to
   `<out>`. Its header names the trap (2822, 2836: cargo takes one step's
   build for another's), which the fresh copy and the clean prevent. No
   `cargo update`.
3. `pages.yml` calls it for each `target/exercises/*/`, with its
   `NOTICES.txt` check as today.
4. `ci.yml`'s loop calls it and boots the page after it.
5. The measured try, in CI's legs only: `CARGO_PROFILE_RELEASE_LTO=off` and
   `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` in the step's `env`
   (`web.rs:279-291` passes the environment on). Compare seconds a step over
   two runs of one commit. Keep it, and go to one leg, only if a later step
   falls by 10 s or more and one leg stays under 10 minutes. It has a cost:
   ADR-0224 refused another profile because a fault seen only under LTO
   would then first show on the site, which boots nothing. Hello, Grid's
   packed export still boots a real release build in `web-render`. If it
   isn't kept, the numbers go in the notes.
6. The guard, the ADR, the `run-gates` skill's `reference/web-render.md`,
   `crates/cli/web/README.md` (*Checked in CI*) and `site/README.md`.

## Acceptance criteria

- [ ] In a Pages run's log, each step after the first compiles only
      `box-pusher` (the first run on `main` after the merge, or a dispatched
      one, its id in the notes).
- [ ] The notes give the step's seconds in Pages before and after. Target:
      half of step 1's number, or the notes say what held it.
- [ ] `pages.yml` fails when two of the ten published `.wasm` files have the
      same hash, naming both steps.
- [ ] **Guard:** a `check-workflows` rule fails a workflow that runs `cargo
      shuyi web` in a loop over `target/exercises/*/` and not through the
      script (a fixture of today's `pages.yml` loop fails).
- [ ] A step broken on a scratch commit still fails its CI leg by name, and
      the leg's other steps still boot.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`workflows`): the failing fixture, and one that calls the script.
- CI: `web-tutorial` on this PR, and the scratch commit above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
