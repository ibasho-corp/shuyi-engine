---
name: write-ticket
description: Create a new ticket file in tickets/open/ using the repository template — for follow-ups found while working, bugs, or new features. Use whenever work is discovered that is outside the current ticket's scope, or when Nick or a user reports a problem.
---

# Write a ticket

Tickets must be good enough that a model from the recommended pair can complete
them without asking questions.

## Steps

1. **Pick the block** (`tickets/README.md`). New tickets use `20xx`
   onward by area; the moved `1119`–`1150` keep their numbers. Bugs go
   in the block of the area they are in.
2. **Pick the number** with `next-id`, from the branch that will open
   the PR (rename a `claude/…` branch first, if it is to be renamed): the
   next one in that block that neither `origin/main`, this checkout, an
   open PR nor a reservation has taken (tickets 2052, 3564). It never
   fills a gap, and it **reserves** the number for this branch's PR, as
   the ref `refs/shuyi/ids/ticket/NNNN` on `origin`, so no other session
   can take it. A ticket's follow-ups in one block take their numbers in
   one call (one call a block, as `--count` stays in its block):
   ```bash
   cargo xtask next-id ticket 22             # the block's two digits
   cargo xtask next-id ticket 22 --count 3   # three, one per line
   ```
   `--dry-run` only prints. The ticket lint fails a PR that adds a ticket
   whose number is neither on its base nor reserved for it, naming the
   command that fixes it: `cargo xtask next-id reserve ticket NNNN` (a
   number picked by hand, or a warning `not reserved: <reason>` when the
   push was refused). If it warns that `gh` couldn't list the open PRs,
   check them by hand (`gh pr list --state open --limit 1000`) before
   taking the number. It warns too of a PR with more files than `gh`
   lists (100): check that PR's tickets and ADRs by hand.
3. Copy `tickets/TEMPLATE.md` to `tickets/open/NNNN-short-kebab-title.md`.
   Keep the title to `AGENTS.md` rule 11. **The file name is a few words,
   not the title:** the path from the repository's root stays at 150
   characters or fewer, so the name at about 60. A game's Cargo checks
   this repository out on Windows under about 80 characters of its own,
   and libgit2 refuses a path over 260: one long name failed every
   Windows build of the game (ticket 2071). `cargo xtask ticket-lint`
   and `cargo xtask check-paths` fail a longer one.
