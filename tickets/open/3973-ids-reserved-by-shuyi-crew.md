---
id: "3973"
title: "Ids are reserved in one place: `cargo xtask next-id` runs Shuyi Crew's `id`, taking the old ref too while old branches still reserve, and the engine's own allocator goes"
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3973 — Ids are reserved by Shuyi Crew's `id`

## Context

From the retro of PRs #838–#941 (2026-12-14), found by the tool
redundancy reviewer. Three programs pick ticket and ADR numbers, each
its own way:

- **The engine's `cargo xtask next-id`** (`crates/xtask/src/ids.rs`,
  1,342 lines, and `ids/git_tests.rs`, 535; tickets 2052 and 3564). It
  reads `origin/main`'s tree, the checkout, the open PRs (`gh`) and the
  reservations, and reserves with `shuyi_cli::refs` (`crates/cli/src/refs.rs`,
  323 lines, and its tests, 270) as refs `refs/shuyi/ids/<kind>/<n>` on
  `origin`. The ticket lint's guard, `crates/xtask/src/tickets/reserved.rs`
  (440 lines), fails a new ticket or ADR not reserved for the PR.
- **Shuyi Crew's `shuyi-crew id new|reserve|check`** (crew#0034, done;
  `crates/shuyi-crew/src/ids.rs` in `ibasho-corp/shuyi-crew`, 2,138
  lines; its `docs/ids.md`), with refs
  `refs/shuyi-crew/ids/<kind>/<number>`, for any project whose
  `shuyi-crew.ron` has an `ids` section. It reads more than the engine's
  (`main`'s whole history too, so an id once given and removed is never
  given again), and its guard (crew#0036) is the one `land` uses.
- **The game's `cargo xtask next-id`** (its own `crates/xtask/src/ids.rs`,
  game#0144), which reserves nothing.

The engine uses its own today: `shuyi-crew.ron` has no `ids` section,
and its line 14, `new_id: Some("cargo xtask next-id ticket {block}")`,
points Shuyi Crew's `id new` back at the engine's allocator
(Shuyi Crew's `docs/ids.md`, *The commands*). Since 2026-12-12 developing
the engine requires Shuyi Crew, and the engine's gates, CI and skills may
run it (`docs/decisions.md`, *2026-12-12: Shuyi Crew is required to
develop the engine and the game, and optional to use the engine*;
ADR-0214). `next-id` is xtask's, which the engine never ships, so moving
it onto Shuyi Crew keeps `AGENTS.md`'s *Sibling repositories* rule.

**What Shuyi Crew offers, and what it lacks.** Crew's kinds have one
range each (`from`, `below`), while the engine picks within two-digit
blocks (`next-id ticket 39` gives the next 39xx; `tickets/README.md`'s
table, `20xx` to `39xx`). No Crew ticket plans blocks inside a kind
(`git ls-tree origin/main tickets/open` in Shuyi Crew, 2026-12-14). None
is needed: one kind a block, `ticket-20` to `ticket-39` (`from: 2000,
below: Some(2100)` …), does it with Crew as it is. The refs' folder is
the kind's name (`refs/shuyi-crew/ids/ticket-39/3973`). The moved tickets
`1119`–`1150` belong to no block and are never new: `ids.of` names them
as no id.

**The pin.** `shuyi-crew.rev` is `92715055`, which has neither crew#0034
(merged at `672e711`) nor crew#0036 (`42e8d5e`): `git merge-base
--is-ancestor 672e711 92715055` in a Shuyi Crew clone is false. The pin
moves first, by a `Crew pin:` PR (`docs/crew-pins.md`).

**What must keep working.** `cargo xtask next-id` is a ticket command
other tools read (`docs/ticket-commands.md`, *`next-id`*: one id a line
on stdout, warnings on stderr, `--count`, `--dry-run`, `next-id reserve
ticket|adr <id> [--for <owner>/<repo>:<branch>]`). The `write-ticket`
(step 2), `write-adr` (step 1), `work-ticket` (§1, §3, §6), `retro`
(§6) and `release-smoke-test` skills, `tickets/README.md` (*Numbering*)
and `AGENTS.md` all call it by that name.

## Nick input

None.

## Scope

**In:**
- **Shuyi Crew's `ids` in the engine's profile.** `shuyi-crew.ron`
  gains `ids: Some((of: "cargo xtask ids-of", kinds: [...], open:
  Some("cargo xtask ids-open")))`, with a kind `ticket-NN` for each
  block of `tickets/README.md` (`digits: 4`) and `adr` (`digits: 4`).
  Its `new_id` line goes: with it, Shuyi Crew's `id new` would call
  `cargo xtask next-id`, which now calls `id new`.
  - `cargo xtask ids-of`: reads paths on stdin, prints `ticket-NN <n>
    <path>` for `tickets/{open,done}/NNNN-*.md` in a block, and `adr <n>
    <path>` for `docs/adr/NNNN-*.md` (not `0000-template.md` or
    `README.md`), using `ids::leading_number`. It prints nothing for
    any other path, `1119`–`1150` included, and exits 0. Every block of
    `tickets/README.md`'s table is `[NN00, NN00 + 100)`, `37xx`
    included (moved tickets keep their numbers and are read as taken);
    `adr` is `from: 1` with no `below`.
  - `ids-open` adds `changedFiles` to `gh_open_prs`' query where it
    lacks it, and writes `{"changes": [...], "complete": false}` when
    `gh`'s `--limit` is reached.
  - `cargo xtask ids-open`: the open PRs as Shuyi Crew's JSON (`head`,
    `paths`, `complete`, `name`), from `ids::gh_open_prs`; `complete:
    false` for a PR with more changed files than `gh` lists.
  - A test fails when the profile's kinds and `tickets/README.md`'s
    blocks differ, so a new block is a row there and a kind here, in
    one PR.
- **`cargo xtask next-id` calls Shuyi Crew.** Same arguments, same
  output contract: `next-id ticket NN [--count n] [--dry-run]` runs `id
  new ticket-NN …`, `next-id adr …` runs `id new adr …`, and `next-id
  reserve ticket|adr <id> [--for …]` runs `id reserve <kind> <id>
  [--for …]`, through the program `cargo xtask crew` installs and
  names (`crew::pin` and `crew::program` in `crates/xtask/src/crew.rs`;
  tests point it at a fake program through a parameter, not `PATH`).
  Only lines that are an id alone go to stdout; any other line goes to
  stderr, as `warning: …` when it holds `NOT VERIFIED` or `not reserved`
  (Crew's warnings, `ids.rs` at `origin/main`). As
  `docs/ticket-commands.md` says, an id printed unreserved exits 0 with
  that warning. With no pinned Crew installed, it says to run `cargo
  xtask crew` and exits non-zero.
- **The old reservations stay honoured.** Before calling `id new` or
  `id reserve`, `next-id` reads `refs/shuyi/ids/*` on `origin`. Each one
  whose number isn't on `origin/main` and isn't yet in Shuyi Crew's
  namespace is reserved there for the owner its commit names (`Owner:
  …`), with `id reserve <kind> <n> --for <owner>` (the number written
  with 4 digits; the kind `ticket-NN` from its first two digits, or
  `adr`). A refusal, a number in no block, or a commit with no `Owner:`
  line is a warning on stderr. An old ref is deleted only once its
  number is on `origin/main`'s tree. `--dry-run` changes nothing in
  either namespace (no carry-over, no `id reserve`, no ref made or
  deleted): it runs `id new … --dry-run` and skips each candidate an
  old ref holds, one absent from Crew's namespace included.
- **One lock while old branches allocate.** Branches cut before this
  lands run the old `next-id`, which reads only `refs/shuyi/ids/` (and
  `main` and the open PRs), until they merge `main`. So every number is
  taken in both namespaces, the old one first, as the lock both
  allocators honour: `next-id` asks `id new … --dry-run` for a
  candidate, creates `refs/shuyi/ids/<ticket|adr>/<n>` with `refs`'
  compare-and-swap (`refs::create`, which fails when the ref exists),
  then runs `id reserve <kind> <n> --for <owner>`. A ref that exists
  moves to the next candidate; a refused `id reserve` deletes the ref
  it made (`refs::delete`) and moves on. `next-id reserve` takes the old
  ref the same way first. This mirror, `refs` and the old guard go in a
  follow-up this PR files, once no open PR's branch lacks this ticket's
  merge commit (its Context says how to check).
- **The guard becomes Shuyi Crew's, in two steps.** While the mirror
  lasts, the old namespace holds every reservation (an old branch's,
  and each mirrored one), and Crew's misses an old branch's until the
  next carry-over. So `tickets/reserved.rs` stays the guard that fails,
  and CI's `tickets` job also runs `shuyi-crew id check --base HEAD^1
  --head "<owner>/<repo>:<branch>"` (Shuyi Crew's `docs/ids.md`, *In
  CI*: the head through `env`) as a warning only. The follow-up makes
  `id check` the guard and deletes `reserved.rs`. The program is
  restored from the `crew` job's cache (`path: target/shuyi-crew`, `key:
  shuyi-crew-${{ runner.os }}-${{ hashFiles('shuyi-crew.rev') }}`,
  `ci.yml`'s *Restore the pinned Shuyi Crew*) and installed with `cargo
  xtask crew` on a miss. The job already checks out with `fetch-depth:
  0`. The local ticket lint runs `id check` (warnings, no `--base`)
  when `cargo xtask crew --check` says the pin is installed, and
  otherwise warns that it couldn't check reservations. `check-docs`'
  `ids::duplicate_adrs` stays.
- **What goes:** `ids.rs`'s allocator, its own reservation and pruning,
  and their git tests. `ids.rs` keeps only what other modules use:
  `leading_number`, `ADR_DIR`, `ADR_INDEX`, `duplicate_adrs`,
  `gh_open_prs` and `OpenPr` (`tickets/conflicts.rs`), `repo_of`
  (`tickets/peers.rs`), and the git test helpers
  `ticket_commands/tests.rs` uses. `tickets/reserved.rs` and `refs`
  stay for the mirror and the guard, and go with them in the follow-up.
- **The follow-up**, filed by this PR (the `write-ticket` skill): drop
  the mirror and the old refs' carry-over, make `id check` the guard,
  and delete `tickets/reserved.rs` and `refs`. Its Context says how to
  tell that old branches stopped (every open PR's head contains this
  ticket's merge commit: `gh pr list --json headRefOid` and `git
  merge-base --is-ancestor`; so does every branch on `origin`, with a
  PR or not). A branch no check can see (never pushed) may still
  reserve with the old allocator after that, so the follow-up's guard
  must fail a new ticket or ADR whose number is reserved only under
  `refs/shuyi/ids/`, saying to merge `main` and run `cargo xtask
  next-id reserve` (a test): such a branch migrates before it lands. It
  carries the two clauses below:
  - **Either order with 3963:** if 3963 is done, `refs` is
    `crates/xtask/src/refs.rs`: delete it and its tests. If not, delete
    `crates/cli/src/refs.rs` and `crates/cli/src/refs/`, with a
    `Breaking: shuyi-cli: refs: removed; nothing outside the engine's
    xtask called it` line (3963's own search: `gh search code --repo
    ibasho-corp/visions-of-shuyi 'shuyi_cli::refs'` finds only
    game#1423's text and `docs/engine/pins.md`).
  - **Either order with 3448:** if 3448 is done, the engine's
    reservation check is a hook it passes to `shuyi-process`'s lint:
    replace that hook's body with the `id check` call above. If not,
    replace `tickets/reserved.rs`, and 3448 makes that call its hook.
- **The docs:** `tickets/README.md` (*Numbering*: the refs' names and
  the guard), `write-ticket` step 2 and `write-adr` step 1 (where they
  name `refs/shuyi/ids/`), `docs/ticket-commands.md` (*`next-id`*: Shuyi
  Crew answers it), the `retro` skill's §6 (take the ids with `next-id
  ticket <NN> --count <n>`, never "consecutive ids from the one it
  gives", which are reserved for no one; and a new block is a row in
  `tickets/README.md` and a kind in `shuyi-crew.ron`), and the module
  docs. Then `pwsh -File scripts/sync-agent-skills.ps1` and `-Check`.
- **An ADR** (the `write-adr` skill) that `Amends:` the reservation
  part of ADR-0187 §1 (the engine's reservations as refs, which
  `ids.rs` cites) to say Shuyi Crew's `id` reserves the engine's ids.
  The rest of §1 (claims and the other shared refs) is not changed.

**Out (do not do):**
- The game. It reserves through Shuyi Crew's `id` with an `ids` section
  in its own profile, as game#1423 settles; nothing here waits on it.
- Changing Shuyi Crew. Its `id` does the job as it is; blocks inside a
  kind would be a Shuyi Crew ticket, and nothing here needs one.
- The `crew` job's path filter (3961) and pinning Shuyi Crew by version
  (3775). This ticket's guard runs in the `tickets` job, which runs on
  every PR, and reads the program from `cargo xtask crew` whatever pins
  it.
- The ticket lint's other checks, and moving the lint into a crate
  (3448).

**Estimated size:** about 2,700 counted lines (added: code 550, tests
650, docs and config 250; removed: about 1,250, the allocator and its
git tests). `tickets/reserved.rs` and `refs` (about 1,000 more) go in
the follow-up.

**Split:** past 1,500 lines added, split off the local lint's `id
check` (part of step 6) into a new ticket; CI's warning shows it
meanwhile. The carry-over and the mirror can't split off: without them
an old branch and a new one can take one number. The removals can't
land apart from the switch (the code is dead once `next-id` calls Shuyi
Crew, and clippy fails dead code), so they take a `Size:` line saying
so.

## Implementation steps

1. If `shuyi-crew.rev` doesn't contain `672e711` (crew#0034) and
   `42e8d5e` (crew#0036), move the pin by a `Crew pin:` PR of its own
   first (`docs/crew-pins.md`; the `work-ticket` skill's *A Crew pin
   PR*), and start this one after it merges. Then read Shuyi Crew's
   `docs/shuyi-crew-ron.md` at the new pin for the `ids` section's exact
   fields.
2. `cargo xtask ids-of` and `cargo xtask ids-open` (`crates/xtask/src/ids.rs`
   or a small `ids_of.rs`), with tests on paths of each kind, the moved
   `1119`–`1150`, the template and the index.
3. `shuyi-crew.ron`'s `ids` section and the test against
   `tickets/README.md`'s blocks; drop `new_id`.
4. `next-id`'s carry-over of `refs/shuyi/ids/*`, with a test over a
   bare `origin` holding an old ref on and off `main` (the helpers in
   `ids/git_tests.rs` show how to make one).
5. `next-id` as a caller of `shuyi-crew id`, the old ref taken first
   (the mirror), keeping `docs/ticket-commands.md`'s output contract;
   tests with a fake Crew program passed as the path to run (stdout ids
   only, the other lines to stderr, a missing program's error, a
   candidate whose old ref exists, a refused `id reserve`).
6. The guard: CI's `tickets` job step (restore or install, then `id
   check` as a warning beside `reserved.rs`), and the local lint's call.
7. Delete the dead code (the Scope's *What goes*), the docs, the skills,
   the ADR; file the follow-up.

## Acceptance criteria

- [ ] `cargo xtask next-id ticket 39 --dry-run` and `next-id adr
      --dry-run` print one id a line on stdout, as
      `docs/ticket-commands.md` says, from Shuyi Crew's `id new`. They
      leave every ref on `origin`, old and new, as it was, and skip a
      number an old ref holds that Crew's namespace lacks (a test).
- [ ] `next-id ticket 39` reserves `refs/shuyi-crew/ids/ticket-39/<n>`
      and `refs/shuyi/ids/ticket/<n>` on `origin`, and `next-id reserve
      ticket <n>` reserves one chosen by hand the same way.
- [ ] A number an old branch holds under `refs/shuyi/ids/` is never
      given by `next-id`, carried over or not; a candidate whose old ref
      exists moves to the next (a test).
- [ ] An old ref under `refs/shuyi/ids/` whose number isn't on `main`
      is carried over with its owner and kept, and one whose number is
      on `main` is deleted (a test).
- [ ] CI's `tickets` job still fails a PR that adds a ticket or ADR
      whose number isn't reserved for its branch (`reserved.rs`), and
      prints `id check`'s answer beside it.
- [ ] A test fails when a block of `tickets/README.md` has no kind in
      `shuyi-crew.ron`, or the other way.
- [ ] `shuyi-crew.ron` has no `new_id`; `crates/xtask/src/ids.rs` has no
      allocator; the follow-up that drops the mirror, `refs` and
      `reserved.rs` is in `tickets/open/`.
- [ ] The skills, `tickets/README.md` and `docs/ticket-commands.md` say
      what the Scope says; `scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `ids-of` on each kind of path; `ids-open`'s JSON from a fixed
  `gh` answer, a cut list included; the profile's kinds against the
  blocks.
- Integration (temporary git repositories and a fake Crew program
  passed as the path to run): `next-id`'s output and errors; the
  carry-over of old refs; the mirror, with an old ref an old branch
  made between the carry-over and the candidate.
- CI: the `tickets` job's guard and `id check`'s warning on this PR's
  own new ADR.

## Completion notes
