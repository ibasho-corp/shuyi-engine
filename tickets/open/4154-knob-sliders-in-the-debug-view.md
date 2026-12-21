---
id: "4154"
title: "Knob sliders in the debug view: a stage's balance knobs shown as sliders, a change restarts the stage with it, and a kept change is written to the game's files through patch"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/debug", "crates/core/src/bots/balance.rs", "docs/contract.md"]
---

# 4154 — Knob sliders in the debug view

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 22) found that Claude Code Game Studios (43,882 stars,
`github.com/Donchitos/Claude-Code-Game-Studios`) generates tuning
sliders for a game's numbers, so a person can feel a change before the
agent writes it.

Shuyi already knows a stage's tuning numbers: a game that offers
`autobalance` gives its stage's knobs (`shuyi_core::Knob<S>`, in the
`autobalance_plan`, `docs/contract.md` *What a game gives*), each in its
own words, and a function writing a changed stage to the game's files.
2356 adds typed debug commands and a console, which is near it but
types values one by one. A person playing a debug build can't move a
knob and feel the result.

**Either order with 2356:** if 2356 is done, the sliders' changes also
appear in its console's history as commands; if not, nothing to do
(2356 adds that when it lands).

## Nick input

None.

## Scope

**In:**
- In a debug build of a game whose tools give an `autobalance_plan`, a
  debug-menu page *Knobs* lists the current stage's knobs, each as a
  slider over the knob's own steps (what the search tries), showing its
  value in the knob's words.
- Moving a slider restarts the stage with the knob applied (the stage
  is a value; the restart is the same as the playtest's start), so the
  change never edits a running simulation.
- *Keep* writes the changed stage through the plan's write function,
  the same path `autobalance --apply` uses; *Reset* goes back to the
  stage as authored.
- The sliders are driven by actions (`AGENTS.md` rule 8) and drawn by
  the debug view's widgets.

**Out (do not do):**
- Knobs over values other than a stage's (a game's global settings).
- Live edits that keep the run's state.

**Estimated size:** about 900 lines (code 500, tests 300, docs 100).

## Implementation steps

1. Read `autobalance`'s plan types (`Tunable`, `Knob<S>`) and the debug
   menu's pages.
2. A `Knobs` page: list, slider widget over the knob's steps, labels.
3. Restart on change; *Keep*; *Reset*.
4. A headless test through the debug view's harness.
5. Docs: the `shuyi-balance-bots` skill and the debug view's page in the
   book.

## Acceptance criteria

- [ ] On an example game with an autobalance plan, moving a knob one
  step restarts the stage, and the scene's data shows the new value.
- [ ] *Keep* writes the same files `autobalance --apply` writes for
  that setting.
- [ ] A game without a plan shows no *Knobs* page.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the headless debug-view test above.

## Completion notes
