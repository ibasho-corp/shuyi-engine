---
id: "4287"
title: "A ticket that one of Nick's decisions holds is never offered as ready: the holds are data, and the ticket lint fails an open ticket that slips past one"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4287 — A ticket a decision holds is never offered as ready

## Context

`cargo xtask tickets ready` calls a ticket ready when it has `status:
todo`, no `Parked:` title, and every `blocked_by` id done
(`is_candidate`, `crates/xtask/src/tickets/ready.rs:68`, and the `why` at
`:155`). Nothing compares that with `docs/decisions.md`. A rule of Nick's
that holds work is copied by hand into titles, notes and `blocked_by`, and
a copy that was missed stays ready.

**It happened.** D-2026-12-16.3 holds the genre packs, and D-2026-12-21.3
repeats it ("The genre packs still wait"). The PR that recorded that
marked three pack roots, 2705, 2706 and 2721. The audit of 2026-12-22
found that 2736 (match-3), 2737 (card battle), 2763, 2765, 2767 and 2794
had `status: todo` and no open blocker, while each one's own note says
"genre packs moves to tier 2". About 14 more of the 56 tickets with that
note are held only by a blocker that will land while the rule still
stands: 2738, 2793 and 2795 through 2005, for example, and 2754, 2758 and
2759 through delve's pieces. The same audit parked several of them by
hand, which fixes the instances and not the class.

**The rules that hold work today** (`docs/decisions.md`):

| Rule | Tickets | Held by |
| --- | --- | --- |
| D-2026-12-16.3 | the genre packs, and the guides' planned directions (hex grids) | Nick unparks |
| D-2026-12-21.3 | 1119, 1120, 1121, 1122, 2104, 2123, 2124, 2185, 2186, 2187, 3610, 4164 | 2005 |
| D-2026-12-21.4 | 3101, 3102, 3103, 4101 | Nick unparks |
| D-2026-12-21.7 | 3601–3609, 2631–2638, 2741–2752, 2797, 3272 | 2618 and 2790 |
| D-2026-12-21.8 | 2108, 2153–2156, 2168, 2181, 2192, 2194, 2221, 2294, 4256 | 2005 |

**The last fixes of this class:** 3514 defined "ready", and 2059 made the
lint fail a ticket left `blocked` on done blockers, the opposite mistake.
Neither reads a decision.

The mechanism stays the one there is: a held ticket is `Parked:`, or it is
behind the ticket the rule names. The data file only checks that this was
done. `tickets ready`, `tickets graph` and Shuyi Crew need no change.

This is no rule about which ticket Nick works first: it records holds he
gave, and he lifts one by saying so.

## Nick input

None. The rules are his and are already recorded.

## Scope

**In:**
- **`tools/holds.ron`**, one entry a rule, with a comment at the top
  saying who writes it:
  ```ron
  [
      (rule: "D-2026-12-16.3", behind: [],
       tickets: ["2705-2738", "2753-2765", "2767-2770", "2772",
                 "2793-2796", "2798", "2121", "2740"],
       except: {}),
      (rule: "D-2026-12-21.3", behind: ["2005"], tickets: ["1119", …]),
  ]
  ```
  2798 (the large number) is held by this rule while 3614, a request of
  the game Wurmvor Idle, waits on it. That hold is Nick's to lift: the
  entry follows what he says, and until then 3614 waits.
  An empty `behind` means that only Nick lifts it. A range covers the open
  tickets in it; an id with no ticket inside a range is ignored.
- **`check_holds`** in a new `crates/xtask/src/tickets/holds.rs`, called by
  the ticket lint beside `check_decision_ids` (`tickets.rs:450`). For each
  open ticket an entry covers and doesn't except, it passes when:
  - its title starts with `Parked:`; or
  - with an empty `behind`, its `blocked_by` chain reaches an open parked
    ticket; or
  - with a `behind`, the chain reaches each id of it that is still open.

  Otherwise it fails: "D-2026-12-21.3 holds this ticket: add \"2005\" to
  its `blocked_by`, or park it".
- **The file is checked too.** An error for a rule that
  `docs/decisions.md` doesn't hold or that is marked **Revised by**
  (`decisions::Rule::revised_by`), for a single id in neither folder, and
  for an exception with no reason. A warning when every id of `behind` is
  done: the hold is over, delete the entry.
- **The five entries above**, and the tickets the lint then names: each is
  parked as `tickets/README.md`'s *Parked tickets* says, with a note
  citing the rule. Park the head of each chain; what is behind it needs no
  change.
- **The `ask-nick` skill**, *Recording the answer*, step 3: an answer that
  holds or frees work adds, edits or removes its entry in the same PR.

**Out (do not do):**
- Editing an older part of `docs/decisions.md` (the `ask-nick` skill
  forbids it): the ids live in the data file.
- 2120 (field of view) and 2119 (level generators): they are grid pieces,
  not a pack or a direction, and 2119 is tier 0.
- D-2026-12-01.6 and D-2026-12-01.7, which name 2604, 3237, 2363 and 2146
  as "after 1.0". They answered whether the first release waits on those
  tickets, and don't forbid starting them. No entry for them.
- Any ticket's scope, milestone or tier.

**Estimated size:** about 380 lines (code 150, tests 170, docs 60).
Ticket edits aren't counted.

## Implementation steps

1. `holds.rs`: the types (`deny_unknown_fields`), the range reader, and a
   pure `check(tickets, entries, rules) -> (errors, warnings)`. A missing
   file is an empty list, as `moved::read` does it.
2. Walk the chain with `release::open_by_id` and `release::blockers`, with
   a `seen` set. Sibling ids (`game#`, `crew#`) aren't followed.
3. Give `decisions.rs` a reader that returns the ids of the rules in
   force, beside `known_ids`.
4. Write the entries. Run `cargo xtask ticket-lint` and keep its list of
   failures for the notes: it is the proof that the guard finds the class.
5. Before parking a ticket, search the open tickets and, with
   `--game-repo`, the game's for one blocked by it. One that a game waits
   on is excepted with that reason, or its needed half is split off first,
   and never parked. 2794 was split so, and its time away is done; but
   3614, a game's request, waits on the rest too (2798, parked), whose
   hold is Nick's to lift.
6. Park the rest and run the lint again.
7. A row in `docs/README.md` for the file, and the skill, then
   `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] **Guard:** the ticket lint fails an open held ticket that is neither
      parked nor behind what the rule names, naming the rule and the fix
      (a unit test, and the list of step 4 in the notes).
- [ ] A hold met only through a chain of three tickets passes; the same
      chain with one link done fails.
- [ ] With `behind: ["2618", "2790"]`, a ticket behind only one of them
      fails while both are open, and passes when the other is done.
- [ ] An unknown rule, a revised rule, an unknown single id and an
      exception with no reason each fail, naming the entry.
- [ ] An entry whose `behind` ids are all done warns and holds nothing.
- [ ] `cargo xtask tickets ready` lists none of the ids the five entries
      cover, but for an exception (checked with `--json`, said in the
      notes).
- [ ] The completion notes have a `Guard:` line naming `check_holds`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`holds.rs`): each criterion above on made-up tickets; a range with
  a gap and with a done ticket in it; a `blocked_by` cycle; a parked
  ticket whose blockers are done.
- The checked-in file parses, and the lint passes on the repository.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
