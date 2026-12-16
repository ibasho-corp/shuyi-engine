---
id: "3913"
title: "Only Nick's decision or a follow-up of a listed ticket adds to 2005's `blocked_by`: each open blocker carries a `release:` reason the ticket lint checks"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4215"]
nick_input: decision
completed:
---

# 3913 — Only Nick's decision or a follow-up of a listed ticket adds to 2005's `blocked_by`

## Context

The retro of PRs #720–#830 (2026-12-04) found that the first release's
list grows faster than it drains, and mostly by agents' choices.
Between `6c9d3233` (the previous retro, #686) and `0839c3e5` (#830):

- 2005's `blocked_by` grew from **92 to 110** ids. Its open blockers
  went from **16 to 19**, although 15 PRs closed blockers. Each
  commit's diff of the list (`git log 6c9d3233..0839c3e5 --
  tickets/open/2005-the-first-release-on-crates-io.md`, then the
  `blocked_by` lines of each commit compared with its parent's):
  - #780 (3525, Nick's decision of 2026-12-01, *what 1.0 is for*):
    2139, 2231, 2359 and 3282;
  - #793 (2099's lint): 3563, 3567, 3568, 3583 and 3723;
  - #770 (3582): 3591, its follow-up;
  - #800 (2139): 2170, split off 2139 (`(not done: moved to 2170)`,
    `tickets/done/2139-parked-fixed-point-numbers-vectors-rects-and-an-arena.md:301`);
  - #804 (3518): 3284, a break it found
    (`tickets/done/3518-an-outside-module-tries-the-extension-api.md:304`);
  - #817 (3556): 3901, 3902, 3903 and 3904, its split;
  - #818: 3813, a game request Nick OK'd in chat;
  - #822 (3282): 3289, work its scope left out
    (`tickets/done/3282-draw-order-sort-keys-on-the-frames-items.md:182`).
- About 8 of the 18 trace to Nick's decisions: 2139, 2170, 2231, 2359
  and 3282 (12-01); 3567 and 3568 (named for the MVP on 11-28); 3813.
  The other ~10 were choices made by the session at hand: a follow-up
  filed as `MVP`, or a ticket the lint found outside the list.
- **2099's lint steers toward adding.** Its error for an open `MVP`
  ticket the list doesn't name says "add it to 2005's `blocked_by`, or
  give it the milestone it really has"
  (`crates/xtask/src/tickets/release.rs:74`). #793's lint found six
  such tickets: it added five to the list and moved one (3585) to
  `After MVP` (`tickets/done/2099-release-blockers-linted-and-listed.md:236`). Nothing
  asks why a ticket joins.
- **Nick's rules point the other way.** On 2026-12-01 he asked to
  "stay hyperfocused on shipping *something* to crates.io soon"
  (`docs/decisions.md:3080`), and ruled "Nothing joins the first
  release only to spare a later break" (`docs/decisions.md:3113`).
  On 2026-11-28 he said the backlog may grow (`docs/decisions.md:2990`):
  this ticket doesn't cap the backlog, only what the release waits for.
- **A decision's text was amended by a work PR.** #817 (3556, commit
  `2189c5a9`) added "then 3904 for its last two" inside Nick's 11-28
  decision (`docs/decisions.md:2988`; `git log -S'then 3904' --
  docs/decisions.md`). A lint that reads "a decision names the id"
  would take that line as Nick's.

So the release's list needs a reason per ticket, checked: either a
decision of Nick's that selects it for the release, or a follow-up of a
ticket already on the list. Anything else is a question for Nick, or a
milestone after the release.

**Nick's answer, 2026-12-14** (`docs/decisions.md`, *the default sound
waits for the game, sessions pick as before, and follow-ups join the
release on their own*). The retro of PRs #838–#941 found that agents
added 8 of the 9 tickets that joined 2005 in that window: 3916 (a
follow-up of 3906), 3933 to 3938 (3933 filed the other five as its
follow-ups) and 3952. Nick: "only follow ups of the cohort already
there can automatically join as blockers otherwise its my (Nick's)
decision". So the second reason is wider than a split: **a follow-up**
of a listed ticket, which that ticket names on its `Follow-ups:` line
or as its own split or `moved to` it (or, found after that
ticket was done, which names it in its own Context). 3289 and 3591, which
the readings below found to be follow-ups and not splits, pass with it.

**A mention is not a selection.** Decisions name tickets for many
reasons. The 11-28 tiers decision names 3563 as the ticket that writes
the tiers, and the same list item says "1 the MVP"
(`docs/decisions.md:2727`-`2731`). No word test can tell that from a
selection. So the lint reads only one fixed sentence: `2005 waits for`
followed by the ids, up to the sentence's end. The 12-01 decision
already has one, naming 2139, 2231, 2359 and 3282 after those words
(`docs/decisions.md:3141`). Others select in words the lint can't read.
The 11-28 *first release's guards* say "each of these is an MVP ticket,
and 2005 waits for it", over a list (`docs/decisions.md:2525`-`2538`).
The same section says "The friction tickets 3518 files that break the
API go in 2005's `blocked_by` too" (`:2540`), a class.

**How the rule reads this retro's own additions.** The ticket-only PR
that files this ticket adds 3905, 3906, 2172, 3761, 3907, 2877, 2173
and 3580 to 2005's `blocked_by`: Nick picked the retro's first tier on
2026-12-04. Under this ticket each of them reads `release: decision
2026-12-04`. That passes only if `docs/decisions.md` has a
`## 2026-12-04: …` section whose `2005 waits for` sentence lists each of
the eight, written by the same commit as its heading (step 5). No such
section exists on the branch that files this ticket. If that PR records no such
section, the lint refuses all eight, and this ticket's PR records
Nick's answer first (*Nick input*). None of the eight is a split.

**How it reads the 19 open blockers today** (checked by hand on
`0839c3e5`; the PR runs the lint and trusts it over this list):

- selected by a `2005 waits for` sentence: 2359 (12-01);
- selected in words, so step 7 writes the sentence: 2035, 2786, 2843,
  2847, 3511 and 3512 (the 11-28 guards' list), and 3284 (the same
  section's class: 3518 filed it as a break of the API,
  `tickets/done/3518-an-outside-module-tries-the-extension-api.md:304`);
- named but not selected: 3563 (the tiers decision above);
- a split: 3901, 3902 and 3903 (of 3556:
  `tickets/done/3556-every-growable-type-moved-before-release.md:326`),
  3904 (the same paragraph, and not the 11-28 line #817 wrote), and
  3723 (of 3467: `(not done: moved to 3723`,
  `tickets/done/3467-session-answers-only-whats-new.md:168`);
- a follow-up: 3289 (`Follow-ups: 3289` in 3282's notes) and 3591
  (in 3582's), which pass under Nick's answer of 2026-12-14;
- neither: 3583 and 3560 (from the retro of 11-28, named in no
  decision), and 3529 (Nick's legal decision, which 2847 waits for,
  named in no decision either). These three and 3563 are asked (*Nick
  input*).

Related: 2099 (done) wrote the lint this extends. 3556's split is the
model of a legitimate split: its **Split** line said where, and its
notes name the four tickets.

## Nick input

**Decision:** once the lint exists, for each open ticket that 2005
waits for and that has neither a selection nor a follow-up as its
reason (four on 2026-12-14: 3529, 3560, 3563 and 3583; recount when the
PR runs), does it stay in the first release? Ask once, as one batched question
with the `ask-nick` skill. Give each ticket's one-line *what* and
size, and say why it joined (whose PR, and what it found). Recommend
keeping a ticket that fixes a gate or a break a game would feel. Show him, in the same question, the `2005 waits for` sentences step 7
transcribes from his earlier decisions, so he confirms them too. Record
the answer in `docs/decisions.md` as one dated section whose `2005 waits
for` sentence lists each ticket that stays. A ticket he drops gets the milestone `After MVP`,
leaves 2005's `blocked_by`, and loses its `release:` line.

**4215 comes first** (`blocked_by`). It asks Nick about all 15 process
blockers of 2005, the four above among them, and whether follow-ups
keep joining the release on their own (its Q2, revising
D-2026-12-14.3), after an outside review of 2026-12-16 found the
process outgrowing the product. Work this ticket as his answers say:
- **Q2 yes** (only his word adds to 2005): drop the `release:` field
  and its `follow-up of NNNN` form. The scope becomes one ticket-lint
  error in `crates/xtask/src/tickets/release.rs`: an id that 2005's
  `blocked_by` gains against the PR's base fails unless the same diff
  adds, under a dated `## YYYY-MM-DD:` section of `docs/decisions.md`, a
  `2005 waits for` sentence that names it. Keep 2099's reworded first
  error. This section is then settled by 4215's Q1: `nick_input` becomes
  `none`, and effort drops to medium.
- **Q2 no:** keep the ticket as written, minus the tickets 4215's Q1
  already settled.

## Scope

**In:**
- A new optional frontmatter field, `release:`, on any open ticket. It
  is **required** on every open ticket that 2005's `blocked_by` names.
  Two forms:
  - `release: decision YYYY-MM-DD`: a `## YYYY-MM-DD: …` section of
    `docs/decisions.md` **selects** the ticket: a sentence of it says
    `2005 waits for` and lists the id before the sentence ends. A
    mention elsewhere in the section, however worded, doesn't count.
    The lines of that sentence were written by Nick's decision (step 5);
  - `release: follow-up of NNNN`: NNNN was already in 2005's
    `blocked_by` (open or done) on the PR's base, and NNNN's ticket
    names this id on its `Follow-ups:` line, right after `moved to`, or
    in a paragraph or list item on NNNN's own split (Nick,
    2026-12-14; step 4 says which). A
    follow-up found after NNNN was done, which NNNN's notes can't name
    (3960 of 2010), passes instead when its own Context says `follow-up
    of NNNN`. The base rule keeps two new tickets from vouching for
    each other.
- New ticket-lint errors (`crates/xtask/src/tickets/release.rs`), each
  naming the file and the fix:
  - an open ticket 2005 waits for with no `release:`;
  - a `release:` in neither form;
  - a decision date with no section whose `2005 waits for` sentence
    lists the id; when the section names the id elsewhere, the error
    says it is named there but not selected;
  - a follow-up whose NNNN is the ticket's own id, wasn't on the base's
    list, or (open) doesn't name the id that way, or (done) is named
    neither by NNNN nor in the ticket's own Context;
  - a `release:` on an open ticket 2005 doesn't name (stale).
- 2099's first error, reworded so that changing the milestone comes
  first: "{path}: an open `MVP` ticket that 2005's `blocked_by` doesn't
  name: give it the milestone it really has (most tickets: `After
  MVP`); only a decision of Nick's or a follow-up of a ticket 2005 names
  adds it to 2005's `blocked_by`, with its `release:` reason". The
  second error (a blocker's blocker of another milestone) gets the same
  order.
- The `release:` lines written on every open blocker, by the readings
  in the Context, rechecked when the PR runs. Then the ones without a
  reason are settled by Nick's answer.
- Docs (the `document` skill): `tickets/README.md`'s frontmatter block
  gains the field; the `write-ticket` skill's *An `MVP` ticket goes in
  2005's `blocked_by`* says how a ticket joins. The `work-ticket` skill's
  split (§5) says a split's or a follow-up's tickets carry `release:
  follow-up of NNNN` when NNNN is on 2005's list.
  The two skills don't grow: each paragraph is rewritten in place, and
  3513 caps them (`tools/context-budget.ron`).

**Out (do not do):**
- Ranking tracks or deciding what sessions pick before the release:
  Nick's 2026-11-28 rule (*Nick picks the tickets*), and 3559's question.
- Capping the backlog, or the number of tickets in the release.
- Whether 3901–3904 stay in the release (ADR-0195 against the 12-01
  rule): they pass as follow-ups here. That question is Nick's, asked from
  the retro, not by this lint.
- Giving decisions ids (3917): the reason names a date.
- Capping the skills' bytes (3513): this ticket only keeps the two
  skills from growing.
- The roadmap's *Left before the release* block and its done marks.
- Done tickets: a `release:` line on one is never read.

**Estimated size:** about 1,200 lines (code 500, tests 550, docs 150),
counted from the steps and doubled. The `release:` lines are ticket
data, which `cargo xtask pr-size` leaves out.

**Split:** past 1,000 lines, split off step 5 (the blame check of a
decision's line) into a new ticket. This PR then accepts any `2005 waits
for` sentence of that date that lists the id, whoever wrote it, and the
Context's #817 case stays open until the new ticket lands.

## Implementation steps

1. **The field.** `crates/xtask/src/tickets.rs`: `TicketFields` gains
   `release: Option<String>` (`scalar_string(map, "release")`), with a
   doc comment naming this ticket.
2. **The reason.** In `crates/xtask/src/tickets/release.rs`:
   `enum Reason { Decision(String), FollowUp(String) }` and
   `parse_reason(&str) -> Result<Reason, String>`. Accept exactly
   `decision YYYY-MM-DD` (a real date) and `follow-up of NNNN` (four
   digits).
   Anything else is the "neither form" error, which quotes both forms.
3. **The decisions index.** `decision_sections(text) -> Vec<Section>`:
   for each `## YYYY-MM-DD: …` heading of `docs/decisions.md`, its date,
   its heading's line, its lines up to the next `## `, and its
   **selection**: the ids of each sentence that contains `2005 waits
   for`, read from those words to the sentence's end (a `.` followed by
   a space, a line end or the end of a list item). The sentence may wrap
   over lines; keep each id's line for step 5. "2005 waits for it" or a
   sentence ending in `:` before a list selects nothing. CRLF is read as
   LF. An id is a whole word: use the lint's four-digit test
   (`tickets.rs:954`), not a new one.
4. **The follow-up check.** `names_follow_up(text, id) -> bool`: true
   when `id` is a whole word on the file's `Follow-ups:` line (the
   completion notes' line the ticket lint already reads), right after
   `moved to` (`(not done: moved to 3723`), or in one of the paragraphs
   and list items of the file (split at blank lines and at `- ` items)
   that says `split` and names no other ticket as a split's parent
   (`split from NNNN`, `split off NNNN`). The word must describe the id
   itself: 2099's notes put 3583 and 3563 in the item that says "3723
   (split from 3467", so neither passes as a follow-up of 2099. Read NNNN's
   file from `open/` or `done/`. Before reading it, refuse a follow-up
   whose NNNN is the ticket's own id: a ticket's own heading ("# 3999 —
   split work") would otherwise pass as its own parent. When NNNN is
   done and doesn't name the id, `names_parent(text, nnnn)` reads the
   ticket's own `## Context` for `follow-up of NNNN` (whole word).
   Either way NNNN must be in 2005's `blocked_by` at the base, read once
   per run with `git show <base>:tickets/open/2005-…`, where `<base>` is
   `git merge-base HEAD origin/main` (on `main` itself, HEAD). Without
   git or the base, warn and skip this part, as step 5 does.
5. **The selecting sentence is Nick's, every line of it.** For a
   decision reason, run `git blame --porcelain docs/decisions.md` once
   per lint run, through the lint's `git` helper
   (`crates/xtask/src/tickets.rs:1419`). Check each line of the
   sentence that selects the id, from the line holding `2005 waits for`
   to the line holding the id, both included. A wrapped sentence may
   put the phrase and the id on different lines, and a later commit
   could add the phrase in front of an old line of ids. Each line passes
   when its commit is the one that wrote the section's heading. It also
   passes when the commit's summary is `[NNNN] …`, ticket NNNN has
   `nick_input: decision` or `type: decision` (a PR of the `ask-nick`
   skill), **and** ticket NNNN's file names, as a whole word, every id
   that line selects. A decision PR may add a selection only for the
   tickets its own decision covered, never for an unrelated id in an
   older section. One line that fails fails the selection. The error says: "{path}:
   `release: decision {date}`: line docs/decisions.md:{line} of the
   sentence that selects {id} was written by {commit summary}, not by
   Nick's decision; ask Nick (the `ask-nick` skill) or name a follow-up". Without git (a tarball), warn
   and skip this step: the CI `tickets` job has full history
   (`fetch-depth: 0`).
6. **The errors**: `check_reasons(tickets, decisions, blame, base_list) ->
   Vec<String>`, called from `check` beside `check_blockers`. The five
   errors are listed under *Scope*. Reword 2099's two messages as the
   Scope says, and update the tests that match their text.
7. **The data.** Write `release:` on every open ticket in 2005's
   `blocked_by`, as the lint reports. Where a past decision selects
   tickets only in words (a list under "2005 waits for it", or a class
   such as the friction tickets 3518 files), append one sentence `2005
   waits for NNNN, MMMM and KKKK.` to that section's rules. List only
   the ids its words already select. The completion notes give each
   transcribed id beside the decision's words that select it. These
   lines are this PR's, which step 5 accepts because 3913 is a decision
   ticket whose file then names every id they select. Nick confirms
   them in the question below. For the ones with no reason, ask Nick (*Nick input*)
   and apply his answer: a section whose `2005 waits for` sentence lists
   the ones that stay; for the ones dropped, `After MVP`, out of 2005's
   list. The adr-index bot rewrites the roadmap's list after the merge,
   and no PR does (3906).
8. **Docs**, as in the Scope: `tickets/README.md`'s frontmatter block
   (one line and two sentences), the `write-ticket` paragraph rewritten,
   and the `work-ticket` §5 sentence on a split.

## Acceptance criteria

- [ ] An open ticket in 2005's `blocked_by` with no `release:` fails the
      lint, naming the file and both forms.
- [ ] `release: decision 2026-12-01` passes on 2359 (in the 12-01
      `2005 waits for` sentence), and fails on 1120, which the section
      names but doesn't select. The error says "named, not selected".
- [ ] A section's "2005 waits for it:" over a list selects nothing; a
      list item that says "MVP" beside an id selects nothing (the 3563
      case).
- [ ] `release: follow-up of 3556` passes on 3901 (3556's notes name it
      in the paragraph that says "split"), `follow-up of 3282` passes on
      3289 (`Follow-ups: 3289`), and `follow-up of 3933` passes on 3934.
      `follow-up of 2099` fails on 3583 and 3563, which share a list
      item with "3723 (split from 3467" but weren't split by 2099.
- [ ] `release: follow-up of 2010` passes on 3960, whose Context says
      `follow-up of 2010` though 2010 (done) doesn't name it; the same
      Context line fails when the parent is open and doesn't name it.
- [ ] A follow-up of a ticket that isn't in 2005's `blocked_by` fails,
      and so does `release: follow-up of NNNN` on ticket NNNN itself,
      even when its heading says "split". Two tickets that one PR adds
      to the list and that name each other as follow-ups both fail:
      neither was on the base's list.
- [ ] A `2005 waits for` line added by a decision ticket's PR fails for
      an id that ticket's file doesn't name, and passes for one it does.
- [ ] A decision line written by a commit that isn't the section's own
      and isn't a decision ticket's PR fails, naming the line and the
      commit (the #817 case: 3904 as `decision 2026-11-28`).
- [ ] A selection wrapped over two lines fails when only its
      `2005 waits for` line comes from a commit that isn't a decision,
      though the id's line is Nick's; it fails the same way the other
      way round.
- [ ] A `release:` on an open ticket 2005 doesn't name fails as stale.
- [ ] 2099's error for an open `MVP` ticket outside the list offers
      the milestone first, then the two reasons.
- [ ] Every open ticket in 2005's `blocked_by` has a `release:` line
      that passes, or was dropped from the list by Nick's recorded
      answer.
- [ ] `tickets/README.md` and the two skills describe the field. The
      `write-ticket` and `work-ticket` skills are no larger in bytes
      than before this PR.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (the repository's own process).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`release.rs`): `parse_reason` on both forms, a bad date, a
  three-digit id and free text; `decision_sections` on two sections of
  one date, CRLF, a heading with no body, a selection sentence wrapped
  over two lines, "waits for it", and an id mentioned outside the
  sentence; `names_follow_up` on a split paragraph, a `moved to`
  criterion, a `Follow-ups:` line, an id named only in prose that says
  neither (fails), an id in an item that says `split from` another
  ticket (fails), and an id that is only part of a word (fails).
- Unit (`check_reasons`): each of the five errors from a small set of
  fake tickets, with a fake blame (its line, its commit and its
  summary) and no real git; a passing set gives no error. A wrapped
  selection whose phrase line, and then whose id line, is blamed to a
  commit that isn't a decision. A decision ticket's commit adding an id
  its file doesn't name. A follow-up naming the ticket's own id, with a
  heading that says "split". A done parent named only by the child's
  Context (passes), an open one (fails), and two new tickets naming each
  other with a fake base list that has neither (both fail).
- Integration: the lint passes on the repository after step 7.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