4. **Fill in every section:**
   - **Model/effort:** copy one complete Claude/OpenAI pair and choose effort
     from `tickets/README.md`; never use a category or swap the pairs.
   - **Context:** why the ticket exists. Link the ADRs, the decisions,
     and the tickets it builds on (`game#NNNN` for the game's).
   - **Nick input:** `None.` / *Decision* / *Setup* (exact clicks) /
     *Sign-off*.
   - **Scope — in / out:** be explicit about what NOT to do.
   - **Implementation steps:** numbered and concrete, naming crates,
     files, types and functions.
   - **Acceptance criteria:** checkboxes, each objectively verifiable.
   - **Tests required.**
   - A bug in a dependency is fixed here: a workaround in our code, a
     local patch to a vendored file, or a backend doing the work
     itself. Never a PR or an issue on another project, and no step
     that waits on one (`AGENTS.md`, rule 12).
   - A new dependency names its license and how it was checked.
   - A new file format follows ADR-0007 (a `Format`, fuzz-style test,
     determinism fixture). The fixture is a row in its crate's golden
     table (`shuyi_assets::golden`, ticket 2116: the `state_hash` of what
     it decodes, named `<kind>: <format id>`), which CI's `determinism`
     job checks on wasm32 too. It joins the fuzz registry as
     `docs/formats.md`'s *Fuzzing* says (ADR-0172).
   - A ticket that would add code to the minimal template (a new
     `blank` game) puts the part in the engine instead, where every game
     gets it: `cargo xtask template-lines --check` caps that code
     (`tools/line-budget.ron`, ticket 2512).
   - A new public type follows ADR-0039 (2013): one that may grow is
     `#[non_exhaustive]` with a constructor that takes no two
     neighbouring numbers (ADR-0151), and a new field on such a type is
     additive. One left exhaustive is listed in `tools/exhaustive.ron`
     with its kind (`plain`, `closed` or `private`) and a `//` comment
     saying why it can't grow, both of which `cargo xtask api` checks
     (ADR-0209); a `private`
     type's constructors are held to ADR-0151 too (ADR-0195). Say which
     in the Scope.
5. **Keep it small:** one PR's worth, about 1,500 counted lines or fewer,
   as `cargo xtask pr-size` counts them (code, tests, docs and
   hand-written data; snapshots, golden tables, schemas, lock files,
   generated files and tickets left out). Split otherwise. A ticket that
   would have parts each able to stand alone is several tickets.
   - **Estimate it.** A `feature` or `infra` ticket of effort `high` or
     above has, in its Scope, a line
     `**Estimated size:** about 800 lines (code 400, tests 300, docs 100).`
     Count from the steps, then double it: estimates have run 2–2.5×
     short. The ticket lint fails such an open ticket without one.
   - **Name the split.** Past 1,000 estimated lines, add the size valve
     under it: `**Split:** past 900 lines, split off steps 6–8 (the
     cache) into a new ticket.` A number of lines and what goes. The
     lint fails a large estimate without one. Why: in the retro of
     2026-11-08, every ticket that wrote a valve split exactly there and
     merged within hours; those without one ran to 3,000 lines.
6. **Check the dependency chain** (below).
7. **Check the claims against the code** (below).
8. **A bug: look for the last time it was fixed** (below).
9. **The cold read**, last, when it pays (below): a fresh reader lists
   what it would have to ask, and each question is settled or written
   down.

## The cold read

"A model can finish it without asking" is tested, not hoped: the last
step of writing a ticket is the question pass's first moment (ticket
3735; the research report `docs/research/2925-skills-as-glue.md` §4).

**When it runs.** It costs a subagent, and the worker asks the same
questions again at pickup (`work-ticket` §0.4). In its own trial, none
of the 66 questions it raised on three tickets reached Nick, and 36 were
facts the linked files answered. So it runs where the ticket will be
read cold, long after you, by a reader with none of your context:
another session or harness works it later, **and** it is effort `high`
or above, a request from the game, or has a `nick_input` other than
`none`. Skip it for a follow-up this session
works next, a small mechanical ticket, and the tickets a `retro` files:
the worker's §0 pass covers them. Between those, judge: a product
question you can't settle yourself is worth one.

