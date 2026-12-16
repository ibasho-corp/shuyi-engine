---
id: "3963"
title: "xtask's process commands build without the engine's crates, and the hooks, the ticket commands, the adr-index bot and CI's `tickets` job run that light build"
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["3940"]
nick_input: none
completed: 2026-12-16
---

# 3963 — xtask's process commands build without the engine's crates, and the hooks, the ticket commands, the adr-index bot and CI's `tickets` job run that light build

## Context

Found by the retro of PRs #838–#941 (2026-12-14). Each fact below was
checked at `18d91cffd`.

**xtask builds the engine for its smallest command.** `crates/xtask` is
208 tracked files and 96,299 lines. Its `Cargo.toml` depends on
`shuyi-cli` (which depends on `shuyi-core`, `shuyi-assets`, `shuyi-ui`,
`shuyi-platform` and `shuyi-alloc-count`), on `shuyi-sound` and on
`shuyi-embed`. Their uses (`grep -rn 'shuyi_cli\|shuyi_sound\|shuyi_embed'
crates/xtask/src`) are about 25 lines in 14 files:

- `shuyi_cli::refs`: `ids.rs:39` (`next-id`) and `tickets/reserved.rs:18`
  (the ticket lint's reservation check). Nothing in `crates/cli` uses
  `refs` itself; its module doc (`crates/cli/src/refs.rs:17-18`) says it
  is the repository's tools' (`cargo xtask next-id`), not the contract's.
- The rest serve engine-side commands: `rust_lines` (`imports.rs`,
  `template_lines.rs`), `template` and `contract::new` (`template-lines`),
  `worktrees` (`seed-target`, `trim-targets`, `main.rs:440,960`, `trim.rs`),
  `notices` (`cli-notices`, `main.rs:1218`), `expect` (`script.rs:40`, the
  eval grader), `Project` and `cargo_command` (`tools_reuse.rs`),
  `shuyi_sound` (`sound_parity/decoders.rs`, `mixer.rs`), `shuyi_embed`
  (`tutorial_steps.rs:171`), and tests (`install_lines.rs:301`,
  `llms/tests.rs`).

So every run of the ticket lint, `roadmap`, `adrs`, `pr-size`, `pr-title`,
`mend-merges`, `check-merges`, `next-id` and the ticket commands first
builds the engine. Where that costs:

- **The adr-index bot** (`.github/workflows/adr-index.yml`), which nearly
  every merge starts (ADR-0200, *Consequences*: "each run builds `xtask`:
  a few runner minutes a merge"). Run 49216320100 (2026-12-14): *Build
  the generators* (`cargo build -p xtask`, line 101) took 1 min 27 s and
  compiled `shuyi-core`, `shuyi-assets`, `shuyi-cli`, `shuyi-ui`,
  `shuyi-platform` and `shuyi-sound`. The next step then spent 80 s
  (05:02:58 to 05:04:18) before printing `adrs: ok`, and `roadmap` took
  1.5 s after it. That looks like a second build: `cargo xtask` is
  `run -q --bin xtask` (`.cargo/config.toml`), whose note says `-p` and
  `--bin` unify features differently. Confirm it in step 1.
- **CI's `tickets` job**, required on every PR (105 s in
  `tools/ci-jobs.ron`). Of its xtask steps (`ci.yml:1946-2060`), only
  `template-lines` and `tutorial-steps --check` need the engine.
- **Every fresh worktree's first commit**: the post-commit hook runs
  `cargo xtask mend-merges` (`scripts/git-hooks/post-commit:19`), and
  Claude Code's hooks run `cargo xtask pr-size --hook` and `pr-title
  --hook` (`.claude/settings.json:16-79`).
- **Shuyi Crew's calls**: `shuyi-crew.ron:9-15` runs `cargo xtask tickets
  ready|footprint|conflicts|doubt` and `cargo xtask next-id`.

`gates --fast` is not one of them: it runs the engine lint
(`cargo run -p shuyi-cli -- lint`, `gates.rs:302-304`) and `check-imports`,
which need the engine anyway.

**Seven private git runners.** `fn git(dir, args) -> Result<String,
String>` is written in `conflict_report/replay.rs:54`, `docs_rules.rs:329`,
`gates.rs:1165`, `merges.rs:86`, `pr_size.rs:418`, `tickets.rs:1675` and
`tickets/peers.rs:661` (two more in tests: `crew/tests.rs:355`,
`ids/git_tests.rs:108`). They differ in trimming and in their error text.
19 files outside tests still call `Command::new("git")` themselves
(`grep -rln 'Command::new("git")' crates/xtask/src`).

**Five readers of "the files this branch changed", with different
rules:**

| Reader | Base | Renames | Untracked files |
| --- | --- | --- | --- |
| `api.rs:1314` | `--base` as given, else `git merge-base HEAD main` (the local `main`, `api.rs:725-736`) | one path | left out |
| `docs_rules.rs:357` | merge-base of `--base`, else `origin/main`, else `main` | both paths | included |
| `pr_size.rs:438` | the same | `-M`, counted once | included |
| `tickets.rs:1723` | `--base` as given; else merge-base with `origin/main`, else `main` | both paths | left out |
| `gates.rs` (`run`) | 3940's `pr_base` (the working tree against it) | both paths | included |

In CI, where `--base HEAD^1` is the base's tip and `HEAD` the PR's merge,
the base rules agree. Locally they don't: `cargo xtask api` and the
ticket lint read an explicit `--base origin/main` as the tip, so a
branch behind `main` counts `main`'s new commits as its own, and
`api`'s default reads the local `main`, which in a worktree is often
days old. The retro's report said `api.rs` "diffs against the base, not
the merge-base": true only for an explicit `--base`; its default is a
merge-base, with the local `main`.

**Two more copies:** the `Dependabot`/`Update` structs that read
`.github/dependabot.yml` are written twice (`pins.rs:266`,
`toolchain.rs:178`), and `ci.yml`'s jobs are parsed twice
(`ci_jobs.rs:112`, `ci_job_keys`; and the test-only `gates.rs:778`,
`ci_jobs`).

**Related tickets.**
- **From 3940 (done):** `crates/xtask/src/pr_base.rs` has `pr_base`, the
  one base a PR's working tree is counted from while a merge waits for
  its commit, and `head_base` for what the commit `HEAD` holds. This
  ticket's changed-files reader counts from them. Its guard,
  `pr_base::tests::no_merge_base_with_head_bypasses_pr_base`, fails on a
  `"merge-base"` call with `HEAD` outside an allowed list of calls by
  file and line: moving a call into `git.rs` moves its entry there.
- 3546 plans one git runner too, in `shuyi_cli::tools`. A light xtask
  can't reach `shuyi-cli`, so xtask's runner is xtask's own (clause
  below), and 3546's *Out* keeps the changed-files readers apart "on
  purpose": the table above is why one reader is wanted, with each
  caller taking the columns it needs.
- 3448 moves the ticket lint into a light `shuyi-process` crate, with
  git behind a trait, and leaves `next-id` and the reservation check in
  xtask (clause below). 3449 then moves `pr-size`.

## Nick input

None.

## Scope

**In:**
- **A light build of xtask.** A cargo feature `engine`, on by default,
  turns on `shuyi-cli`, `shuyi-sound` and `shuyi-embed` (each made
  `optional = true`). Without it xtask builds every command that needs
  none of them. With it, it is today's xtask. The engine commands are
  those whose modules use the three crates: `check-imports`,
  `template-lines`, `tutorial-steps`, `seed-target`, `trim-targets`,
  `cli-notices`, `tools-reuse`, `eval-grade`, `eval-reference`, `gates`
  (it starts `trim-targets` after a passing run) and every `sound-parity`
  subcommand but `give-up`. Any other command a light build can't
  compile joins the list, and the completion notes name it.
- **`refs` moves into xtask**: `crates/cli/src/refs.rs` and
  `crates/cli/src/refs/tests.rs` become `crates/xtask/src/refs.rs` and
  its tests, with `git mv` so the diff stays a rename. `shuyi_cli::refs`
  goes from `shuyi-cli`'s public API: a `Breaking:` line. The game names
  it nowhere in code: `gh search code --repo ibasho-corp/visions-of-shuyi
  'shuyi_cli::refs'` finds only game#1423's text and its
  `docs/engine/pins.md` (the game pins `670e4f93`). game#1423 lists
  `shuyi_cli::refs` as one way its `next-id` could reserve numbers; the
  `Breaking:` line names `shuyi-process` (if 3448 is done) or
  `crates/xtask/src/refs.rs` as where it went (3448 points a game at
  Shuyi Crew's `id` for reservations).
- **An alias for the light build**, `xtask-process = "run -q --bin xtask
  --no-default-features --"` in `.cargo/config.toml`, with a note like
  the `xtask` alias's. A light build refuses an engine command with exit
  2 and one line: ``this command needs the engine: run `cargo xtask
  <command>` ``.
- **The callers that need nothing of the engine use it:**
  - `adr-index.yml`: the build step builds what the next step runs (no
    second build), light.
  - CI's `tickets` job: every xtask step light. `template-lines --check`
    and `tutorial-steps --check` move to the `checks` job (it builds the
    engine and runs on the `code` output, which covers `templates/*`,
    `site/tutorial/*` and `site/tutorial-steps/*`;
    `.github/workflows/changes.yml`'s pattern gains
    `tools/line-budget.ron`, which `template-lines` reads and `code`
    doesn't cover). The `tickets` row of `tools/ci-jobs.ron` gets the
    new measured time.
  - `scripts/git-hooks/post-commit` (`mend-merges`), the pre-push
    hook's `check-merges` and `pr-title --note` (not its `gates --fast`),
    `.claude/settings.json`'s `pr-size --hook` and `pr-title --hook`,
    and `shuyi-crew.ron`'s ticket commands and `new_id`. The profile is
    the engine's own file and the commands' answers don't change, so
    this is no `Ticket commands:` break (`docs/ticket-commands.md`);
    CI's `crew` job, which runs the profile, shows it still works.
  - A fresh clone builds the light xtask on its first hook, as it builds
    `cargo xtask` today.
- **`usage.txt` says which commands need the engine**: an entry's
  header gains `| engine` (`== template-lines | ci | engine`), `usage.rs`
  reads it, and `cargo xtask help` shows it.
- **One git runner**, `crates/xtask/src/git.rs`: `git(dir, args) ->
  Result<String, String>` (stdout untrimmed; the error
  `` `git <args>` failed: <stderr> ``), and `git_on(runner, dir, args)`
  over `api::Runner` for the callers whose tests fake git (`peers.rs`,
  `api.rs`). The seven copies go; a caller that trims trims at the call.
  The `Command::new("git")` calls go through it too, except a call that
  needs what it can't give (an exit code that isn't failure, as
  `replay.rs`'s `git_status`; stdin; an environment), which stays on an
  allowed list with its reason.
- **One list of the files a branch changed**, in `git.rs`:
  `changed(repo, base, head: Option<&str>) -> Result<Vec<Changed>,
  String>`, `Changed { path, old_path: Option<String>, added: usize,
  removed: usize }`, from one `git diff --numstat -z -M <from> [head]`,
  plus the untracked files when `head` is `None` (their lines counted as
  `pr_size::untracked_lines` does). `<from>` is 3940's `pr_base` for the
  working tree and `git merge-base <base> <head>` for a committed head.
  The base when none is given is one function's: `origin/main`, else
  `main`. An explicit `--base` is a merge-base too, always: on CI's
  merge commit `merge-base HEAD^1 HEAD` is `HEAD^1`, so CI reads the same
  files. `pr_size`, `docs_rules`, `tickets`, `api` (its book and skills
  rules) and `gates::run` read it, each taking what it needs (pr-size
  the counts; the rest both paths of a rename).
- **One `Dependabot` reader** (`pins.rs`'s, `pub(crate)`) used by
  `toolchain.rs`, and **one reader of `ci.yml`'s jobs**
  (`ci_jobs::ci_job_keys`, or a sibling returning each job's value) used
  by `gates.rs`'s test helper.
- **Either order with 3448:** `refs` goes to `crates/xtask/src/refs.rs`
  either way (3448 leaves `next-id` and `tickets/reserved.rs` in xtask).
  If 3448 is done, the lint and its git trait live in `shuyi-process`,
  which the light build depends on: put the one git runner and `changed`
  there beside them, and xtask calls them; if not, they go in
  `crates/xtask/src/git.rs`, and 3448 moves them with the lint.
- **Either order with 3973:** 3973 keeps `refs` for its mirror, and its
  follow-up deletes it. If that follow-up is done, nothing calls `refs`
  any more and it is gone, so there is nothing to move: drop this step
  and its `Breaking:` line; if not, move `refs` to
  `crates/xtask/src/refs.rs` as above, and the follow-up deletes it
  there.
- **Either order with 3546:** 3546 routes only `crates/cli`'s copies
  through `shuyi_cli::tools`, in either order, and gives xtask its own
  `gh.rs` over `api::Runner`; make xtask's `git.rs` here either way.
- **Either order with 3971:** if 3971 is done, xtask depends on
  `shuyi-guard` for `pr-title` (a light command): keep that edge outside
  the `engine` feature, and let the light build's `cargo tree` check
  allow the crates of `layers::TOOLS` (`crates/xtask/src/layers.rs:318`;
  `shuyi-guard` needs `serde_json` alone); if not, make the check allow
  them anyway, and 3971 adds the edge outside the feature. An xtask edge
  needs no `tools/layers.ron` line (`check-layers` refuses an xtask
  entry).
- **Either order with 3964:** if 3964 is done, xtask's sound lines
  (`shuyi-sound` in `Cargo.toml`, the `sound-parity` arm of `main.rs`,
  its `usage.txt` entries) are fenced: keep the fences round what moves
  here (the `engine` feature's `dep:shuyi-sound` too); if not, update
  `tools/sound-parity/footprint.ron`'s quotes of those lines, and run
  the whole `cargo test -p xtask`, not a filtered one.
- An ADR (the `write-adr` skill): xtask's light build, the alias, which
  callers use it, and the rule that a command needing the engine says so
  in `usage.txt`. ADR-0200's *Consequences* line about the bot's build
  is amended to point at it.
- **Behaviour:** `cargo xtask api` and the ticket lint read an explicit
  `--base` as a merge-base, and `api`'s default base is `origin/main`'s
  merge-base, not the local `main`'s. Run locally, the ticket lint and
  `api` now see untracked files. No game runs these.

**Out (do not do):**
- Moving the lint into a crate of its own: 3448.
  `pr-size` and the gates runner: 3449.
- `crates/cli`'s own git, gh and process runners: 3546.
- Making `gates --fast` light: it runs the engine lint and
  `check-imports`, which build the engine anyway (4203 moves them to a
  light crate after this ticket; 4208 does `seed-target` and
  `trim-targets`).
- Changing what any command checks or prints, beyond the refusal line
  and the *Behaviour* above.
- The `gh` runners (3546 lists them): they stay as they are unless a
  light command can't build with one.

**Estimated size:** about 1,400 lines (code 800, tests 400, docs 200).

**Split:** past 900 lines, split off the one git runner, `changed`, the
`Dependabot` and `ci.yml` readers (steps 7–10) into a new ticket. Keep
the light build and its callers here.

## Implementation steps

1. **Measure first.** On a clean `target/` (a scratch `CARGO_TARGET_DIR`),
   time `cargo build --bin xtask` and count its units (`--timings`, or
   the `Compiling` lines). Run `cargo build -p xtask` then
   `cargo run --bin xtask -- adrs --check` (no `-q`) and note whether the
   second compiles again, which explains run 49216320100's 80 s.
2. `git mv` `crates/cli/src/refs.rs` and `crates/cli/src/refs/` into
   `crates/xtask/src/`; drop `pub mod refs;` and its line in the module
   doc (`crates/cli/src/lib.rs:32-33,78`); point `ids.rs` and
   `tickets/reserved.rs` at `crate::refs`.
3. In `crates/xtask/Cargo.toml`: `[features] default = ["engine"]`,
   `engine = ["dep:shuyi-cli", "dep:shuyi-sound", "dep:shuyi-embed"]`,
   the three dependencies optional. Put `#[cfg(feature = "engine")]` on
   the engine modules' `mod` lines and on their arms in `main.rs`'s
   dispatch; under `not(feature = "engine")` the arms print the refusal.
   `sound_parity`: only `give_up` builds light. Build with
   `cargo build --bin xtask --no-default-features` until it passes, and
   add each module it forces to the engine list.
4. The `| engine` mark in `usage.txt` and `usage.rs`. A test reads every
   entry and checks that a light build refuses exactly the marked ones
   (a `#[cfg(not(feature = "engine"))]` test calling the dispatch), and a
   default-features test checks none is refused.
5. Add the `xtask-process` alias. Check that switching between
   `cargo xtask` and `cargo xtask-process` in one worktree doesn't build
   xtask again each time (both builds are kept under `target/debug/deps`);
   if it does, give the alias its own `--target-dir target/process`.
6. Move the callers (*Scope*): `adr-index.yml`, the `tickets` job and
   `checks`, `changes.yml`, the hooks, `.claude/settings.json`,
   `shuyi-crew.ron`. Run `cargo xtask check-workflows` and
   `cargo xtask ci-jobs --check`.
7. `crates/xtask/src/git.rs` with `git` and `git_on`. Replace the seven
   copies, then the `Command::new("git")` calls, keeping each caller's
   error wording where a test reads it.
8. `changed` in `git.rs`, counting from 3940's `pr_base`; move the five
   readers onto it and delete their own, and `docs_rules::base_of`,
   `pr_size::base_of`, `tickets::base_rev` and `api::base_revision`'s
   default onto one `default_base`.
9. One `Dependabot` reader; `gates.rs`'s test helper on `ci_jobs`'
   reader.
10. The guard test in `git.rs`'s tests: it scans `crates/xtask/src`
    (tests included) and fails a `fn git(` outside `git.rs`, and a
    `Command::new("git")` outside `git.rs` and the allowed list, each
    entry a file, the line's trimmed text and a reason; a planted line in
    a string shows the scan catches it.
11. The ADR, ADR-0200's line, `usage.txt`, and wherever `AGENTS.md`,
    `run-gates` or `work-ticket` name the hooks' commands (grep
    `cargo xtask pr-size --hook`, `mend-merges`).

## Acceptance criteria

- [x] `cargo build --bin xtask --no-default-features --locked` compiles
      no engine crate: `cargo tree -p xtask --no-default-features -e
      normal` lists no `shuyi-*` crate but those of `layers::TOOLS`.
- [x] CI's `tickets` job builds xtask only that way, so a light command
      that starts to need an engine crate fails there (the guard).
- [x] `adr-index.yml` builds with the same command and features its
      next step runs, so it builds once; the completion notes give that
      build's cold time, measured locally as in step 1, beside run
      49216320100's 1 min 27 s plus 80 s. (The first bot run after the
      merge is not a box: it can't be read before the merge.)
- [x] The completion notes give the cold build of the light and the full
      xtask (time and units), measured as in step 1.
- [x] A light build refuses each `| engine` command with the one line,
      and runs every other; a test holds both.
- [ ] ~~`grep -rn 'fn git(' crates/xtask/src` finds one definition, in
      `git.rs`, and the guard test fails a planted copy.~~ (not done: moved to 4213)
- [ ] ~~`pr-size`, `docs-rules`, the ticket lint, `api`'s book and skills
      rules and `gates --fast` read the same files on one branch, through
      `changed` (a test on a scratch repository: a rename, an untracked
      file, and a branch behind `main` given `--base main`).~~ (not done: moved to 4213)
- [ ] ~~`grep -rn 'struct Dependabot' crates/xtask/src` finds one.~~ (not done: moved to 4213)
- [x] The completion notes have the `Breaking:` line for
      `shuyi_cli::refs`. The `Behaviour:` line for the base rules moved
      to 4213 with them.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally, for xtask with and without `--no-default-features`.

## Tests required

- Unit: `git` and `git_on` (a failing command's error text); `changed`
  on a scratch repository (both paths of a rename with their counts,
  untracked files only for the working tree, an explicit base behind
  `HEAD`'s merge-base); the usage marks against the dispatch.
- The guard test over `crates/xtask/src` and its planted line.
- The existing tests of `pr_size`, `docs_rules`, `tickets`, `api`,
  `gates`, `ids`, `refs`, `pins` and `toolchain` are the regression
  suite, in both builds.

## Completion notes

**Split at the ticket's `**Split:**` line.** With the ADR and docs, the
light build and its callers came to about 1,100 counted lines, past the
900 the line names, so steps 7–10 (the one git runner, `changed`, the
`Dependabot` and `ci.yml` readers, the guard) moved to **4213**,
unwritten: none of their code had been started. The title says only
what shipped. 3448's and 3546's clauses about the git runner now name
4213.

**What was done** (ADR-0236):
- `crates/xtask/Cargo.toml`: a default `engine` feature over
  `shuyi-cli`, `shuyi-sound` and `shuyi-embed`, each optional.
- `refs` moved from `shuyi-cli` to `crates/xtask/src/refs.rs` (and its
  tests), by `git mv`; ADR-0187's `Governs:` line follows it.
- `main.rs`'s dispatch is a table: `command` (the light commands, then
  `engine_command`, compiled with the feature) and `check`, the checks
  that take no arguments. A light build refuses an engine command,
  whatever its arguments but `--help`, with exit 2 and ``this command
  needs the engine: run `cargo xtask <command>` ``.
- `usage.txt` marks each engine command `| engine`; `usage.rs` reads it,
  `cargo xtask help` prints `(engine)` after it. Tests:
  `the_build_refuses_exactly_the_marked_commands_and_runs_every_other`
  (both builds), `help_marks_the_engine_commands`,
  `the_light_build_depends_on_no_engine_crate` (`cargo tree` on the
  light build's features: no path package but xtask and
  `layers::TOOLS`'), and the CLI tests in both builds.
- The alias `cargo xtask-process` (`.cargo/config.toml`), and its
  callers: the adr-index bot (one build, with the alias's own command),
  every xtask step of CI's `tickets` job and `pr-body.yml`, the
  post-commit and pre-push hooks (`mend-merges`, `check-merges`,
  `pr-title --note`), Claude Code's `pr-size --hook` and `pr-title
  --hook`, and `shuyi-crew.ron`'s ticket commands, `new_id` and
  `decisions`.
- The engine steps of the `tickets` job moved to `checks`:
  `template-lines --check`, `tutorial-steps --check`, `sound-parity
  budget --base HEAD^1` (its checkout now fetches 2 commits) and the
  full `check-context`. `gates.rs`'s `tutorial steps` and `sound
  budget` gates are `checks`' now, `CODE`-filtered, as CI is.
- The sound give-up footprint quotes the lines that changed (3964 is
  open), and the whole `cargo test -p xtask` ran in both builds.

**Measured** (step 1, a cold scratch `CARGO_TARGET_DIR`, Nick's
machine, 24 cores):
- full `cargo build --bin xtask`: 142 units, 135 s;
- light `cargo build --bin xtask --no-default-features`: 67 units,
  105 s. Most of it is xtask itself (about 96,000 lines);
- `cargo build -p xtask` (138 units, 99 s) then `cargo run --bin xtask
  -- adrs --check`: the second compiled 56 units again, which explains
  run 49216320100's 80 s after its 1 min 27 s build. The bot now builds
  once, light: 67 units, 105 s cold locally, against that run's 1 min
  27 s plus 80 s on a runner.

**Deviations:**
- **More engine commands than the ticket listed** (its own rule: "any
  other command a light build can't compile joins the list"):
  `skill-examples`, `compile-times` and every `eval-*` (they use
  `script`, which re-exports `shuyi_cli::expect`), `update-locks` (it
  runs `tutorial-steps --locks`), and `sound-parity budget` (the budget's
  types live in the modules that read `shuyi-sound`). `sound-parity` in
  the light build is `sound_parity/light.rs`, `give-up` alone.
- **`check-context` is light, but for a new game's rows**, which `shuyi
  new`'s plan makes: the light build prints a row saying `cargo xtask
  check-context` counts them, and `checks` runs that. Moving the whole
  check to `checks` would have lost its other rows on a docs-only PR
  (`AGENTS.md` and `.claude/skills/` are docs paths). The `tickets` job
  ran two more engine commands than the ticket counted
  (`check-context`, `sound-parity budget`).
- **`gates` is marked but built light:** its table (`GATES`) is read by
  `pr-body` and `check-context`, so the runner compiles in both builds
  and only its trim is gated; the light build refuses `gates` by its
  mark before it runs.
- **The alias builds in `target/process`** (the ticket's step 5
  fallback, for another reason than a rebuild): switching between the
  two builds in `target/` built nothing again, but each switch replaced
  `target/debug/xtask.exe`, which Windows refuses while the other runs,
  and the post-checkout hook seeds from the main checkout's copy, which
  must be the full build. CI's `tickets` job and `pr-body.yml` cache
  `target/process`. The seed and the trim don't reach it yet: 4214.
- **`changes.yml` is unchanged:** `scripts/ci-changes.sh` already counts
  `tools/line-budget.ron` as code (any path outside `*.md`, `docs/`,
  `tickets/`, `.claude/` and the site), so the ticket's claim that
  `code` didn't cover it was wrong.
- `tools/ci-jobs.ron`'s `tickets` row keeps its 105 s: the light job's
  time is read from CI runs (`cargo xtask ci-jobs --measure`), and this
  PR had none when the notes were written. The next `--measure` after
  the merge picks it up.
- `pr-body.yml` moved to the light build too: it shares the `tickets`
  job's cache.

Breaking: shuyi-cli: `shuyi_cli::refs`: removed; it was the repository's
tools' (`cargo xtask next-id`), now `crates/xtask/src/refs.rs`, never
shipped again. A game that reserves numbers runs Shuyi Crew's `id`
(3973) or keeps its own copy.

```migration
since: 0.1.0
what: shuyi_cli::refs, the repository's compare-and-swap refs, leaves shuyi-cli.
old: shuyi_cli::refs
new: none; Shuyi Crew's `id` reserves numbers (3973), or a copy of crates/xtask/src/refs.rs
before: |
  let created = shuyi_cli::refs::create(root, "refs/shuyi/ids/ticket/1500", owner);
after: |
  // Run `shuyi-crew id` (3973), or keep a copy of the engine's xtask's refs.rs.
find: ["shuyi_cli::refs"]
```

Game: nothing to adopt, the game names `shuyi_cli::refs` in no code: `gh
search code --repo ibasho-corp/visions-of-shuyi 'shuyi_cli::refs'`
(2026-12-16) finds game#1423's text (it lists `refs` as one way its
`next-id` could reserve numbers) and `docs/engine/pins.md`; the game
pins `4122957e`.

Book: none, `shuyi_cli::refs` was the repository's tools', which no
Learn page teaches.

Skills: none, no schema, template, format or problem code changed.

Coordinated: told 3292, 3999, 3905, 3842, 3998, 2197 and 4009
(`tickets peers`) of the files.
Coordinated: 3905 (#1008 lands first; this PR merges after it, in
`ci.yml` and the run-gates skill's `reference/tickets.md`; `ci_jobs.rs`
keeps 3905's concurrency check in `--check`, untouched here)
Coordinated: 3999 (each changes its own quotes of
`tools/sound-parity/footprint.ron`; whichever lands second merges)
Coordinated: 4009 (each changes its own quotes of
`tools/sound-parity/footprint.ron`, 4009 the `tools/flaky.ron` block;
whichever lands second merges)

CI: run 49744629360's sound gate failed on macOS's
`slowdown:decode_ogg_ms` (a ratio of 1.440, spread 0.379), a cell whose
code this PR doesn't change. Its second sighting (the first: calibration
run 49663325364, run 2) gets 4218 and a `tools/flaky.ron` entry; the
macOS recording job was re-run by hand once, as the gate's message says.

Follow-ups: 4213, 4214, 4218
