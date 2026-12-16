---
id: "2926"
title: "Research: bound the sound gate's false-fail rate per cell with a seeded Monte Carlo test of judge() against each cell's recorded noise"
type: research
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2926 — Research: bound the sound gate's false-fail rate per cell

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The sound gate compares each cell's runs before and after a change:
`ratios` (`crates/xtask/src/sound_parity.rs:1116`) and `judge`
(line 1136), against the limits in `tools/sound-parity/budget.ron`. The
limits are set by hand and keep being recalibrated: `budget.ron` has 18
commits, and tickets mention it 45 times. 2042 calibrated the browser
latency limit against more runs so a noisy machine doesn't fail. Each
recalibration fixes one cell after it failed; nothing says how often a
limit fails a change that did nothing, or how often it catches a real
regression.

The question: with each cell's measured noise, what false-fail rate and
what detection rate does `judge` have at its current limit, and what
limit would give a target rate?

## Nick input

None.

## Scope

**In:**
- Each cell's measured noise recorded in `budget.ron` (from stored runs
  where they exist).
- A fixed-seed Monte Carlo test of `judge` per cell.
- A short report in `docs/research/2926-sound-gate-false-fails.md`:
  the noise model, each cell's rates, and the limits the test proposes.

**Out (do not do):**
- Changing a cell's limit in this ticket: the report proposes, and a
  follow-up ticket changes the limits the report justifies.
- Running the sound gate itself on Nick's machine.

## Implementation steps

1. Add a `noise` entry to each cell in `budget.ron`: the spread of its
   stored runs (an empirical sample where stored ratios exist; a stated
   distribution with its parameters otherwise), and read it in
   `sound_parity.rs`.
2. A test in `sound_parity.rs` with a fixed seed: per cell, draw 10,000
   before/after pairs from the noise with no change, and 10,000 with the
   after doubled; run `ratios` and `judge` on each. Assert
   P(false fail) <= 0.2 % and P(catching a doubling) >= 99 %.
3. A cell that fails the test prints the limit it would need for both
   rates, or says no limit gives both.
4. Keep 2042's run as a fixed case.
5. Write the report (step In), and file a ticket for the limits to
   change, if any.

## Acceptance criteria

- [ ] Every cell in `budget.ron` has a `noise` entry.
- [ ] The Monte Carlo test is deterministic (same seed, same result) and
      runs in under 10 seconds.
- [ ] Each failing cell prints the limit it needs.
- [ ] The report exists and names each cell's two rates.
- [ ] Guard (AGENTS.md rule 14): the Monte Carlo test in xtask, which
      fails when a limit is moved outside the bound.
- [ ] The completion notes have a `Follow-ups:` line naming the ticket
      that changes limits, or saying none is needed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the seeded Monte Carlo test per cell; 2042's run.

## Completion notes

*(Filled in by the session that completes the ticket.)*
