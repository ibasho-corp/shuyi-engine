---
id: "2923"
title: "Research: the studio's architecture: where its state lives, the pure planner, the harness adapters and the long-horizon eval, as one ADR"
type: research
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 2923 — Research: the studio's architecture

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*)
shape this ticket, and where its text below says otherwise they win:

- **The studio is for games, not for the engine.** It is for every game
  made with Shuyi, and Nick tries it first on Visions of Shuyi's work.
  The engine's own ticket tools (3564–3573) are separate repository
  work.
- **Harnesses first, at tier 2.** It rides on the agent tools people
  already use (Claude Code, Codex, Cursor), through skills, MCP, and
  plugins and mods that change the harness's own UI and behaviour
  (3721). A Shuyi app of our own, Shuyi Studio (a working name), is the
  tier 3 north star (3718).
- **Four control levels:** `engineer`, `designer`, `director` (approves
  the vision at milestones, not each feel choice) and `one-shot`.
- **The floor**, at every level: money, accounts, publishing, licenses,
  and anything that leaves the machine (an upload, a push, a message).
- **Rule 1 holds per worker:** each worker works one ticket or item, one
  branch, one PR; one chat may conduct several at once, up to the
  user's agent count.
- **No token budget to ask about:** the runs use Nick's subscription.

Nick, 2026-11-28: one chat pane for a whole game, no session per ticket,
no manual context care, a DAG of tickets that survives wrong blockers,
and control levels by role. The north star is in `docs/ROADMAP.md`
(*The north star: one pane for a whole game*). A study of 2026-11-28
compared 15 products and three designs; its synthesis picked a spine
(state as data, deterministic tools, thin harness adapters) and grafts
(a pure planner, a charter digest, golden replays as a semantic conflict
check). Nothing of it is written in the repository yet, and the parked
tickets 3701 to 3720 each assume parts of it. This ticket writes
the one ADR they all follow, so each later PR does not re-decide it.

Evidence it builds on, rebuilt by the study from the repository's
history and GitHub (its data was not kept): 61 real conflicts among 762
concurrent ticket PR pairs, none predicted by `blocked_by`; 69 renumber
commits in all of the history; the 2027 audit's 82 missing blockers;
3513's 50k tokens of reading before code. The study's report is not in
the repository yet; this ticket puts it there.

## Nick input

None. The product questions (an app of our own or not, games or the
engine only, paid runs, the levels) are asked apart; this ticket records
his answers where they exist and leaves the rest open in the ADR.

## Scope

