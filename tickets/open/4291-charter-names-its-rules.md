---
id: "4291"
title: "The charter every worker gets names its rules one by one, each can be followed as printed, and a rule that is over can't stay in it"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4290"]
nick_input: none
completed:
---

# 4291 — The charter names its rules one by one

## Context

From the audit of 2026-12-22. `cargo xtask charter` (4046, done) prints the
standing rules that Shuyi Crew puts in every worker's starting pack and
prints again as the session works. It takes whole topics from
`tools/charter.ron`: `process`, `licenses`, `security` and `money`. On
2026-12-16 that was 113 rules in 8,011 bytes. Three things are wrong with
what it prints:

- **Lines nobody can follow.** It prints a rule's bold lead alone. At least
  11 of its lines carry no instruction, among them "The repository.", "If he
  picks A", "Four tiers", "The toolchain", "Hands-off mode", "The workaround
  stays", "A tool's wrong finding" and "2005 keeps three parts".
- **Rules that don't bind every ticket.** `tools/charter.ron` takes the
  `security` topic for "secrets, tokens and what an agent may run". None of
  the ten rules under it is about those: they are about the public demo,
  advisories and the CRA. `money` and `licenses` bring rules on Spine and
  other single subjects to every worker.
- **A rule that is over.** `D-2026-12-12.6` ("Now, a revision") is a stopgap
  "until Shuyi Crew publishes versions". It has, and the pin is a version
  (`docs/crew-pins.md`), but the rule has no `Revised by:`. It is printed
  beside `D-2026-12-12.7`, "Later, a version in `Cargo.toml`".

4046 chose topics because a rule had no other handle than its id and a list
of ids can go stale. A check can hold a list of ids, which it can't do for
"is this topic still about secrets".

**What it saves:** about 30 rules at about 180 bytes is 5.4 KB against
8.0 KB, a third less in each pack and each reprint (estimated). It reaches
only sessions started through Shuyi Crew. The gain that matters is rules a
worker can keep.

## Nick input

None. No rule of his changes. Which ones are repeated to a worker is
technical, and the whole list stays one command away.

## Scope

**In:**
- **`tools/charter.ron` becomes a list of rule ids**, each with a `//`
  comment on the line above saying why any ticket needs it. Choose those
  that bind a ticket whatever it is about, about 25 to 35: one ticket a PR,
  no unticketed work, parked work, no PR or issue on another project, who
  decides what, the licenses that may ship and what may never be copied, no
  paid service and nothing usage-priced, no telemetry, the gates.
- **`charter` prints each rule's `gist`** (4290's field: the lead, and the
  first sentence where the lead is a label), in the file's order. A line
  keeps the form ``- `D-…`: <text>``, which Shuyi Crew counts as a rule.
- **`charter --check` fails** an id no rule has, an id a later rule revises
  (naming that rule), an id with no comment, an id twice, and an answer over
  a cap. The cap is the measured size plus 10 %, in place of 10,240.
- **`D-2026-12-12.6` gets `Revised by: D-2026-12-12.7`.** `D-2026-12-20.1`
  says both "stand": that clause is the agent's own text, so correct it in
  the same PR to name `.7` alone. Nick's quoted words stay untouched.
- **Read the rules of the four topics once** for others that are finished
  one-offs. Mark one only where a later rule plainly replaces it, and list
  in the notes those that look over but have no later rule.
- **`ask-nick`'s recording step** gains a line: a new rule that binds every
  ticket is added to `tools/charter.ron`.
- `usage.txt`, `docs/ticket-commands.md`'s *charter* section, and the
  comment in `.github/workflows/ci.yml` beside *Check the charter's size*.

**Out (do not do):**
- The page `docs/standing-rules.md` and `cargo xtask rules`: 4290.
- How often Shuyi Crew prints the charter: its own repository's.
- Rewording a rule in `docs/decisions.md` so that it reads better alone.

## Implementation steps

1. Print today's charter, and mark each line: binds every ticket, binds
   some, or over. Put the counts in the notes.
2. In `charter.rs`, change `Charter` to `rules: Vec<String>`. `uncommented`
   reads ids in place of topics, and `render` looks each id up.
3. Replace the test that asks for more than 50 rules
   (`the_charter_of_this_repository_passes_its_check`) by one that asks that
   every id of the file is printed.
4. Write the new list, set the cap from the measured size, and fix
   `decisions.md`.
5. Check that Shuyi Crew's reader still counts the rules: `docs/crew-pins.md`
   says how to run the pinned release against this checkout.

## Acceptance criteria

- [ ] Every line of the charter states a rule a reader can keep without
      opening `decisions.md`: the notes hold the printed answer.
- [ ] **Guard:** `charter --check` (CI's `tickets` job) fails a fixture with
      a revised id, naming the rule that replaced it, and one with an
      unknown id.
- [ ] `D-2026-12-12.6` is on no page of rules in force, and `cargo xtask
      check-docs` passes.
- [ ] The notes give the charter's rules and bytes before and after.
- [ ] The answer's form is unchanged (`docs/ticket-commands.md`): a head
      line, a blank line, then one rule a line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`charter.rs`): the order, a revised id, an unknown id, an id twice,
  an id with no comment, the cap at its edge.
- The repository's own files pass `--check`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:` line
naming the tickets it leaves or saying `Follow-ups: none`.)*
