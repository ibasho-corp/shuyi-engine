---
id: "3758"
title: "The studio's tickets move to Shuyi Crew: copied there with their engine blockers as `engine#` ids, deleted here and listed as moved, the engine's halves carved into tickets of their own, and every engine ticket that named them rewritten"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3756", "3757"]
nick_input: none
completed: 2026-12-12
---

# 3758 — The studio's tickets move to Shuyi Crew

## Context

Nick decided on 2026-12-03 (`docs/decisions.md`, *the orchestrator and
the studio's mod leave the engine, as Shuyi Crew and Shuyi Studio*) that
the orchestrator and the harness mod leave the engine for
`ibasho-corp/shuyi-crew`. 3756 records the placement (the ADR amending
ADR-0187), teaches the ticket lint `crew#NNNN` ids and
`tools/moved-tickets.ron`, and guards the one rule: the engine never
waits on Shuyi Crew. 3757 creates the repository. This ticket moves the
tickets.

**From 3756 (done):** ADR-0210 records it, and `tools/moved-tickets.ron`
is there, empty (`{}`): this ticket fills it. `cargo xtask
check-siblings` (in `gates --fast`) fails a skill sentence that names
Shuyi Crew or Shuyi Studio unless it opens "If Shuyi Crew is
installed," (or the Studio or both form) and says nothing of what to do
without them, so a step carved into `work-ticket` (step 4) that names
Shuyi Crew takes that form, or doesn't name it.

The placement of each ticket below comes from a read-only design review
of 2026-12-03 (three surveys, a design, an adversarial check against the
files), which sorted each studio ticket into Shuyi Crew, the engine, or
both. Check each line against the ticket file before acting on it: the
tickets may have changed since.

**Move to Shuyi Crew** (their numbers kept, as the engine kept
1119–1150 from the game):

| Ticket | What | Cut out of it, or changed, on the way |
| ------ | ---- | ------------------------------------- |
| 3701 | the pure planner | crate `shuyi-crew-plan`; its engine blockers 3568 (done) and 3569 dropped; it reads conflicts through the engine's `tickets conflicts` command when the host offers it |
| 3703 | live state, claims, watcher | the pre-commit claim hook in the engine's `scripts/git-hooks/` is cut (it would make the engine run Shuyi Crew); the playtest history's move goes to 3707; its blocker 3572 becomes a note: Shuyi Crew may read the engine's claims through a command later; its state moves to Shuyi Crew's own places (*In*: `refs/shuyi-crew/claims/res/<h>`, `<git common dir>/shuyi-crew/journal.jsonl`) |
| 3704 | `land`, a local merge queue | its checks and regeneration steps come from the host's config, and so does every engine-specific step: assigning the contract and pack `VERSION` and its `versions.json` line (ADR-0150), renumbering an ADR and its links, re-blessing goldens. The copy turns each into a command `shuyi-crew.ron` names (`land: (renumber, regenerate, bless, checks)`), and its tests use a temporary repository with a host config of its own, never the engine's `VERSION`. The engine's commands for those steps are asked of the engine as a request when Shuyi Crew's 0002 plans the engine; blocker 3564 (done) dropped; its land ref is `refs/shuyi-crew/land` |
| 3705 | `status`, the charter, the refusal | `shuyi://status` in the engine's MCP is cut: the mod shows status; blockers 3516 and 3917 become `engine#3516` and `engine#3917` |
| 3706 | context packs | engine sections come from engine commands (`shuyi docs`); blocker 3513 becomes `engine#3513` |
| 3708 | the conductor | its step that edits the engine's `AGENTS.md` is cut |
| 3709, 3710, 3712, 3715 | a project's items, design, questions by level, taste memory | the control level lives in `shuyi-crew.ron`, not the engine's `shuyi.ron` (3710's title and its `direction:` field change to match); every step, criterion and test of 3709 and 3710 that changes `shuyi new`, `shuyi check` or `shuyi.ron` is cut, and each copy gains a last step instead: "file the engine's half as a request (`AGENTS.md`, *Sibling repositories*) once this format is settled: `shuyi new` writes these folders and `shuyi-crew.ron` when asked, and `shuyi check` lints them". The engine has no ticket for it until then, as it never waits on Shuyi Crew |
| 3714 | evidence per acceptance line, the validator | the engine-ticket check reads the engine's existing commands |
| 3717 | the long-horizon eval with real agents | blockers 3716, 2525 and 3433 become `engine#` ids; it runs in Shuyi Crew's scheduled CI or locally, on the brief and grader of engine 3716; the engine's CI never runs it |
| 3718 | Parked: the app | still parked: only Nick unparks it |
| 3719 | a game's conductor | names `engine#3711`, `engine#3713` and `engine#3741`; its Shuyi half becomes a request later |
| 3720, 3732, 3736, 3737, 3739, 3742 | stacked items, the loop, question trees, a goal to tickets, protocols checked, the loop learns | 3736 and 3737 name `engine#3735`; 3739 drops its blocker 3738 and its use of 3738's `check_invariant` (in `shuyi-core`, an engine crate Shuyi Crew may not depend on): its harness searches the interleavings itself, in its own crate, or with an outside crate whose license passes ADR-0002 §8 (checked and named in the ticket); 3742's blocker 3733 becomes Shuyi Crew's 0003 |
| 3721 | research: harness plugins and mods | the mod's research, `nick_input: sign-off` kept |
| 3730 | say, reply, inbox | its step that replaces the `work-ticket` skill's §2–§3 is cut: the engine's skill stays the protocol, and may say "if Shuyi Crew is installed" |
| 3731 | hooks deliver messages | the hooks ship in the mod, never in the engine's tracked `.claude/settings.json` |
| 3751 | a ticket that waits on the user | the planner's part moves; the `work-ticket` step that prepares a decision before asking is carved (step 4) |
| 3752 | a landing reaches the runs that wait | moves without the `reference-transaction` hook in the engine's `scripts/git-hooks/` (cut); the `waits` kind and the `Waits on: #N` PR-body line in `work-ticket` §2–§3 are carved (step 4) |
| 3768 | the watch of the harnesses' release notes | its blocker 3757 is done by then and dropped; its mention of 3717 stays a Crew id |
| 3766 | research: the free tools beside Shuyi Crew (Beads, Gas Town, Freehand) | its report goes to Shuyi Crew's `docs/research/`; its mention of 3711 becomes `engine#3711` |

**Deleted here as replaced:** 3702 (the engine's ticket commands plan
with `shuyi-work`): Shuyi Crew plans the engine through the engine's own
commands instead (3757's `shuyi-crew.ron` profile).

**Stay in the engine, rewritten:**
- 3707 (answers with a ref, a digest and `--since`) is engine contract
  work: its blocker 3705 is dropped, and it takes 3703's move of the
  playtest history to `<git common dir>/shuyi/playtest/`.
- 3711 (a game's footprints from its asset graph) becomes an engine
  command with an engine-owned schema (`shuyi footprint --json`), useful
  to any planner; its blocker 3709 is dropped.
- 3733 keeps its engine half, the `agents:` frontmatter key in the ticket
  lint and `tickets/TEMPLATE.md`; the cap is Shuyi Crew's 0003 (3757).

**Stay in the engine as they are:** 3716 (built on the engine's eval
grader, `crates/xtask/src/eval/`), 3735, 3738, 3740, 3741 (its
`shuyi-guard` guards this repository's own git through the engine's
tracked hook), 3743, 3754 and 3755 (the engine's own `cargo xtask
tickets peers` and `cargo xtask fix`), and every 37xx ticket that isn't
studio work (3723–3726, 3728, 3734, 3744–3750).

**Engine tickets that name moved ones in their text** (found
2026-12-03; 3756's lint finds the rest once `tools/moved-tickets.ron`
lists the moved ids): 2525 (3717), 3433 (3717), 3513 (3706), 3917 (3705
and 3706), 3526 (3718), 3569 (3701), 3571 (3730 and 3704), 3572 (3739
and 3703), 3754 (3730, 3731 and 3751), 3755 (3730 and 3752). No open engine ticket outside the moved set has a moved id in
its `blocked_by` but 3707 and 3711 (rewritten above). The game names
none of them: `gh search code --repo ibasho-corp/visions-of-shuyi
"engine#37"` found only `engine#3728`, which stays (game at engine
revision `81ff016f`, 2026-12-03).

## Nick input

None.

## Scope

**In:**
- A PR in `ibasho-corp/shuyi-crew` that adds the moved tickets to its
  `tickets/open/`, each with a header note: "Moved from Shuyi Engine on
  <date> (engine ticket 3758). `shuyi work` reads `shuyi-crew`;
  `crates/work` reads `crates/shuyi-crew-plan`; an engine ticket is
  `engine#NNNN`." Each file's text is unchanged but for that note, its
  `blocked_by` (engine ids as `engine#NNNN`, or dropped as the table
  says), the cuts in the table, and two changes made in every copy:
  - **Staged until the move lands:** each copy's `blocked_by` gains
    `engine#3758`, so Shuyi Crew's own work selection holds every copy
    until this ticket is done here: from the seed on, its `work-ticket`
    skill starts no ticket with an `engine#` blocker that isn't in the
    engine's `tickets/done/` (3757), and later its lint (0001) and
    planner do the same.
    The engine PR's merge is the activation; nothing else to do. If the
    move is abandoned, the withdrawal is a PR in Shuyi Crew that deletes
    the copies, and the engine's files stay as they are;
  - **State:** each `refs/shuyi/…` becomes `refs/shuyi-crew/…`, and each
    `<git common dir>/shuyi/…` becomes `<git common dir>/shuyi-crew/…`
    (3703, 3704, 3709 and 3730 have them), so Shuyi Crew never writes
    the engine's state (ADR-0210);
  - **Checks:** a criterion or test that names an engine-only gate
    (`cargo xtask check-layers`, `tools/layers.ron`, the book, the skill
    pack, the `run-gates` skill, the engine's golden tables) is
    rewritten to the Shuyi Crew check that holds the same property (the
    planner's purity: 3757's clippy bans on `shuyi-crew-plan`; the
    rest: Shuyi Crew's CI), or dropped with a line saying why.
- In the engine, after that PR has merged:
  - the moved files and 3702 deleted from `tickets/open/`;
  - each moved id in `tools/moved-tickets.ron` as `"NNNN": "crew"`
    and 3702 as `"3702": "retired"` (its id must read as gone, and has
    no `crew#` form: the lint says to drop it);
  - 3707, 3711 and 3733 rewritten as above;
  - the text of every open engine ticket that names a moved id
    rewritten: the id becomes `crew#NNNN`, and an "Either order with
    NNNN" clause on a moved ticket is cut, or rewritten so the engine
    ticket stands alone (the engine never waits on Shuyi Crew);
  - a new engine ticket (the `write-ticket` skill) for the carved skill
    halves of 3751 and 3752: the `waits` kind in the `work-ticket`
    skill's §2–§3, the `Waits on: #N` PR-body line and its lint check,
    a waiting session checking on each wake whether what it waits on
    merged, and the step that prepares a `decision` or `setup` ticket's
    question before asking. Skill text and a lint check only, nothing
    that runs Shuyi Crew. **Not twice:** an engine ticket for the
    `Waits on: #N` line and the wake already exists, in `tickets/open/`
    or `tickets/done/` (one was being written on 2026-12-04 as the
    "session that waits on another's PR is woken when it merges"
    ticket, in its own PR). Find it (`grep -rln "Waits on: #" tickets`),
    and the carve then covers only what that ticket doesn't, or nothing,
    and names it instead;
  - a row in `tickets/README.md`'s id table: "37xx ids listed in
    `tools/moved-tickets.ron` moved to Shuyi Crew on <date> (3758)";
  - `docs/ROADMAP.md`'s list of the studio's tickets points at Shuyi
    Crew's repository; the generated part (the marks and the list *Left
    before the release*) is left to the adr-index bot, which rewrites it
    on `main` after the merge (3906).

**Out (do not do):**
- Moving any engine code, skill or data file (`tools/resources.ron`,
  `tools/vocabulary.ron`, `crates/xtask/src/tickets/`, `ids.rs`,
  `crates/cli/src/refs.rs`): they stay the engine's and keep changing
  here (3566, 3569, 3571, 3572). Shuyi Crew writes its own and may copy
  a file without its history, with a line saying where from.
- Moving tickets into `tickets/done/`, or renumbering them.
- Editing ADRs, research reports, done tickets or
  `docs/decisions.md`'s past entries: they are history, and say what
  was planned then.
- Working any moved ticket.
- Reverting the move by hand. Once this ticket's engine PR merges,
  Shuyi Crew's copies are the truth; a move back is a new ticket that
  runs these same steps the other way (copy, sync, delete there, and
  drop the ids from `tools/moved-tickets.ron`), never a revert that
  leaves open copies in both repositories.

**Estimated size:** about 900 lines (code 0, tests 50, docs 850; the
ticket edits and the new ticket; the deleted files are not counted).

## Implementation steps

1. Clone `ibasho-corp/shuyi-crew` into the session's scratchpad. For
   each moved ticket, copy the file from this branch (the current text,
   not the 2026-12-03 one) and apply the header note, the `blocked_by`
   changes, the cuts from the table and the two changes in *In*. Open
   the PR there, titled "Tickets 3701–3752: the studio's tickets move
   here from Shuyi Engine", and write in its body the engine commit the
   copies were taken from (the first **synced commit**); once its CI passes, merge it (a ticket-only
   PR in our own repository) and note its link. **The engine's copy
   stays the truth until this ticket's engine PR merges;** from then on
   Shuyi Crew's copy is.
2. Before deleting, catch what changed meanwhile: `git diff <synced
   commit> origin/main -- <the moved files>`. Carry each change into
   Shuyi Crew's copy by a PR there, write in that PR's body the
   `origin/main` commit it brings the copies up to, and that commit
   becomes the synced commit. Do this again after any merge of `main`
   into this branch, until the diff from the synced commit to this
   branch's base is empty. Then fill `tools/moved-tickets.ron` and
   delete the moved files and 3702 from `tickets/open/`.
3. Run `cargo xtask ticket-lint`: 3756's rule now lists every open
   ticket that names a moved id bare. Rewrite each, starting with the
   list in *Context*. Rewrite 3707, 3711 and 3733 as *Context* says.
4. Find the engine ticket that already carries the `Waits on: #N`
   line (*In*, **Not twice**). Write a carved ticket with `cargo xtask
   next-id ticket 37` and the `write-ticket` skill only for what it
   doesn't cover; name it, or that ticket, in the moved 3751's and 3752's copies
   in Shuyi Crew (a follow-up PR there, or before step 1's merge).
5. `tickets/README.md` and `docs/ROADMAP.md` as *In* says.
6. Check that the two sides agree with a one-off script (in the
   scratchpad): every id in `tools/moved-tickets.ron` but 3702 has a
   file in Shuyi Crew's `tickets/open/` and none in this repository's
   `tickets/`; paste the command and its output in the completion
   notes.

## Acceptance criteria

- [x] Shuyi Crew's `tickets/open/` holds every moved ticket, each with
      the header note; the PR's link is in the completion notes.
- [x] No moved id, and not 3702, has a file in the engine's `tickets/`.
- [x] `tools/moved-tickets.ron` lists every moved id and 3702.
- [x] The step 6 script's output shows both sides agree, and step
      2's diff from the last synced commit to this PR's base is empty
      (the synced commit, command and output in the completion notes).
- [x] No moved copy in Shuyi Crew names `refs/shuyi/` or
      `<git common dir>/shuyi/`, nor `shuyi new`, `shuyi.ron`,
      `check-layers` or `shuyi-core` as its own work (a grep over its
      `tickets/open/`, output in the completion notes).
- [x] `cargo xtask ticket-lint` passes, with 3756's bare-moved-id rule
      over every open ticket.
- [x] 3707, 3711 and 3733 no longer have a moved id in `blocked_by`,
      and 3733 keeps only the `agents:` key.
- [x] The engine half of 3751 and 3752 has one ticket: the one that
      already carries the `Waits on: #N` line, plus a carved ticket only
      for what it leaves out; each names 3751 and 3752 as `crew#3751`
      and `crew#3752`.
- [x] No engine skill, hook or workflow names `shuyi work` as something
      a step must run (`grep -rn "shuyi work" .claude/skills skills
      scripts .github`; output in the completion notes).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None new in code: 3756's lint and guard tests cover the rules. The
  step 6 script is the check that the move is whole.

## Completion notes

The studio's 27 tickets are in Shuyi Crew's `tickets/open/`, merged by
[ibasho-corp/shuyi-crew#1](https://github.com/ibasho-corp/shuyi-crew/pull/1)
(squash `85dcbef`, its CI green: lint, clippy, test on Windows, Linux
and macOS, no-std). The copies were taken from the engine's
`e001c9adebe78bc824eb39d9ec722e125b381634`, the **synced commit**. Here
they are deleted with 3702, and `tools/moved-tickets.ron` lists the 27 as
`"crew"` and 3702 as `"retired"`.

Each copy has:
- the header note;
- `blocked_by` with engine ids as `engine#NNNN` (dropped where the table
  says), plus `engine#3758`;
- its state under `refs/shuyi-crew/` and `<git common dir>/shuyi-crew/`;
- the engine's book, skill-pack and guides criteria dropped with a line
  saying why, and the `run-gates` line turned into Shuyi Crew's checks;
- the cuts of the table.

Three subagents made the per-ticket cuts, one group of tickets each,
from one brief. I made 3751's and 3752's myself and reviewed the diffs.

**Step 2**, after the Crew PR merged, against `origin/main` at
`ec65a881c` (which brought only the index bot's refresh):

```text
git diff --stat e001c9adebe78bc824eb39d9ec722e125b381634 origin/main -- <the 28 files>
(no output)
```

**Step 6** (`agree.py` in the session's scratchpad: each id of
`tools/moved-tickets.ron` against Shuyi Crew's `tickets/open/`, read with
`gh api repos/ibasho-corp/shuyi-crew/contents/tickets/open --jq
'.[].name'`, and against the engine's `tickets/open/` and `done/`):

```text
3701 crew     crew:1 engine:0 ok
3702 retired  crew:0 engine:0 ok
3703 crew     crew:1 engine:0 ok
… (one line per id, all ok)
3768 crew     crew:1 engine:0 ok
28 ids, 27 moved, 0 mismatches
```

**The copies' grep**, on Shuyi Crew's `main` after the merge:
`grep -n "refs/shuyi/\|git common dir>/shuyi/\|shuyi new\|shuyi\.ron\|check-layers\|shuyi-core" tickets/open/37*.md`.
No hit for `refs/shuyi/`, `<git common dir>/shuyi/`, `shuyi.ron` or
`check-layers`. The 11 hits for `shuyi new` and `shuyi-core` are each an
*Out* line, or a line that files the engine's half as a request (3709,
3710, 3714, 3719, 3721, 3731, 3739). None is the ticket's own work.

**`grep -rn "shuyi work" .claude/skills skills scripts .github`**: no
output (exit 1).

**Rewritten in the engine:**
- **3707** drops its blocker 3705 and takes the playtest history's move
  to `<git common dir>/shuyi/playtest/` (title, step 4, a criterion, its
  size 1,400 to 1,500).
- **3711** becomes `shuyi footprint --json`, a `shuyi` command with an
  engine-owned schema, and drops its blocker 3709. It reports each
  piece's resources, not pair verdicts: a planner decides those, so its
  criteria read the footprints.
- **3733** keeps the `agents:` key: the lint, `tickets/README.md`,
  `TEMPLATE.md`, `write-ticket`, the research tickets, and the
  `work-ticket` skill's sub-agent limit, which is what the key tells a
  session without Shuyi Crew. The cap, the machine's measure, cargo's
  jobs split and the roles' table went to crew#0003. Its model pair is
  now `sonnet-5 / gpt-6.1-terra`, effort `medium`, about 300 lines.
- **Every open ticket the lint named** writes its moved ids `crew#NNNN`:
  2171, 2525, 3432, 3433, 3437, 3513, 3526, 3569, 3572, 3716, 3738, 3740,
  3755, 3760, 3765, 3914 and 3917.
- **Each clause that waited on a moved ticket** now stands alone ("…may
  …; nothing here waits on it"): 3437 (control level), 3572 (crew#3739),
  3716 (crew#3703's `rework` shape), 3738 (crew#3742, crew#3710,
  crew#3714; its title drops the acceptance check, now Shuyi Crew's),
  3740 (crew#3714), 3755 (crew#3730), 3914 (3702's retired plan, and a
  Shuyi Crew ticket instead of editing crew#3730 and crew#3731) and 3917.
- `tickets/README.md` has the id table's row. `docs/ROADMAP.md`'s
  north-star section links Shuyi Crew's `tickets/` and writes the moved
  ids `crew#NNNN`.

**The carve (step 4).** 3760 ("a merge wakes the sessions that wait")
already carries the `Waits on: #N` line, the session's own wait, the
wake and the lint's missed-wake warning. **3769** is new and takes what
3760 leaves out:
- the `waits` reply in the `work-ticket` skill's §2–§3;
- the step that prepares a `decision` or `setup` ticket's question
  before it is asked.

3769 names crew#3751 and crew#3752. 3760, carved from crew#3752 alone,
names crew#3752, and the two hold "Either order" clauses on each other.
The copies of crew#3751 and crew#3752 name `engine#3760` and
`engine#3769`.

Deviations:
- **The header note** gained one sentence: a bare id in a copy's text
  that is not a moved 37xx ticket nor one of Shuyi Crew's is the
  engine's, and so is an `ADR-NNNN`. Bare engine ids in the text stay
  bare; the table's `engine#` ids are written so.
- **Engine-only work in the copies** that the table doesn't name was cut
  by the same rule, and filed as "the engine's half, a request":
  - a step that writes an ADR amending ADR-0187 became a design page in
    Shuyi Crew's `docs/`;
  - additions to the engine's MCP (`shuyi://questions`) were cut;
  - the engine's pack skills (`shuyi-conduct`, `shuyi-worktrees`) became
    Shuyi Crew's own `conduct` skill;
  - edits to the engine's `retro`, `ask-nick` and `validate-ticket`
    skills, `conflict_report`, `tools/resources.ron` and
    `crates/cli/schemas/` were cut.
- **3739's harness** searches the interleavings itself, in its own crate:
  no outside crate, so no license to check.
- **3710's and 3714's "Either order with 3738"** moved to *Out*:
  `check_invariant` is in `shuyi-core`.
- **crew#0003 was edited** in the same Crew PR. Its *Out* said the rest
  of 3733 moved there, which 3758 contradicts. It now holds 3733's jobs
  split and roles' table, and the other side of crew#3705's clause.
- **`docs/README.md`'s studio row** no longer names `3701–3721` and
  `shuyi-work` (the lint doesn't read it, but it named moved tickets
  bare).
- **Nothing else moves.** At Nick's request, every open engine ticket was
  checked for studio work outside this block:
  - the `Engine: studio` milestone;
  - titles naming agents, sessions, harnesses, plugins, worktrees,
    claims or the studio;
  - tickets citing ADR-0187 or research 2923.

  Two kinds stay, by ADR-0210 §5:
  - the engine's own ticket and gate tools: 3569, 3572, 3740, 3743,
    3755, 3764, 3911–3914, 3920;
  - engine features a game uses without Shuyi Crew: 3485, 3488, 3491,
    3492 (`cargo shuyi turf` and the `shuyi-team` skill), 3738.
- **Its age** (written 2026-12-04, worked 2026-12-12): 3766 and 3768
  were already in the table, and since then only 3570, 3571, 2923, 3713,
  3735, 3741 and 3516 became done. Each stays `engine#NNNN` where it
  blocks a copy.

The game: `gh search code --repo ibasho-corp/visions-of-shuyi
"engine#37"` still finds only `engine#3728`, at the game's pin
`670e4f93`.

Coordinated: 3943 (told of the files; it answered nothing, no overlap)
Book: none, no public API, schema or book page changes; tickets and
docs only.
Skills: none, no schema, template, format or problem code changes; the
skill text changes are 3769's and 3733's to make.

Follow-ups: 3769
