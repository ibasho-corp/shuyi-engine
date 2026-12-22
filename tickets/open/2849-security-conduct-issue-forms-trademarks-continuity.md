---
id: "2849"
title: "The README's *The name* says what outside shuyi-* modules may imply"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3528", "3529"]
nick_input: none
completed:
---

# 2849 — The README's *The name* says what outside `shuyi-*` modules may imply

## Context

The name "Shuyi Engine" is not registered, and stays so
(`D-2026-10-14.10`, `D-2026-12-19.9`). The README's *The name*
(`README.md`, line 311 on) welcomes "made with Shuyi Engine" and asks a
fork to take its own name. Nothing says what a `shuyi-*` crate or module
by someone else may imply, and outside modules are planned (2526, 2552).

**From 3529 (done):** Nick chose "A few lines on outside modules"
(`D-2026-12-19.9`), with no lawyer (`D-2026-12-19.3`), and kept the
community files as decided on 2026-11-01 (`D-2026-12-19.7`): only a
short `SECURITY.md`, with the first release (2005); the code of conduct
and the issue forms stay with parked 1132. So this ticket, which
planned `SECURITY.md`, a code of conduct, issue forms, a PR template and
`TRADEMARKS.md`, now writes only those few lines.

## Nick input

None. Nick answered in 3529.

**Setup**, Nick's own click, optional: on the repository's main page,
the gear beside "About", add the topics `rust`, `game-engine`, `gamedev`
and `2d` (`D-2026-12-19.8`; `3d` joins them once the engine does 3D).
The session checks the result read-only
(`gh repo view ibasho-corp/shuyi-engine --json repositoryTopics`) and
writes it in the completion notes; it never changes the setting itself.

## Scope

**In:**
- A few lines in the README's *The name*, in plain words:
  - a crate or module by someone else may use a `shuyi-*` name, and
    says in its description that it is unofficial, not made or endorsed
    by the Shuyi Engine project;
  - "made with Shuyi Engine" and "for Shuyi Engine" are welcome;
  - the name isn't registered, and this is a request, not a legal
    claim.
- **Either order with 2526:** if 2526 is done, the lines state its
  naming rule from `docs/decisions.md` and link the README's "Naming
  your crate" paragraph; if not, nothing more (2526 adds its rule to
  *The name* when it records Nick's answer).
- **Either order with 2874:** if 2874 is done, the lines add the logo's
  terms: the logo in `brand/` may be shown unchanged to say a game or a
  tool is made with or for Shuyi Engine; it may not be altered, used as
  another product's logo, or used to suggest the project endorses
  something. If not, nothing more (2874 adds them here when it draws
  the logo).

**Out (do not do):**
- `SECURITY.md`: 2005, at the first release (`D-2026-11-01.10`,
  `D-2026-12-19.7`).
- The code of conduct, issue forms and PR template: 1132 (parked).
- A `TRADEMARKS.md` file, and registering the name (`D-2026-12-19.9`).
- The contribution policy, a DCO or a CLA: 1132 (parked), asked then
  (`D-2026-12-19.10`).
- `docs/continuity.md`: 2869.
- Any change to the repository's settings by an agent.

**Estimated size:** about 15 lines.

## Implementation steps

1. Write the lines in `README.md`'s *The name*, with the clauses with
   2526 and 2874.
2. Hand Nick the optional topics click, and check it read-only.

## Acceptance criteria

- [ ] The README's *The name* says an outside `shuyi-*` module says it
      is unofficial, welcomes "made with" and "for Shuyi Engine", and
      says the name isn't registered.
- [ ] The clauses with 2526 and 2874 are settled.
- [ ] The completion notes say whether the topics are set.
- [ ] The book's chapter is updated (2802), or the completion notes
      have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the link check and typos over `README.md`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
