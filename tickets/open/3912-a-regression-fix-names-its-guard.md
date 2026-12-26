---
id: "3912"
title: "A fix of what an earlier change broke names its guard, whatever its type: a fixes field, and the ticket lint asks for a Guard line on it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3912 — A fix of what an earlier change broke names its guard, whatever its type

## Context

`AGENTS.md` hard rule 14 (ticket 3574, *A fixed problem stays fixed*)
asks every fix to cover its class and leave a guard, named on a `Guard:`
line in the completion notes. The ticket lint enforces that only for
`type: bug`:

- `crates/xtask/src/tickets/guard.rs:22–25`: `check_guard_line` returns
  `None` for any other type;
- `crates/xtask/src/tickets.rs:26` and `:133` say the same.

The retro of PRs #720–#830 (2026-12-04) found fixes typed `infra`
that went through with no `Guard:` line:

- **3586** (#772, *A Sonar batch's issue body stays under GitHub's
  limit*) fixed a regression. 3554 (#730) let a `"split": false` batch
  grow past GitHub's 65,536 characters, and the refused body stopped
  `-Apply` for every batch after it. The PR changes only
  `tools/sonar-triage/sonar-triage.ps1` and its README (`gh pr view 772
  --json files`). It adds no test, and its notes have no `Guard:` line
  (`grep -n Guard tickets/done/3586-*.md` finds only a runtime refusal in
  the script).
- **3587** (#755, *A mutant that eats memory fails as a mutant*) fixed a
  CI failure: three runs of `mutants (diff)` in a row lost their runner
  after 2286 (#734). Its fix covers the class (every test binary of the
  workflow runs under a memory cap). But nothing made it say so, and its
  notes have no `Guard:` line.

By contrast, **3596** (#810) is also `infra` and makes `tickets doubt`
more precise: nothing broke. A rule that asked a guard of every `infra`
ticket would catch it too, so the type alone is the wrong signal.

The signal is whether the ticket fixes something an earlier change
broke, or something that used to work. The `write-ticket` skill's *A bug:
look for the last time it was fixed* and the `work-ticket` skill's §5
(*A fixed bug names its guard*) only reach tickets someone typed `bug`.

## Nick input

None.

## Scope

**In:**

- **A `fixes:` field** in a ticket's frontmatter, optional: a list naming
  what broke the thing this ticket fixes. Each entry is this
  repository's ticket id (`"3554"`), a PR (`"#730"`) or a CI run
  (`"run 46445804783"`). `tickets/README.md`'s frontmatter block and
  `tickets/TEMPLATE.md` describe it. The lint fails a `fixes:` that isn't
  a list of strings, or names a ticket id that is in neither `open/` nor
  `done/`.
- **The guard rule widened:** `check_guard_line` asks for a `Guard:` line
  in a done ticket's completion notes when its type is `bug` **or** its
  `fixes:` is not empty. One function, `needs_guard(&TicketFields) -> bool`,
  decides this, and every reader of the rule calls it.
- **A warning for a fix typed otherwise:** on the PR's own tickets (the
  ones it adds to `open/` and the one it moves to `done/`). A ticket that
  is not `bug` and has no `fixes:` warns when one paragraph of its
  Context names a PR (`#NNN`), a CI run, or a done ticket, together with a
  word from a short list of failure words (`broke`, `breaks`, `red`,
  `regression`, `fails`, `failed`, `refused`, `refuses`, `died`, `lost`,
  `stops`, `stopped`, `panics`). The warning says: "this reads as a fix
  of what NNNN broke: type it `bug`, or add `fixes:` and a `Guard:` line".
  It stays a warning: the list is a heuristic.
- **The words written down:**
  - `AGENTS.md` rule 14: "the ticket lint asks for it on a `bug` and on
    any ticket with `fixes:`";
  - the `write-ticket` skill, *A bug: look for the last time it was
    fixed*: a fix of something an earlier change broke is `bug`, or
    carries `fixes:` naming that change;
  - the `work-ticket` skill §5's *A fixed bug names its guard*: the same.

  Then run `pwsh -File scripts/sync-agent-skills.ps1`.

**Out (do not do):**

- Retyping or editing done tickets. 3586 and 3587 stay as they are.
- A `fixes:` value required on every ticket.
- Checking that the guard ever failed: that is 3740's `Bites:` line.
- The game's ticket lint (its own `crates/xtask`). The game's copy of rule
  14 is the game's own ticket.

**Either order with 3740:** if 3740 is done, its `Bites:` warning goes
through `needs_guard`, so a done ticket with `fixes:` and a `Guard:` test
but no `Bites:` line warns too; if not, nothing to do (3740 calls
`needs_guard` when it lands).

**Either order with 3911:** if 3911 is done, the warning reads the
Context through its `section_lines(body, "Context")` and writes no scan
of its own; if not, it reads the Context with the scan `notes_lines`
uses, and 3911 moves it onto `section_lines` with the others.

## Implementation steps

1. `crates/xtask/src/tickets.rs`: `TicketFields` gets
   `fixes: Vec<String>`, read by a new `read_fixes` beside `read_touches`
   (about line 902), with the same error shape. Check each ticket-id
   entry against the known ids where the other cross-ticket checks run.
   Update the module doc (lines 20–27) and the field's doc (about line
   133).
2. `crates/xtask/src/tickets/guard.rs`: add `needs_guard`, and make
   `check_guard_line` return `None` only when `!needs_guard(..)`. Update
   the module doc and the error text: "a fix's completion notes name no
   guard".
3. A new `crates/xtask/src/tickets/guard/reads_as_fix.rs`, or a function
   in `guard.rs` if it stays short: the warning. Split the Context section
   into paragraphs, and look for a reference (a PR, a CI run, or a
   ticket id that is in `done/`) and a failure word as whole words. Reuse `has_phrase` and `named_ids` from `tickets.rs`.
   Call it from `check_prs_done_ticket` (about line 1243) and from the
   check of the PR's new open tickets.
4. Docs: `tickets/README.md` (the frontmatter block, about lines 88–103),
   `tickets/TEMPLATE.md` (the completion notes' sentence about `Guard:`),
   `AGENTS.md` rule 14, the two skills' sections above, then the skill
   sync.
5. Run the new warning over every done `infra` and `feature` ticket once
   (a test helper, not a command). Write in the completion notes how many
   it fires on, and which. If it fires on more than about one in ten,
   tighten the word list until it doesn't. Keep 3586's and 3587's Context
   firing, and 3596's not.

## Acceptance criteria

- [ ] A done `infra` ticket with `fixes: ["3554"]` and no `Guard:` line
      fails the lint. With `Guard: <test>` it passes, and with
      `Guard: none, <why>` it passes.
- [ ] A done `bug` ticket behaves as today (the existing `guard.rs` tests
      pass unchanged).
- [ ] A done `feature` or `infra` ticket without `fixes:` and without
      failure words in its Context needs no `Guard:` line.
- [ ] `fixes: "3554"` (not a list) and `fixes: ["9999"]` (an unknown
      id) each fail with a message naming the field.
- [ ] The warning fires on 3586's and 3587's Context as they are in
      `tickets/done`, and not on 3596's.
- [ ] The completion notes give how many done `infra` and `feature`
      tickets the warning fires on, out of how many.
- [ ] `AGENTS.md` rule 14, `tickets/README.md`, `tickets/TEMPLATE.md` and
      the `write-ticket` and `work-ticket` skills name `fixes:`, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`guard.rs`): `needs_guard` for each type with and without
  `fixes:`. `check_guard_line` on a done `infra` ticket with `fixes:`:
  - no line fails;
  - a named guard passes;
  - `Guard: none, <why>` passes;
  - `Guard: none` alone fails.
- Unit (`tickets.rs`): `read_fixes` with a list, a scalar, a list with a
  number, an unknown ticket id, a PR and a run.
- Unit (the warning):
  - a paragraph with `(#730)` and "refuses" fires;
  - a paragraph saying done ticket 3554 broke it (no PR, no run) fires;
  - the same words in two different paragraphs don't;
  - a `bug` ticket or one with `fixes:` never fires;
  - "red" inside "covered" doesn't fire (whole words).
- Integration: `real_repo_tickets_pass` still passes. A test reads
  `tickets/done/3586-*.md`, `3587-*.md` and `3596-*.md` and checks the
  warning fires on the first two only.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
