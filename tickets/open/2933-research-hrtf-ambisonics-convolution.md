---
id: "2933"
title: "Research: sound around the head: head-related filters for headphones, ambisonics, and convolution reverb, in an integer mixer"
type: research
milestone: "Engine: audio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2363", "3238"]
nick_input: none
completed:
---

# 2933 — Research: sound around the head

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
HRTF, Ambisonics, Convolution Reverb, Spatial Audio.

2363's Out excludes head-related filters and 2911's Out sends them back
to a follow-up of 2363, so they land in neither. Nothing mentions
ambisonics or convolution. Each needs long filters, which an integer
mixer on weak targets may not afford.

## Nick input

None.

## Scope

**In:**
- `docs/research/2933-sound-around-the-head.md`: for each of the three,
  the method, the data it needs (a set of head responses, with the
  license of each public set stated: MIT's KEMAR measurements, the SADIE
  and CIPIC sets; impulse responses for rooms), its cost per voice in
  our mixer measured on a spike (a short head filter per ear on one
  voice), and what Godot, Unity, Unreal, Steam Audio and Resonance
  offer.
- A verdict for each: build (as a cargo feature, rule 13, with its
  size), wait, or never; an ADR and build tickets where it is build.

**Out (do not do):**
- building them;
- occlusion and traced reverb (2911);
- 3D positions (3167).

## Implementation steps

1. Read 2363, 3238, 3239 and 2911 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Survey the data sets' licenses and the methods.
3. Spike and measure.
4. Write the report, any ADR and the tickets.

## Acceptance criteria

- [ ] The report states each data set's license with a link and the date
  read.
- [ ] The spike's cost per voice is stated for the desktop and the web.
- [ ] It gives a verdict for each of the three.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- None beyond the spike.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
