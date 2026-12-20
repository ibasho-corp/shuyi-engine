---
id: "3166"
title: "3D facial animation: a face of morph targets with named expressions and visemes, lip sync from a line's timed phonemes, and eyes that look and blink"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3110", "2725"]
nick_input: none
completed:
---

# 3166 — 3D facial animation

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Facial Animation, Blend Shapes / Morph Targets, Eye Shading (the eyes'
motion).

3110 reads glTF morph targets and weight clips. 2725 moves a 2D mouth by
loudness and rules out phoneme lip sync, which no ticket takes.

## Nick input

None.

## Scope

**In:**
- A `face` file: names for expressions and for a fixed viseme set, each
  a list of morph weights; the ARKit and Oculus viseme names map by
  default.
- A `.visemes` track beside a voice line: timed visemes written by hand,
  by an agent, or by `shuyi bake --visemes` from a line's text and its
  audio's loudness (a rule-based aligner in the tool, per language by a
  letter-to-viseme table; no model, no floats at run time).
- `Gaze { target, blink }`: eye bones or morphs look at a point within
  limits, with seeded blinks.
- Expressions layer over the body's animation with weights.

**Out (do not do):**
- speech recognition or a learned aligner;
- 2D mouths (2725);
- face capture.

**Estimated size:** about 1,050 lines (code 600, tests 300, docs 150).

**Split:** past 1,000 lines, split off the aligner into a new ticket.

## Implementation steps

1. Read 3110 and 2725 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the face file and the layer.
3. Add the track and its player.
4. Add the aligner for English, with the table format documented for
   other languages.
5. Add gaze and blinks.
6. Write the docs page.

## Acceptance criteria

- [ ] A track with a closed-lips viseme at 1.0 s shows that morph at
  full weight on that step.
- [ ] The same seed gives the same blink times.
- [ ] A face file naming a morph the mesh lacks is a problem code naming
  it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: viseme blending across a boundary; the aligner on a fixed line.
- Snapshot / integration: a spoken line's weight track.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
