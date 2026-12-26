---
id: "2931"
title: "Research: vendor upscalers and frame generation: FSR, DLSS and XeSS, their licenses, what each needs from the renderer, and whether the engine carries any"
type: research
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3141"]
nick_input: decision
completed:
---

# 2931 — Research: vendor upscalers and frame generation

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
DLSS, FSR, XeSS, Frame Generation, TSR (Temporal Super Resolution).

3141 builds our own temporal upscaler. Players and reviewers ask for the
vendors' by name. No ticket or ADR says anything about them, and the
license rule (ADR-0002 §8) allows permissive code only, nothing that
costs money.

## Nick input

**Decision:** whether the engine may ship or link vendor upscalers at
all. FSR's source is MIT. DLSS and XeSS are closed SDKs under their
makers' terms, which rule 7 does not allow today. The report gives the
facts; default: FSR only, behind a feature, and no closed SDK in the
engine (a game may add one itself).

## Scope

**In:**
- `docs/research/2931-vendor-upscalers.md`: for each of FSR (2 and
  later), DLSS and XeSS, and for frame generation: the license and its
  terms read in full and quoted, the platforms, the inputs (3140's
  vectors, depth, jitter, exposure), how it would enter a wgpu frame,
  the size it adds, and what Bevy and Godot did.
- The question for Nick, asked with `ask-nick` with the facts beside it,
  and his answer recorded in `docs/decisions.md`.
- If he says yes to any: an ADR and a build ticket for each, behind a
  cargo feature that is off by default (rule 13).

**Out (do not do):**
- building any integration;
- our own upscaler (3141);
- consoles' own upscalers (ADR-0008 §2 keeps console SDK details out of
  this repository).

## Implementation steps

1. Read 3140, 3141 and ADR-0002 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Read each license and SDK's requirements.
3. Write the report.
4. Ask Nick, record the answer, and write what follows from it.

## Acceptance criteria

- [ ] The report quotes each license's relevant terms with a link and
  the date read.
- [ ] Nick's answer is in `docs/decisions.md`.
- [ ] No closed SDK is added to the repository by this ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- None.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
