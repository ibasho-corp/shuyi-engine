---
id: "3136"
title: "3D exposure and grading: auto exposure with eye adaptation, local exposure, a filmic curve with parameters, white balance, and grading from a lookup picture"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3121", "3124"]
nick_input: none
completed:
---

# 3136 — 3D exposure and grading

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Auto-Exposure / Eye Adaptation, Local Exposure, Filmic Tone Curve, Tone
Mapping, ACES, AgX, Color Grading, LUTs, White Balance, HDR Rendering.

3121's Out excludes auto exposure and 3104's Out excludes grading from a
lookup image; neither names a follow-up. 3121's curves are fixed. Auto
exposure needs the float target 3124 decides.

## Nick input

None.

## Scope

**In:**
- `exposure: Auto { min_ev, max_ev, speed_up, speed_down, metering }`: a
  luminance histogram of the frame, adapted over time by the view's
  clock.
- `local_exposure: { shadows, highlights }` by a blurred luminance.
- `curve: Filmic { toe, shoulder, slope, white }` beside `Aces` and
  `AgX`.
- `white_balance: { kelvin, tint }` and `grade: Lut(id)`: a 3D lookup
  read from a strip picture or a `.cube` text file (a format plugin with
  its fuzz-style test and golden row), blended by `weight`.

**Out (do not do):**
- 2D grading (4140);
- HDR output to the display (3227);
- physical camera values (3138).

**Estimated size:** about 1,100 lines (code 600, tests 350, docs 150).

**Split:** past 1,000 lines, split off the lookup grading and white
balance into a new ticket.

## Implementation steps

1. Read 3121, 3104 and 3124's ADR and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the histogram and adaptation.
3. Add local exposure and the filmic curve.
4. Add white balance and the lookup, with the `.cube` reader.
5. Extend the docs page.

## Acceptance criteria

- [ ] Walking from a dark room into sunlight, exposure moves from the
  dark value to the bright one in `speed_up` seconds of view time, and a
  test reaches both clamps.
- [ ] An identity lookup changes no pixel; a sepia one matches its
  golden.
- [ ] `Filmic` with its default numbers is within tolerance of the
  published curve.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the histogram, the curve, the `.cube` parser.
- Property: the `.cube` reader never panics.
- Snapshot / integration: goldens of each.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
