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

## Nick input

None.

## Scope

**In:**
- `scene`, `events`, `playtest`, `perf`, `docs`, `check` and `lint`
  answers gain `ref` (`shuyi://out/<sha256>`, the whole answer stored
  under `<git common dir>/shuyi/out/`) and `digest`; a `budget` input
  cuts the body, `limits` saying what.
- **Either order with 3788** (new-only answers by default): if 3788 is
  done, `perf`'s body is its summary and slowest frames, and `events` is
  no tool, so `step` with no script takes its place here; if not, use
  what is there, and 3788 keeps the `ref` and `budget` working.
- `since: <ref>` on `scene`, `check` and `lint`: only what changed.
- The playtest history's default moves to `<git common
  dir>/shuyi/playtest/`, with a `Behaviour:` line; `--history` keeps
  working:
  - outside Git (no common dir), the default stays
    `target/playtest-history`, so such a game still records and
    compares its runs;
  - while the new history has no record of a playtest, it reads the
    last one from the old `target/playtest-history`, so `previous` and
    `was` survive the move;
  - every worktree of a clone now appends to one file, so an append
    takes a lock on it (as the answers' store does) and writes its
    record and newline at once: two appends never interleave.
- The contract version raised once, the schemas and `docs/contract.md`
  updated; a `Behaviour:` line.

**Out (do not do):**
- `frame_png`'s perceptual hash: a later ticket.

**Estimated size:** about 1,600 lines (code 700, tests 650, docs 250).

**Split:** past 1,000 lines, split off `since` into a new ticket.

## Implementation steps

1. A content store helper in `crates/cli/src/contract/`.
2. The fields per operation, one commit each.
3. `since` for the three.
4. The playtest history's default and its `Behaviour:` line.
5. Version, schemas, docs, skills.

## Acceptance criteria

- [ ] Each listed answer has `ref` and `digest`; fetching the ref returns
      the whole answer.
- [ ] A `budget` smaller than the body cuts it and `limits` says so.
- [ ] `check` with `since` on an unchanged tree returns no findings.
- [ ] Playtest history survives `cargo clean`, and two worktrees of one
      clone read the same history.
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

## Completion notes