1. **Brief a fresh subagent** (not a fork: it must not know what you
   know), on a cheaper model if the harness offers one. Give it only
   the ticket's path and this brief:

   ```text
   Read <tickets/open/NNNN-….md> and the files it links (repository
   paths, ADRs, decisions, tickets), and nothing else. You will work
   this ticket next, with no one to ask. List every question you would
   have to ask to finish it: one line each, its kind (fact: the
   repository or the game can answer it; technical: a choice of how;
   product: Nick's, as the ask-nick skill lists; look: how something
   looks or feels), the questions it needs answered first, and the
   answer you would guess. Read the linked files before you list: a
   question they answer is not one. Don't answer from your own knowledge
   what a file would settle: say which file you'd read. Leave out how
   this repository works a ticket (gates, archiving, PRs): the
   work-ticket and run-gates skills say it.
   ```

   In the trial of 2026-12-04 (ticket 3735's notes), readers told only
   to name the file they would read raised 66 questions on three
   tickets: 36 were facts, most of them a file the ticket linked, and 4
   asked about the repository's own process. The last two sentences of
   the brief are why.

2. **Settle each line**, in this order, as `work-ticket` §0 does:
   - a **fact**: look it up (grep, `shuyi docs`, `tickets/done`, the
     game's repository) and write the answer into the ticket, citing
     where;
   - a question a **standing decision** covers (`docs/decisions.md`, an
     ADR): cite it in the ticket; never ask it;
   - a **technical** choice: decide it, and write it into the steps or
     the scope;
   - a **product** question, or one you can't settle now: an `open`
     line in the ticket's `## Open questions` (below), with your
     default. An open product line sets `nick_input: decision`;
   - a **look** question: an `open` line; the worker attaches a
     picture when it is asked (`work-ticket` §0).

   A line that doesn't hold (the ticket answers it, the reader missed
   it) is dropped; a line the ticket answers badly is fixed in the
   text.
3. **The section's format** is `tickets/README.md`'s *Open questions*:

   ```text
   ## Open questions

   - Q1 [fact] Does the game call `Grid::top_down`? | default: no | open
   - Q2 [product] (needs Q1) Does the game get it this release? | default: yes, behind a feature | open
   ```

   It goes after `## Nick input`. A settled line stays, with its answer
   folded into the text: it is the record of who settled what, and the
   ticket keeps it in `done/`. The ticket lint checks it (`cargo xtask
   ticket-lint`).
4. When a cold read ran, say in the PR body how many questions it
   raised, by kind, and how many are left open.

Why: the retro of 2026-11-08 found most deviations came from a ticket
that was wrong about the code, and a session that guesses an answer
writes code nobody asked for.

## A bug: look for the last time it was fixed

Before writing a bug, search `tickets/done` for the problem: its
symptom, its error text, the file or the type. `git log --oneline
--all -i --grep='<words>'` finds the commits too. When an earlier
ticket fixed the same problem, or one of its class, it came back:

- the **Context** names that ticket and says why its fix didn't hold:
  it fixed one instance of a class, it lived in prose, it ran only in
  CI, it was closed unreproduced, a new path went round it;
- the **Scope** fixes the class, not the new instance, and an
  **Acceptance** box names the guard that fails when it comes back
  anywhere in the class (`AGENTS.md` rule 14; how, and why, in
  `work-ticket` §3, *A fix closes the class*).

## Check the claims against the code

A ticket is trusted by the session that works it, so check each claim
it makes while you still know why you made it. Why: a retro of 46
tickets (2026-11-08) found most deviations came from a ticket that was
wrong about the code.

- **A claim about the game** ("the game builds no `X`", "nothing in the
  game must change", "game#NNNN waits only on this") is backed by a
  search of the game, cited in the ticket with the query and what it
  found:
  ```bash
  gh api repos/ibasho-corp/visions-of-shuyi/contents/shuyi-engine.rev --jq .content | base64 -d
  gh search code --repo ibasho-corp/visions-of-shuyi '<X>'
  ```
  Name the engine revision the game pins beside it. Why: 2388 said "the
  game builds no `RolePatterns`", which one search disproves, and #307
  had to add `RolePatterns::of`; 3090 said game#1170 waited only on it,
  and 1170 needed 2388 and 3096 too.
- **Each type or function the steps name** is grepped in
  `tickets/open` (`grep -rnw '<name>' tickets/open`), to find a ticket
  that plans the same thing. Name the other ticket, and settle which
  builds it (*Check the dependency chain*). Why: 3042 specified
  `release_all` and `forget_held`, which 2411 had planned too, and
  neither ticket named the other.
- **A ticket that loosens or tightens a validator or a format** searches
  the game's ADRs for the rule
  (`gh search code --repo ibasho-corp/visions-of-shuyi '<rule>' path:docs/adr`)
  and names the consequence for the game in its Scope (why: `work-ticket`
  §5, *"Nothing in the game must change" is earned*).
- **A ticket comes before its code.** A change with anything to decide
  gets its ticket before the code is written, not after. Acceptance
  values come from the requirement, never from pasting the code's
  output. Each bound or clamp the ticket changes gets an acceptance
  case that reaches it. Why: 3210 was written and closed inside #294;
  its case "23 lines at row 2" copied an off-by-one and contradicted
  its own "panels that already fit are painted as before". The fix
  took three PRs and about 212 lines for about 10.

## A request from the game

A request from Shuyi Crew is written the same way, its ticket there
named `crew#NNNN`.

Most engine work starts in the game: a game session found that it needs
the engine changed (the game's `engine-change` skill), often after an
engine-friction review (game ADR-0092). Such a ticket is written by a
session that knows the game well and the engine less, and worked by one
that may know only the engine. So it must stand on its own. Its
**Context** holds, in this order:

1. **The game ticket**, as `game#NNNN`, with a link
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/NNNN-….md`).
   The game ticket is not a blocker: don't put it in `blocked_by`
   unless the engine change really needs it done first.
2. **The job in one sentence**, as a player or a reader of the code
   would say it ("page a long line of text inside a panel with a
   picture beside it").
3. **The friction numbers**, copied from the row of the game's
   `docs/engine/friction.md`: the estimate, the measured lines, the
   ratio and the outcome. If the request didn't come from a friction
   review, say so ("no friction review: a missing feature").
4. **The generic shape**: the capability in the engine's words, never
   the game's. It names no class, unit, faction, chapter, character,
   story beat or game data id (`AGENTS.md` rule 4). "A text panel with a
   portrait slot and paged text", not "the dialogue box".
5. **An example from a game that isn't tactics** that would write the
   same code: a farming game's shopkeeper, a platformer's sign post.
   If you can't find one, it may belong in the tactics kit, or in the
   game; say which and why.

Its **Scope** says what changes for the game: whether the API breaks
(CI's `api` job finds it, and each break gets a `Breaking:` line in the
ticket's completion notes, ADR-0038 §6), and that the game's PR that
moves the pin follows this one. Its **Completion notes** will name that
game PR (`work-ticket` §5).

**A small change needs no ticket here.** A change of a few lines with
nothing to decide (a doc fix, a missing re-export, a typo in an error
message), made and merged by the same game session, uses the game's
ticket as its ticket: branch `game-NNNN-<slug>`, PR title `Game NNNN:
<what it does>`, and the PR body says the game ticket and that the
game's PR moving the pin follows it. Such a change never breaks the
API nor adds to it: the `api` job fails either under a `Game NNNN:`
title.

## A ticket-only PR

A PR that only writes or edits tickets (new tickets, a retro's batch, a
ticket's scope rewritten) is titled `Ticket NNNN: <what>`, or `Tickets
NNNN, MMMM and KKKK: <what>` (a range `NNNN-MMMM` too), on any branch,
`t<NNNN>-<slug>` included. It changes only `tickets/`, `docs/ROADMAP.md`
and `docs/decisions.md`, and each ticket it names stays in `open/`: the
lint fails it otherwise (`tickets/README.md`, *Pull requests*). The
pre-push hook has no title, so it reads a `t<NNNN>-` branch whose diff
stays in those paths, with NNNN open, as ticket-only too (ticket 3753):
no rename before the push. Never
title it `[NNNN] …`: that is the ticket's work, which moves it to
`done/`.

## Check the dependency chain

A ticket is picked up when every id in `blocked_by` is done, so a
missing id means a session starts work it can't finish.

- **Each open ticket the text names** is one of three things, and the
  ticket says which:
  - *needed first*: it goes in `blocked_by`;
  - *either order works*: the text says what to do in each case, in
    the words the ticket lint reads: "**Either order with NNNN:** if
    NNNN is done, …; if not, …". The PR that closes NNNN settles it
    (the `work-ticket` skill, §5);
  - *not this ticket's job*: it goes under **Out**.

  "Waits for NNNN", "until NNNN" and "once NNNN lands" are one of the
  first two: write a clause with both branches, or a blocker. Never
  leave them as prose.
- **A sibling's ticket is written with its repository's prefix**, in the
  text and in `blocked_by`: `"game#NNNN"` for the game's, `"crew#NNNN"`
  for Shuyi Crew's ([ADR-0214](../../../docs/adr/0214-crew-develops-the-engine.md)
  §4). Each is done when that repository's `main` has it in
  `tickets/done/`, read with `gh`. The game writes this repository's
  tickets `"engine#NNNN"`. The tickets that moved to Shuyi Crew kept their
  numbers and are listed in `tools/moved-tickets.ron`: an open ticket
  writes them `crew#NNNN`, and the ticket lint fails a bare one.
- **Write every handoff on both sides, in the same PR.** When this
  ticket leaves a piece of work to another open ticket, that ticket must
  name this one and say what it does if this one lands first. A piece is
  left by the *if not* branch of a clause ("if not, NNNN adds it"), by a
  part that waits for NNNN, or by an **Out** line saying NNNN does it.
  Write the other side in the same words: "**Either order with MMMM:**
  if MMMM is done, add …; if not, nothing to do (MMMM does it)". When
  nothing is left either way, it still says so ("if not, nothing to
  do").

  Here is why. A handoff written on one side only is lost when that side
  lands first. Its PR moves it to `done/`, and the other ticket's PR
  greps `tickets/open` (`work-ticket` §5), so it never finds it. 1134
  once left its `shuyi-net` skill's worked example to 1140 and 1145, and
  neither of them said so.

  `cargo xtask ticket-lint` fails a clause in an open ticket whose other
  open ticket never names it back (2027). It can't read an **Out** line,
  so check those yourself: open the ticket and find the piece in its
  scope.
- **An `MVP` ticket goes in 2005's `blocked_by`**, the first release's:
  the ticket lint fails an open `MVP` ticket it doesn't name, and an
  open ticket 2005 waits for, directly or through a blocker, whose
  milestone is neither `MVP` nor `"Engine: public"` (ticket 2099). The
  roadmap's list of what is left before the release then gains its row
  on `main`: the adr-index bot writes the list after the merge, and no PR
  edits it (ticket 3906).
- **A row in `docs/ROADMAP.md`** for the new ticket is written
  `| NNNN | <what> |`, with no mark. The `(done)` marks are never written
  in a PR: the adr-index bot writes them on `main` from `tickets/` after
  each merge (`cargo xtask roadmap`), the ticket lint warns on a row whose
  mark differs and fails one whose id is in neither folder (ticket 3514),
  and `check-docs` fails a PR that changes a row's mark (ticket 3906).
- **Look the other way too.** Search `tickets/open/` for tickets this one
  unblocks or makes wrong, and update them in the same PR.
- **Another repository's ids.** A game ticket is `game#NNNN`, in the
  text and in `blocked_by` (`"game#NNNN"`); the game writes ours
  `engine#NNNN`. A Shuyi Crew ticket is `crew#NNNN`: the tickets that
  moved there kept their numbers (`tools/moved-tickets.ron`), and the
  lint fails one written bare in an open ticket. If the engine change
  needs a game change, write that ticket in the game repository too,
  and link both ways.
- **A follow-up you can name now, write now**, instead of promising one
  for later. It is parked if its work is parked, and its `blocked_by`
  holds what it waits for.
- **Parked work.** A follow-up of a parked ticket is parked too: give it
  the `Parked:` title prefix and the note.
- **Doubt the new ticket's edges:** `cargo xtask tickets doubt <NNNN>`
  (ticket 3570) lists, warnings only, the backticked names it uses that
  another open ticket's steps create with no edge or clause between
  them, the names it creates that another ticket creates too, a blocker
  of whose work it names nothing, and a word the book's glossary calls
  otherwise. It reads a name as two things when two tickets put it
  under two qualifiers (`crash::add_session`), or in crates that can't
  see each other (ticket 3596). Settle each line that holds: a blocker,
  a clause, or the glossary's word. Many still don't (a name mentioned,
  two bare names for two things): on `main`, 6 of its 21 lines held the
  day it landed, and 6 of 17 after 3596.
- Run `cargo xtask ticket-lint`.
