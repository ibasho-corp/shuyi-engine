---
id: "3707"
title: "The contract's large answers carry a ref and a digest, take a budget, and answer --since a ref, and the playtest history outlives cargo clean"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3707 — Restorable answers

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*),
as amended on 2026-12-02 (*the studio's layers serve the engine too,
and sessions talk while they work*), shape this ticket, and where its
text below says otherwise they win:

- **The studio is for games first, and its layers serve the engine
  too** (amended 2026-12-02). It is for every game made with Shuyi, and
  Nick tries it first on Visions of Shuyi's work; where a game's need and
  the engine's pull apart, the game's wins. The decision lists which
  layers serve the engine's own tickets.
- **Harnesses first, at tier 2.** It rides on the agent tools people
  already use (Claude Code, Codex, Cursor), through skills, MCP, and
  plugins and mods that change the harness's own UI and behaviour
  (crew#3721). A Shuyi app of our own, Shuyi Studio (a working name), is the
  tier 3 north star (crew#3718).
- **Four control levels:** `engineer`, `designer`, `director` (approves
  the vision at milestones, not each feel choice) and `one-shot`.
- **The floor**, at every level: money, accounts, publishing, licenses,
  and anything that leaves the machine (an upload, a push, a message).
- **Rule 1 holds per worker:** each worker works one ticket or item, one
  branch, one PR; one chat may conduct several at once, up to the
  user's agent count.
- **No token budget to ask about:** the runs use Nick's subscription.

Compression must be restorable (Manus): a compactor that drops an
answer's body should leave something the agent can fetch again. The
contract's answers are already deterministic and typed, with `limits`,
but carry no stable ref, take no budget and, but for playtest's `was`,
have no "what changed" mode.

The playtest history (`DEFAULT_HISTORY`, `target/playtest-history`, in
`crates/cli/src/contract/playtest.rs`) is per worktree today and lost on
`cargo clean`. The answers' store below lives under `<git common
dir>/shuyi/`, shared by every worktree of a clone and never tracked, and
the playtest history moves there too.

**After 3758:** this ticket waited on crew#3705 (`status`), and the
playtest history's move was crew#3703's; both moved to Shuyi Crew
(ADR-0210), and this one stays the engine's contract work. It no longer waits on `status`, and it takes the
playtest history's move: the engine's state stays under
`<git common dir>/shuyi/`, never Shuyi Crew's (ADR-0210 §4).

**What a shared history must not break.** Three things hold today only
because the folder is one worktree's and `cargo clean` empties it:

- `history::last` takes the file's last line, so with every worktree
  writing one file, `was` would compare a run with whatever another
  branch ran a minute ago.
- `history::file_name` names the stage, the entrants and the options, not
  the project. Two games of one repository that name no stage (Hello,
  Grid and Snake) write the same file when a run is narrowed to an
  entrant both have (`random`).
- Nothing trims the file. A line also holds every try with its measures
  (`without_tries` clears `entrants[].tries` but not
  `report.entrants[].tries`), which the next run never reads.

`autobalance`'s answer is large the same way: `before` and `after` are
whole `PlaytestReport`s, 600 tries for 3 entrants at the default 100
tries. That is likely over 100 KB (an estimate; step 5 measures it).

Amended 2026-12-22 (audit): the shared history keeps projects and
branches apart, is trimmed and keeps its file names short, the answers'
store has a size limit, and `autobalance` is covered.

## Nick input

None.

## Scope

**In:**
- `scene`, `events`, `playtest`, `autobalance`, `perf`, `docs`, `check`
  and `lint` answers gain `ref` (`shuyi://out/<sha256>`, the whole answer
  stored under `<git common dir>/shuyi/out/`) and `digest`; a `budget`
  input cuts the body, `limits` saying what. `digest` leaves out what
  changes with the machine (`seconds`, `seconds_per_try`, `perf`'s
  times), so two equal runs share one.
- **The store has a size limit**, a constant (64 MB to start): the oldest
  answers go first. A ref no longer kept answers a problem code that says
  it was dropped. The tools that only read keep their `readOnlyHint`
  (`access`, `crates/cli/src/mcp.rs`): the store is a cache outside the
  project's files, and `docs/contract.md` says so.
- **`autobalance` leaves the tries out** of `before` and `after` by
  default: each keeps its entrants' names, an empty `tries` list and the
  judged checks. `limits` says the tries were left out, and the `ref`
  gives them, so an empty list never reads as "no tries played". The
  command line's text is made from the whole reports, as today. This is a
  new default, with a `Behaviour:` line of its own.
- **Either order with 3788** (new-only answers by default): if 3788 is
  done, `perf`'s body is its summary and slowest frames, and `events` is
  no tool, so `step` with no script takes its place here; if not, use
  what is there, and 3788 keeps the `ref` and `budget` working.
- `since: <ref>` on `scene`, `check` and `lint`: only what changed.
- The playtest history's default moves to `<git common
  dir>/shuyi/playtest/<project>/`, with a `Behaviour:` line; `--history`
  keeps working:
  - `<project>` is the project's folder relative to its worktree's root
    (nothing for a project at the root);
  - `Record` gains `worktree` and `dirty` (whether the checkout had
    uncommitted changes), both `#[serde(default)]`, so old lines read;
  - **which run `previous` and `was` name:** the newest record of this
    worktree; else the newest record not `dirty` whose commit is HEAD or
    an ancestor of it (never `unknown`); else none. PRs here are
    squash-merged, so a branch's own commits are never in `main`: a new
    worktree finds only runs made on `main`'s commits, or none, and the
    docs say so;
  - outside Git (no common dir), the default stays
    `target/playtest-history`, so such a game still records and
    compares its runs;
  - while the new history has no record of this worktree, it reads the
    last one from the old `target/playtest-history`, so `previous` and
    `was` survive the move;
  - every worktree of a clone now writes one file, so a write takes a
    lock on it (as the answers' store does) and writes its record and
    newline at once: two appends never interleave;
  - a line keeps no try: `without_tries` empties
    `report.entrants[].tries` too, keeping the empty list, which
    `EntrantTries` needs to read. `docs/contract.md`'s sentence on what
    the history keeps follows;
  - a file keeps its newest 200 runs, rewritten under the same lock
    through a temporary file;
  - **a file's name stays short enough to write.** `history::file_name`
    (`crates/cli/src/contract/playtest/history.rs:53-69`) joins every
    entrant's name and every option with no limit: 25 entrants of 10
    letters give 25 x 10 + 24 = 274 characters before the stage, over
    the 255 most file systems allow. `append` then fails and the answer
    is not ok, with `SH3004` (`contract/playtest.rs:405-413`), after
    every try was played. A name that would pass 120 characters keeps
    the stage and the first entrants and ends with the 16-digit
    `shuyi_assets::fnv` hash of the full lists of entrants and options.
    Shorter names stay as they are, so histories kept before are still
    found, and the old `target/playtest-history` is read by the same
    name. A record counts only when its own `entrants` and `options`
    equal the run's, so a hash clash is never taken for the same run.
    `docs/contract.md:712-728` and
    `skills/shuyi-balance-bots/SKILL.md:151-153` state the name's form
    and what is kept. No game in this repository has that many
    entrants, so it is a small bug.
- **Either order with 3481:** if 3481 is done, its `--against last` reads
  the record picked by the rule above, and only its checks, never its
  tries; if not, nothing to do (3481 reads it so when it lands).
- The contract version raised once, the schemas and `docs/contract.md`
  updated; a `Behaviour:` line.

**Out (do not do):**
- `frame_png`'s perceptual hash: a later ticket.

**Estimated size:** about 1,800 lines (code 780, tests 750, docs 270).

**Split:** before any code, split off the playtest history (step 4, about
400 lines, estimated) into a new ticket: it shares no code with the refs
but the lock. Past 1,000 lines, split off `since` too.

## Implementation steps

1. A content store helper in `crates/cli/src/contract/`, with its limit.
2. The fields per operation, one commit each.
3. `since` for the three.
4. The playtest history: what a line keeps and the 200 runs first, then
   the folder, the record picked, and the `Behaviour:` line.
5. `autobalance`'s tries left out; measure its answer before and after on
   Hello, Grid, and write both sizes in the notes.
6. Version, schemas, docs, skills.

## Acceptance criteria

- [ ] Each listed answer has `ref` and `digest`; fetching the ref returns
      the whole answer.
- [ ] A `budget` smaller than the body cuts it and `limits` says so.
- [ ] `check` with `since` on an unchanged tree returns no findings.
- [ ] Past its limit the store drops the oldest answer, and its ref
      answers the problem code. Two equal playtests share a `digest`.
- [ ] An `autobalance` of 3 entrants at 100 tries answers in under 10 KB
      of JSON, its `limits` say the tries were left out, and its ref
      gives them.
- [ ] Playtest history survives `cargo clean`. A worktree's playtest
      compares with its own last run, though another worktree ran since.
      A new worktree's first one compares with the newest run on HEAD's
      own history, and never with a run on a branch it doesn't contain.
- [ ] Two projects of one repository with the same stage and entrants
      never read each other's runs.
- [ ] A history line holds no try, 201 runs leave 200 lines, and the
      existing fixtures' `was` lines are the same as before.
- [ ] A run of 40 entrants with 12-letter names keeps its history, and
      the next run finds it (`previous` is set).
- [ ] A 1,000-try run's line is longer than a 10-try run's by no more
      than a few digits per number, and a line of today's shape still
      reads.
- [ ] Outside Git the history stays in `target/playtest-history`; a first
      playtest after the move reads the old history's last record.
- [ ] Two threads appending at once leave two records that parse (a
      unit test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit per operation; snapshot of each answer's new fields.
- Integration: a temporary repository with two worktrees and two
  projects, for the history's criteria.

## Completion notes
