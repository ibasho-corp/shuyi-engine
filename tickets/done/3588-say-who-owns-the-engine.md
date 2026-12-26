---
id: "3588"
title: The README says Nick owns the engine, wherever it is hosted
type: infra
milestone: MVP
tier: 1
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: []
nick_input: decision
completed: 2026-11-30
---

# 3588 — The README says Nick owns the engine, wherever it is hosted

## Context

Nick is moving this repository from his own account into a GitHub Team
organization of Ibasho Corp., the company that makes Visions of Shuyi,
because only a Team organization can ask GitHub for more Actions
concurrency. The engine stays his (`docs/decisions.md`, 2026-11-30).
Before the move, the repository says so, so that hosting it in the
company's organization is never read as the company owning it.

## Nick input

**Decision:** recorded in `docs/decisions.md`, 2026-11-30: the engine
moves to Ibasho's organization and stays Nick's.

## Scope

**In:**
- A *Who owns it* section in the README's *License*.
- Nick's decision in `docs/decisions.md`.

**Out (do not do):**
- Any change to `LICENSE-MIT` or `LICENSE-APACHE`: the copyright line
  stays in Nick's name, as it is.
- The repository's move itself, and the URLs it changes (Nick's
  walkthrough, outside this repository).

## Implementation steps

1. Add *Who owns it* under the README's *License*.
2. Record the decision in `docs/decisions.md`.

## Acceptance criteria

- [x] The README says who owns the engine, and that hosting it in
      Ibasho Corp.'s organization changes nothing about that or the
      licenses.
- [x] `docs/decisions.md` records Nick's words and the rules.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None: text only. `cargo xtask gates --fast` checks the ticket, the
  spelling and the links.

## Completion notes

- The README's *License* has a *Who owns it* section, and
  `docs/decisions.md` records the decision of 2026-11-30.
- Deviation: no `NOTICE` file, though the move's plan named one. Under
  Apache-2.0 §4(d), a work that has a `NOTICE` file obliges everyone who
  redistributes it, every game on the engine included, to ship its text.
  The statement lives in the README alone, which binds no one, and the
  one place a fact lives is the docs map's rule.
- The licenses are unchanged: `LICENSE-MIT`'s copyright line already
  names Nick.

Follow-ups: none
Book: none, nothing a game uses changed.
Skills: none, no schema, template, format or problem code changed.
