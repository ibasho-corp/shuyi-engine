---
id: "2932"
title: "Research: richer character motion: control rigs, full-body inverse kinematics, motion matching and strand hair, and which the engine should build"
type: research
milestone: "Engine: animation"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3157", "3158"]
nick_input: none
completed:
---

# 2932 — Research: richer character motion

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Control Rig, Full-Body IK, Motion Matching, Strand Hair, Hair / Groom,
Procedural Animation.

3158 and 4301 give two-bone and chain solvers, and 3157 a state graph.
Unreal's control rig, full-body solver and motion matching, and strand
hair, are each a large system; none has a ticket, and each should be
weighed before it is built.

## Nick input

None.

## Scope

**In:**
- `docs/research/2932-character-motion.md`: for each of the four, what
  it gives a game that states and two-bone solvers do not, what data it
  needs (a motion database, a rig description, a groom), what it costs
  to run in fixed point or in the view, and what the open engines ship.
- A spike of the cheapest useful piece: a small motion-matching search
  over a handful of clips with a feature vector in `Fx12`, measured.
- A verdict for each, an ADR where something is to be built, and its
  tickets.

**Out (do not do):**
- building them;
- capturing motion;
- faces (3166).

## Implementation steps

1. Read 3157, 3158, 3165 and 2702 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Survey and spike.
3. Write the report, any ADR and the tickets.

## Acceptance criteria

- [ ] The report gives a verdict for each of the four.
- [ ] The spike's search cost per step is stated for 100 and for 10,000
  frames of clips.
- [ ] Any build ticket it writes is in `tickets/open/` and linked.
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
