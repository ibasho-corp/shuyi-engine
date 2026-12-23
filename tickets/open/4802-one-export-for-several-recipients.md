---
id: "4802"
title: "One shuyi export makes the copies of several recipients, and CI's export check builds Hello, Grid twice instead of four times"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/export.rs", "crates/cli/src/export/recipient.rs", "crates/cli/schemas/**", "tools/export-check/**", "docs/contract.md"]
---

# 4802 — One `shuyi export` makes the copies of several recipients

## Context

`shuyi export <target> --release --recipient <id>` (ADR-0118, 3302) makes
the ordinary package, then one marked copy of it for that person. The
package is the same for every recipient (ADR-0118 §3), yet:

- `ExportInput.recipient` is one `Option<String>`, and `parse_args`
  (`crates/cli/src/contract/export.rs`:805) refuses a second
  `--recipient`. `export` (:428-533) runs the target check, the bake, the
  build, the packaging and the disclosure gate before it calls
  `recipient::overlay` (:514). A closed build for N people is N whole
  exports. Only `overlay` differs, and nothing in it depends on there
  being one recipient: it loads, checks and signs the ledger on each call.
- **CI pays for it on every leg.** `export.yml`'s Export step exports
  Hello, Grid once, `tools/export-check/ci.sh`:24 exports it again to
  compare `exposure-report.json`, and `recipient.sh`:39-42 exports it
  twice more, for `press-a` and `press-b`. Each of those two writes
  `dist/export/<target>/exposure-report.json` again from the same inputs,
  so `ci.sh`'s own repeat proves nothing they don't.

**What it is worth.** The step "Check the package" took up to 8.1 minutes
on Windows, 5.6 on macOS, 4.5 on Linux and 4.1 on the web (CI's own times,
the longest of the runs the audit of 2026-12-22 read). On the web that
step is three exports and the checks, so one export there is at most 4.1 /
3, about 1.4 minutes, and two are at most 2.7. That is an upper bound: cargo may
find the program built already. For a user, N recipients cost one export
and N copies. How long a repeat takes in a game's own checkout is not
measured.

## Nick input

None.

## Scope

**In:**
- `ci.sh` loses its plain repeat. The `diff` of the first
  `exposure-report.json` against the later one moves after `recipient.sh`:
  it stays the check that the same input gives the same package.
- `--recipient <id> [--label <text>]` may repeat. A `--label` belongs to
  the `--recipient` before it. One `--signing-key` signs for all.
- `ExportInput` gains `recipients`, a list of `{ recipient, label }`. The
  command line fills `recipient` and `label` for one, as today, and
  `recipients` for two or more. Both at once in one input is refused with
  `SH0001`.
- `ExportOutput` gains `recipients: Vec<RecipientCopy>`, filled when the
  list was asked. `recipient` stays filled for one.
- `recipient.sh` makes both copies with one command.
- ADR-0118 (its command line and §3), `docs/contract.md`'s *`export
  --recipient`*, the schemas in `crates/cli/schemas/`, the `shuyi-ship`
  skill and the book's *Closed builds* say so.

**The API is additive:** `ExportInput` and `ExportOutput` are
`#[non_exhaustive]`, and a new list type follows ADR-0039. No `Breaking:`
line.

**Out (do not do):**
- Signing the ledger once at the end. Each copy is entered and signed as
  it is made, so a failure half-way leaves a ledger that is right.
- Copies for several targets in one command.
- How the ledger is written and signed (4525 does it).
- What the marks are and how the detector reads them.

## Implementation steps

1. **Measure first.** Put a `date +%s` line round each export of `ci.sh`
   and `recipient.sh` in a draft PR, and write the seconds per leg in this
   ticket. Time one repeat export with nothing changed in a game's own
   checkout too: that is what each further recipient costs a user. Take
   the lines out before the merge. If a repeat takes under 10 seconds in
   both places, do step 2 only, and drop the list with the numbers as why.
2. `ci.sh`: drop line 24, and move the `diff` below `recipient.sh`.
   `$out/exposure-report.json` must be the one `recipient.sh` wrote, so
   check that its time or a marker changed: a `diff` of a file with itself
   would pass for ever.
3. `contract/export.rs`: `asked_of` returns a `Vec<Asked>`.
   `recipient::refuse` runs for each before anything is built, and an id
   given twice is refused there (ids that differ only in letter case too:
   they name one folder on Windows and macOS).
4. `export` calls `recipient::overlay` for each, in the order given, after
   the single build. When one fails, the error names it and the copies
   already made, which stay, each in the ledger.
5. The `--json` answer, the text for people and the schemas follow. A
   field added breaks nothing, so `contract::VERSION` stays (ADR-0150);
   follow `docs/contract.md`'s steps for a changed schema.
6. `recipient.sh`: one command with two recipients. It reads each copy's
   `code`, `build` and `overlay` from the list, with no tool the Steam
   Linux Runtime's image lacks. The comparison of the two `build` digests
   goes: one build makes them equal. The `diff` in `ci.sh` is what is
   left to prove the package is the same twice.

## Acceptance criteria

- [ ] CI's Export step and check export Hello, Grid twice on each leg
      (count "export: building and packaging" in the log), down from four.
- [ ] The two exposure reports `ci.sh` compares come from two builds, and
      the check fails when the second wasn't written by this run.
- [ ] Two recipients in one command give the same codes, `build` and
      `overlay` digests and ledger entries as two commands.
- [ ] A bad id, a repeated id, or two ids that differ only in case are
      refused before anything is built.
- [ ] When the second of three copies fails, the first copy and its ledger
      entry stay, the ledger verifies, and the third isn't made.
- [ ] `--recipient` once gives today's JSON, field for field.
- [ ] The minutes of "Check the package" per leg, before and after, are in
      the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `parse_args` for one, two and a misplaced `--label`; `asked_of`
  and `refuse` for a repeated id.
- Unit, beside the overlay tests of `export/recipient/tests.rs`: two
  recipients over one package, against two separate calls; a failure in
  the middle.
- Integration: CI's `export` job on every leg.

## Completion notes

*(Filled in by the session that completes the ticket.)*