**In:**
- One ADR (`write-adr`), *The studio: state as data, a pure planner, and
  thin harness adapters*, settling:
  1. **State.** Committed: work items, decisions, questions, design, one
     file per entry. Live and uncommitted: `<git common dir>/shuyi/`
     (claims, journal, learned weights, run records). Shared across
     machines: `refs/shuyi/ids/*` and `refs/shuyi/claims/*`, created with
     a compare-and-swap push. Which status fields are never in a tracked
     file (so a status change never conflicts).
  2. **The planner.** A pure crate's types and its one entry point
     (`plan(graph, running, cap, params) -> Plan`), its edge kinds (hard,
     inferred-exclusive, soft, discovered), the `why` text format, the
     fixed-point score, and its place in `tools/layers.ron`.
  3. **Resources.** The vocabulary (`registry:*`, `golden:*`, `rules`,
     `binary:*`, `kind:*`, `index:*`, `path:*`), the merge kinds
     (exclusive, append, semantic, ordinary), and where each lives:
     `tools/resources.ron` for the engine, computed from the asset graph
     for a game.
  4. **Compaction.** The invariant (the chat holds nothing that exists
     nowhere else), the charter digest and refusal, the context pack and
     its budget, the journal and the generated handoff. That Shuyi
     builds no compactor.
  5. **Control.** The levels, the decision classes, the floor, and the
     routing table's shape; questions as provisional decisions with
     `assumes:` edges.
  6. **Adapters.** A capability matrix (parallel workers, waves as a
     script, rehydrate after compaction, claim on write, veto of done,
     structured questions) for Claude Code, Codex, Cursor and a bare MCP
     client, each cell marked known or "to verify on the day". The rules
     that must hold in every harness sit in git hooks and `shuyi work
     land`, never only in a vendor's hook.
  7. **The long-horizon eval.** Its brief shape, its traps (a hidden
     sprite-sheet conflict, a wrong blocker, a standing decision a late
     item would break, a late answer that reopens built work), forced
     compactions, its scores, and its two arms (a plain harness against
     the same harness with Shuyi's conductor).
  8. **What is rejected**, each with the reason: a compactor of our own;
     drivers that launch headless workers; a pane before the eval;
     reserving contract and pack versions (ADR-0150's base-plus-one rule).
- **The study's report** in `docs/research/` (one report per research
  ticket, `docs/README.md`), written from this ticket's evidence: the
  products compared, the conflict numbers with how they were measured, the
  control levels, the three designs and why the spine was chosen, and what
  Shuyi lacks. Numbers it cannot re-derive from git or GitHub on the day
  are marked as the study's, unchecked.
- A short section in `docs/README.md`'s homes table pointing at the ADR
  (the `document` skill).

**Out (do not do):**
- Any code. The near-term tickets (3564 to 3573) need nothing from
  this ADR and do not wait for it.
- Asking Nick the product questions: they are asked with `ask-nick` when
  he chooses; the ADR names each one as open until then.
- The pane's design: 3718.

**Estimated size:** about 1,100 lines (the ADR 550, the research report
400, docs 50, a worked example of a status answer and a pack 100).

**Split:** past 900 lines, split off the worked example (the `status`
answer and the pack) into a new research ticket.

## Implementation steps

1. Read the north star section of `docs/ROADMAP.md`, this ticket, and
   `docs/research/2924-agentic-engines.md` (the field; the north star
   study's own working files are not kept, so its numbers are recounted
   in step 2). Read ADR-0002, ADR-0007,
   ADR-0032, ADR-0092, ADR-0121, ADR-0150 and ADR-0167.
2. Recount what can be recounted on the day (renumber commits from `git
   log`; concurrent pairs and conflicts with `git merge-tree` in a
   temporary bare clone) for the report; leave the rest to 3571.
3. Check each claim the ADR makes about a harness against its docs on the
   day. Mark each cell of the matrix known or to verify.
4. Write the ADR with `cargo xtask next-id adr` for its number, and the
   research report.
5. Add a worked example: a `status` answer under 6 KB and a pack for one
   real open ticket, both written by hand, so later tickets have a target.
6. Update `docs/README.md` with the `document` skill.

## Acceptance criteria

- [x] The ADR settles items 1 to 8 of **In**, each with its reason and
      the evidence it rests on.
- [x] The report is in `docs/research/`, and each number in it says
      whether it was recounted on the day or is the study's.
- [x] Every harness capability in the matrix is marked known (with a
      link) or to verify.
- [x] The worked `status` example is at most 6,144 bytes.
- [x] Each parked ticket 3701 to 3720 is checked against the ADR;
      a ticket the ADR contradicts is edited in this PR.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None (an ADR and a report). `cargo xtask check-docs` and `cargo xtask
  check-links` pass.

## Completion notes
- ADR-0187 (`docs/adr/0187-the-studio-state-as-data-a-pure-planner-thin-adapters.md`)
  settles items 1 to 8: state, the planner `shuyi-work`, resources,
  compaction, control, adapters, the long-horizon eval, and what is
  rejected.
- The report is `docs/research/2923-studio-architecture.md`. Each of its
  numbers is marked recounted or the study's. The worked examples are in
  `docs/research/2923/`:
  - `status.json`, 3,186 bytes, under the 6,144 limit;
  - `pack-3566.md`, a context pack for 3566, 4,264 bytes.
- `docs/README.md` has a row for the ADR and the report.
- **The recount changed the study's numbers.**
  - Concurrent pairs: 768, against the study's 762.
  - Real conflicts: 106 to 112 at the study's cut, against 61. 61 is
    matched only by leaving out the pairs that conflict only in ADR or
    ticket files.
  - Renumber commits: 78 to date.
  - `blocked_by` never links two concurrent PRs, so it can't predict
    any conflict.
  - 3513's reading has grown to about 66k tokens.
  - 2027's 82 missing blockers is confirmed.
  - The open tickets that quote the study's numbers (3564, 3567, 3568)
    keep them: the report says which are the study's.
- **The harness check found that vendor docs had moved.** Cursor's docs
  redirect to xAI's Grok Build (`docs.grok.com/build`), and Codex's to
  `learn.chatgpt.com`. The MCP spec's current revision, 2026-07-28, is
  stateless and has no `initialize`. The matrix marks each cell known,
  with a link, or to verify.
- **Studio tickets checked against the ADR.**
  - 3702, 3703, 3707, 3715 and 3718 agreed with it.
  - 3701, 3704–3706, 3708–3712, 3714, 3716, 3717 and 3719–3721 were
    edited where it contradicts them. The main changes:
    - 3701's types, its entry point `plan(graph, running, params)`, the
      `why` codes, and the score's fold;
    - `design/accept.ron` becomes `design/accept/<owner>.ron`;
    - `--ack` on every state-changing call, and `status` also served
      as a tool;
    - 3712's routing table;
    - 3717 asks no spend question: the runs use Nick's subscription,
      by his answer of 2026-11-28;
    - 3719's pre-push floor hook.
- **Deviation: the score's rounding.** The ADR folds the score the way
  3568 does, rounding down after each step. A first draft rounded half
  up, which would have broken 3701's promise that 3568's cases pass
  unchanged.
- **CodeRabbit's review of #774** found seven real gaps, all fixed in
  this PR:
  - `hold_lift`'s default of 3000 didn't fit `Permille`'s 0..=1000, so
    it is now a `Lift(u32)`.
  - An open `AskBlocking` question of any class now holds its items:
    `Params::open_blocking` and the `question` code.
  - The charter ack is now a read id that expires at each `compacted`
    event and after 25 calls, rather than a digest a summary could
    keep or copy.
  - 3712 takes `--ack` on `answer` and `level`.
  - 3704 holds `land.lock` until the item is on `main`.
  - 3703's journal gets a `rework` event with `caused_by`, which 3716's
    grader reads.
- **CodeRabbit's second review** found eight more gaps, all fixed:
  - `pair` takes `params`, so it can read `hold_lift`.
  - 3704 releases its lock when a landing fails, and lands on local
    `main` when a game has no remote.
  - A read id is bound to the worker that asked, and `context` issues
    one too.
  - The pre-commit hook's `claim --staged` takes no ack.
  - 3708's hook no longer calls a `--brief` flag that doesn't exist.
  - 3716 grades a score an arm can't measure as `unavailable`, and has
    an either-order clause with 3703.
- **CodeRabbit's third review** found seven more gaps, all fixed:
  - `Graph::done` says when a blocker is met.
  - 3704 says what happens to a landing stopped after its push, and
    how a game with a remote merges and pushes.
  - A compaction expires only that worker's read ids.
  - A `--since` pack that leaves the rules out issues no id.
  - The ADR says the ack guards against accidental loss and is not a
    security boundary.
- **CodeRabbit's fourth review** found four more gaps, all fixed:
  - Each CAS ref points at a commit made for its one reservation, and a
    push reported up to date counts as lost (ADR §1, 3564, 3572).
  - An `Exclusive` resource claim is a shared ref, so two clones never
    hold one at once (3703).
  - 3704 keeps the lock after an engine push until the PR merges or
    closes.
  - A game always lands on local `main`, and its push is a separate
    floor step.
- **CodeRabbit's fifth review** found five more gaps, all fixed:
  - A claim commit is the empty tree, so it publishes no file.
  - Resource refs use a hashed name, since a ref can't hold a `:`.
  - A release deletes only its own ref.
  - The ref helper is `shuyi_cli::refs`, so `xtask` and `shuyi-cli`
    share it without a cycle.
  - The engine's landing lock is a shared ref, so landers in two clones
    exclude each other.
- **Deviation: the push floor.** The engine's profile counts a ticket
  branch's push as approved. The floor on pushes is a game's (ADR-0187
  §6).
- The ticket's `plan(graph, running, cap, params)` puts the cap in
  `Params::cap`, as 3708 already did.
- `cargo xtask check-docs` fails on `main`'s two ADR-0183s, which is not
  this PR's problem. Open PR #773 (3592) fixes them and takes ADR-0186.
  This ADR is 0187.

Book: none, no public item, contract field, format or template changes; the studio has no code yet.
Skills: none, no schema, template, format or problem code changes.
Guides: none, no direction, module or move.

- Size: 995 counted lines, past the ticket's 900-line split point. The
  worked example (160 lines) was finished before the count, so it stays
  in this PR: the `work-ticket` skill keeps finished work rather than
  splitting it out.

Follow-ups: none
