---
id: "2889"
title: "The README says how the engine's code is made and checked, and what no one has done yet"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2889 — The README says how the engine's code is made and checked, and what no one has done yet

## Context

An outside review (2026-12-16) called code that no person reviews "a
real trust question for anyone adopting it". The README is the first
page an adopter reads. 2005 makes it each crate's `readme` on
crates.io, yet it says nothing about how the code is made. 2861's page,
whose *How it is built* section says it, waits for the launch decisions
(2859), and both are After MVP. 2859's question 2 covers the same
disclosure in launch posts, not in the release.

No person reads or reviews the code, by Nick's decision of 2026-12-16
(D-2026-12-16.1): the section says so plainly, as a choice, not a gap.

The facts the section states, each from its source:

- Coding agents write almost all the code: 924 of 1,002 commits carry a
  Claude `Co-Authored-By:` trailer at `91ee7e46e`. Nick decides the
  product and reviews no code (`AGENTS.md`, *Who decides what* and rule
  6).
- The checks every change passes: the tests, with property tests and
  golden hashes; clippy pedantic; `forbid(unsafe_code)` outside the
  platform backends; the float ban in the simulation crates
  (`tools/layers.ron`, ADR-0032); the public API and semver checks
  (ADR-0038); mutation testing of the changed code
  (`.github/workflows/mutants.yml`); fuzzing (ADR-0172); CodeQL; and
  SonarCloud.
- That no person reads or reviews the code, by decision
  (D-2026-12-16.1), and the checks stand in for it.
- What hasn't been done, each item with its ticket or decision: the
  weekly full mutation run has not finished (3553); and the legal
  stance on agent-written code: Nick chose a one-page policy and a
  check against pasted license text (`D-2026-12-19.4`), which 2847
  writes.

## Nick input

None. Nick settled the product question on 2026-12-16 (D-2026-12-16.1).

## Scope

**In:**
- One section in `README.md`, `## How the code is made and checked`,
  placed just above `## Working on the engine`, about 20 to 30 lines.
  **From 2843 (done):** the README is a front door of 148 lines, which
  2843 kept under 150, and its *Map of the repository* moved to
  `docs/repository.md`: say the section's facts in the README in as few
  lines as keep it near that size, and the rest in `docs/repository.md`.
  It states the facts above in plain sentences, with a link for each
  check (its ADR or workflow) and one link to CI's runs on `main`.
- **No numbers that go stale.** It says "almost all", not a count of
  commits or lines, and links SonarCloud's coverage rather than copying
  a figure.
- What *has not been done* is a short list, each item naming its
  ticket or decision, so the PR that closes that ticket finds the line.
- One sentence in `crates/shuyi/src/lib.rs`'s crate doc linking the
  section, for docs.rs.
- **Either order with 2861:** if 2861 is done, the section links its
  page's *How it is built* and both say the same about the gates and
  the limits; if not, nothing more to do (2861 links this section once
  its page exists).
- **Either order with 3553:** if 3553 is done, the mutation line says
  the full run finishes weekly and links it; if not, the line says it
  has not finished yet and names 3553 (3553 changes it when it lands).
- **From 3529 (done):** the legal line says the engine is free and open
  source, that agent-written code has a one-page policy and a check
  against pasted license text (2847), and links Nick's answer
  (`docs/decisions.md`, *2026-12-19: the legal stance*,
  `D-2026-12-19.4`).

**Out (do not do):**
- 2861's page, and launch posts (2859, 2865).
- The provenance ADR and the license-text check: 2847.
- Any comparison with another engine, and the words 2861 keeps out
  ("production-ready", "battle-tested" and the rest of its list).

## Implementation steps

1. Read D-2026-12-16.1 in `docs/decisions.md` and write the line on
   review to match it: no person reads or reviews the code.
2. Check each check's name and link against `.github/workflows/ci.yml`
   and the `run-gates` skill. Name only what runs today.
3. Write the section in `README.md` (the `document` skill; the README's
   row of `docs/README.md`).
4. Add the sentence to `crates/shuyi/src/lib.rs`, and run `cargo doc -p
   shuyi --no-deps` with `RUSTDOCFLAGS=-D warnings`.
5. Add the reverse clause to 3553 if it is still open ("the PR that
   closes this changes the README section's line").

## Acceptance criteria

- [ ] `README.md` has `## How the code is made and checked` directly
      above `## Working on the engine`.
- [ ] It says coding agents write almost all the code and that Nick
      reviews no code, linking `AGENTS.md`.
- [ ] It names each check listed in *Context*, each with a link, and
      links CI's runs on `main`.
- [ ] It lists what has not been done, each item with its ticket or
      decision id, and says no person reviews the code, citing
      D-2026-12-16.1.
- [ ] It holds no count of lines, commits or coverage.
- [ ] `crates/shuyi/src/lib.rs`'s crate doc links the section, and
      `cargo doc -p shuyi --no-deps` passes with `-D warnings`.
- [ ] 3553, if open, names this section in its Scope.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] The completion notes have a `Skills:` line saying why the skill
      pack doesn't change.
- [ ] `gates --fast` passes, the docs map and link checks included.

## Tests required

- None beyond the docs checks: the link check and `check-docs` cover
  the section, and `cargo doc` covers the crate doc.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
