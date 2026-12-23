---
id: "3319"
title: "The bench job compares each frame's instructions with main's and fails a rise past a margin unless the PR says why"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3319 — The bench job compares each frame's instructions with main's

## Context

Found by the retro of 2026-11-17 (PRs #379–#484), its problem 3, which
three reviewers reached on their own. #476 (3218) made every text fill
parse a message. The game measured +80k instructions a frame (+4%) on
its Playdate target, and its cursor sweep went over budget (2,050,631
against 2,000,000; game PR #732). The engine's CI passed it: the fix is
3219.

What CI does today:

- The `bench` job (`.github/workflows/ci.yml`, the job `bench`; ticket
  3008, ADR-0081) runs `cargo shuyi bench` on Hello, Grid under
  Valgrind's Callgrind. It fails a frame over a target's
  `frame_instructions` budget, a heap peak or a package over budget,
  and a frame whose count differs between two runs in the same job. It
  never compares with `main`. So a rise that stays under the budget
  passes, however large.
- It runs on `pull_request` and on `push` to `main`, when
  `needs.changes.outputs.code` is true. It uploads `bench-report.json`
  and `.md` as the artifact `bench-report`, kept 7 days. On a push to
  `main`, `code` is always true and no run is cancelled (3905, done), so
  every pushed commit of `main` gets a bench. A report is missing only
  while that run is unfinished, when `bench`, or `export-web` or
  `export-linux`, which it needs, failed, or when the artifact expired.
- `bench-report.json` (`crates/cli/src/bench/report.rs`, `Report`,
  `deny_unknown_fields`) holds `runs`: one per scenario and set of
  targets (`scenario`, `on`, `one_bit`), each with `instructions` (a
  `Spread`: `most`, `frame`, `p99`, `mean`) and every measured frame's
  `instructions`.
- Instructions are counted, not timed (`crates/cli/src/bench.rs`:
  "the numbers are proxies that come out the same on every run"), and
  CI checks that two runs on one runner agree exactly. Whether two
  different runners agree is not checked anywhere: code that picks its
  path by the CPU's features at run time (`memchr`, `hashbrown`'s
  SIMD) can count differently on another CPU model.
- Hello, Grid fills two texts a frame on its stage (`stage.turn` and
  its help, `examples/hello-grid/src/screens/stage.rs`) and its menus'
  rows through `Ctx::label` (`crates/ui/src/widgets/menu/glyph.rs`). A
  game fills many more, so a cost per fill shows much smaller in Hello,
  Grid than in the game.

No open ticket plans this: `grep -rn "bench-report\|Perf:" tickets/open`
finds none; 3020 (parked) gates emulator counts against budgets, not
against `main`.

A ticket of the export-targets block: it guards the targets' budgets
(ADR-0008 §6).

Amended 2026-12-22 (audit): the comparison is a command over two reports,
an older baseline only warns (but past docs-only commits it counts as the
tip's own), and the text scenario is added only if the options menu's
doesn't show 3218's rise.

## Nick input

None.

## Scope

**In:**
- **`shuyi bench --compare <old.json> <new.json>`** (`crates/cli`): it
  reads two `bench-report.json` files and plays nothing, so it also
  compares reports made by two older revisions. It matches each run with
  the old report's run of the same `scenario`, `on` and `one_bit`, and
  writes `bench-compare.json` and `.md` into `--out`:
  - a table with a `Change` column: each scenario's `most` and `mean`
    against the old ones, in instructions and per cent;
  - `rises`: each scenario and targets whose `most` or `mean` rose past
    the margin, with both numbers;
  - a table of every frame that changed by more than the margin, for
    reading.

  A scenario only in the new report is "new", one only in the old is
  "gone". A rise doesn't change the exit code. An old report that doesn't
  read (another format) is a warning, not an error. `bench-report.json`
  doesn't change. A game's CI can use the command the same way.
- **The margin: a rise of more than 1% and more than 2,000
  instructions,** on `most` (the number the budget gates) or `mean`.
  Why 1%: counts are deterministic on one runner, so the margin only
  has to absorb what differs between runners (step 1 measures it). 1%
  of the Playdate's 2,000,000 budget is 20,000 instructions, a quarter
  of what 3218 cost the game. The 2,000 floor keeps a cheap scenario's
  small frames from failing on a few hundred instructions. The gate is
  on `most` and `mean`, not on each frame: a change that moves an
  animation by a frame shifts per-frame counts without costing more.
  **If step 1 finds runners differ** by more than 0.25% on any
  scenario, the margin is 4 times the largest difference measured,
  written in the job's comment and the completion notes. If that is
  over 2%, the comparison lands warn-only, and the completion notes
  name a new ticket that makes the counts agree across runners (the
  bench profile built for one CPU level, say).
- **The baseline:** on a push to `main`, the `bench` job uploads
  `bench-baseline` (run 1's `bench-report.json`, and `bench-env.txt`
  with `valgrind --version`, `rustc -V` and the CPU model from
  `/proc/cpuinfo`), kept 90 days. On a pull request it downloads the
  `bench-baseline` of the CI run on `main` whose `head_sha` is the
  base's tip (`HEAD^1`, as in `changes.yml`) through `gh api`, the
  artifact found by id, not `gh run download` (which can return an
  earlier attempt's after a re-run). The job gets `actions: read`.
  An artifact, not a cache: the rust-caches fill the repository's
  10 GB and evict others, and a pull request's run never writes to
  `main`'s artifacts, a fork's included, so the baseline is only ever
  `main`'s.
- **Past docs-only commits:** a docs-only push to `main` may run no
  `bench` (4260 makes it skip the code jobs), so the bot's `Indexes:
  refresh` commit, often a pull request's base tip, uploads no
  `bench-baseline`. While the difference between the base's tip and a
  first parent is docs-only by `ci_classify`, that parent's baseline
  counts as the tip's own: it gates, and doesn't only warn.
- **An older baseline only warns:** when the base's tip has none by that
  rule, the job takes the newest of the base's first parents (at most 50
  back) that has one, compares, and warns instead of failing, naming that commit: a rise
  may be another PR's. With none, or when `bench-env.txt` names another
  Valgrind or `rustc`, it warns and passes.
- **The `Perf:` line:** the job fails when `rises` isn't empty (leaving
  out a scenario whose `.bench.ron` the PR changes, which the summary
  lists as "changed, not compared"), unless
  the PR's body has a line `Perf: <scenario>: <why>` for each risen
  scenario (`Perf: cursor-sweep: +1.8% on playdate, the fade's new
  palette step`). The body is read as it is now (`gh api
  repos/$REPO/pulls/$PR --jq .body`, as `scripts/pr-title.sh` reads the
  title), so a re-run after an edit reads the new one; the event's body
  is the fallback. Each accepted rise and its line go in the job
  summary. On a push to `main` nothing is compared.
- **A scenario that shows a dearer text fill.** Hello, Grid's
  `options-menu.bench.ron` already opens the options menu, waits and
  walks its rows. Step 7 tries it on 3218's commits first. Only if
  neither its `most` nor its `mean` passes the margin there does Hello,
  Grid gain `examples/hello-grid/bench/text-fills.bench.ron`: the same
  menu held still for 20 measured frames, its labels and its help filled
  every frame, gated against the budgets like the others.
- **Docs:** the `run-gates` skill's *The performance budgets* section
  (what the comparison does, and the `Perf:` line); the `work-ticket`
  skill's PR body section: a `Perf:` line for each risen scenario, and
  a `Behaviour:` line in the ticket's notes for a rise a game will see
  (its frames cost more), which the changelog already lists;
  `docs/targets/README.md`'s `shuyi bench` section (`--compare`).
  Then `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
- **An ADR** (the `write-adr` skill) amending ADR-0081: the bench is
  compared with `main`, the margin and why, the artifact over a cache,
  and the `Perf:` line.
- **For the game:** nothing changes; `--compare` is new and optional.
  No public Rust API changes (`shuyi-cli`'s bench types are
  `pub(crate)`).
- **Either order with 3342:** if 3342 is done, compare each run's
  `start_instructions` with the baseline's too, with the same margin,
  listed in `rises` as `<scenario> (start)` (a run without a start
  count on either side is not compared); if not, nothing to do (3342
  adds it to this comparison).

**Either order with 3375:** if 3375 is done, compare the toy's kit
reports (`crates/cli/toy/dist/bench/kits/<name>/bench-report.json`) with
`main`'s too, as Hello, Grid's is; if not, nothing to do (3375 compares
them when it lands).

**Out (do not do):**
- Wall time: never a gate (ADR-0081).
- The web program's size: 3396 holds Hello, Grid's `.wasm` to a cap in
  `tools/web-size.ron`. The heap's peak against `main` stays a follow-up
  if a rise in it slips through; the budgets gate it today. The start's
  instructions are the clause with 3342 (above).
- Drift: many rises each under the margin. The budgets still gate the
  sum; comparing with a release's numbers is another ticket's.
- The game's own bench and its CI: the game's.
- Fixing 3218's cost: 3219 (done) did it. Emulator counts against
  budgets: 3020 (parked).
- Making counts agree across runners: a follow-up only if step 1 finds
  they don't (see the margin above).
- Skipping the job's second run when the first one's counts equal
  `main`'s. The second run is ADR-0081's check that one runner agrees
  with itself, and step 1 must first show that runners agree.

**Estimated size:** about 1,150 lines (code 380, tests 400, CI 100,
docs and the ADR 270; estimated).

**Split:** past 1,000 lines, split off the older baseline (step 5) into
a new ticket, but keep the walk past docs-only commits. Without the rest,
a PR whose base has no baseline by that walk warns and passes.

## Implementation steps

1. **Measure the runners.** Run the `bench` job on `main` five times
   (re-runs land on different machines; print `/proc/cpuinfo`'s model
   in the summary) and compare every frame's count across them. Write
   the largest difference per scenario in the PR and settle the margin.
2. Read `crates/cli/src/bench.rs`, `bench/report.rs` and
   `bench/tests.rs`, and the `bench` job.
3. `--compare`: read both reports; match runs by `scenario`, `on` and
   `one_bit`; compute the changes and `rises`; write the JSON, the
   `Change` column and the per-frame table.
4. CI: upload `bench-baseline` on a push to `main`; on a pull request,
   find and download the base's tip's baseline, run `cargo shuyi bench
   --compare` on it and run 1's report, and check `rises` against the PR
   body's `Perf:` lines.
5. The older baseline: the walk back (past docs-only commits first), the
   warn-only mode, the env check. The job's checkout needs the history the
   walk reads.
6. The skills, the targets doc, the ADR; sync the skill loaders.
7. Show the gate would have caught 3218. Check out `c345aab4^` (before
   #476) and `c345aab4` (#476), and copy today's
   `options-menu.bench.ron` into both if they lack it. Bench each with
   its own CLI on one Linux machine with Valgrind (a scratch branch's CI
   run will do). Compare the two reports with the new `--compare`. If
   the old reports or the scenario don't read there, convert them by hand
   and say how. If `options-menu` doesn't rise past the margin, add
   `text-fills.bench.ron`, copy it to both and do it again. Put the table
   in the PR.
8. The gates.

## Acceptance criteria

- [ ] On step 7's two reports, `cargo shuyi bench --compare` lists the
      text scenario (`options-menu`, or `text-fills` if it was needed) in
      `rises`, and the CI logic run on that answer fails without its
      `Perf:` line and passes with one.
- [ ] `--compare` plays no scenario and needs no Valgrind.
- [ ] A report compared with itself has no rises and a `Change`
      column of zeros.
- [ ] A rise of 1.5% and 30,000 instructions on `most` is a rise; 1.5%
      and 1,500 instructions is not; 0.9% and 30,000 is not (with the
      margin step 1 settles, if it isn't 1%, the cases move with it).
- [ ] A scenario only in the new report is "new"; one only in the
      baseline is listed as gone; neither fails.
- [ ] A baseline whose JSON doesn't read is a warning, and the bench
      still gates the budgets.
- [ ] A pull request's `bench` job downloads `main`'s `bench-baseline`
      for its base's tip, by artifact id, and its summary names the
      baseline's commit.
- [ ] A base tip that is an `Indexes: refresh` commit with no baseline
      takes its parent's, and a rise against it fails as usual.
- [ ] With the base's tip's baseline missing and a code change between it
      and the older one, the job compares with the older one, warns naming
      its commit, and passes.
- [ ] The job has `contents: read` and `actions: read` only, and
      zizmor passes.
- [ ] The PR states step 1's runner differences and the margin chosen.
- [ ] The book's chapter is updated (2802), or the completion notes
      have a `Book:` line saying why not (a CI gate, not a game's API).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/cli/src/bench/tests.rs`): the comparison on hand-made
  reports: no change, a rise past the margin on `most`, on `mean`, under
  the floor, a fall, a new and a gone scenario, a one-bit run matched
  only to a one-bit run, and a baseline from an older format.
- Unit: the Markdown table's `Change` column and the per-frame table.
- Integration: the `Perf:` check as a script with its own test (each
  risen scenario named, one missing, none), wherever the repository
  keeps its CI scripts' tests (`scripts/` or `crates/xtask`).
- CI: the job itself on this PR, compared with `main`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
