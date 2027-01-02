---
id: "4915"
title: "A page to choose sounds from: every cue numbered and playable, and several takes of one to pick from"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4580"]
nick_input: none
completed:
---

# 4915 — A page to choose sounds from: every cue numbered and playable, and several takes of one to pick from

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

What worked for sound on the streams behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md) was a page of numbered
songs: he listened, named a number, and was done in minutes. Mending one song
by words took 29 minutes and failed. An agent can't hear, so the person has to
be able to.

## Nick input

`None.`

## Scope

**In:**
- `cargo shuyi sfx --board <file.html>`: one file that needs no server, with
  every cue of `audio.ron`, numbered and named. A click plays it at the cue's
  own loudness, and a second cue can play with it.
- `cargo shuyi sfx --takes 5 coin:eat`: five takes of a cue on such a page.
  `--keep 3` keeps the third and removes the others.

**Out (do not do):**
- A new MCP tool: `sfx` gets the two fields.
- Editing a sound on the page.

**Estimated size:** about 450 lines (code 250, tests 130, docs 70).

## Implementation steps

1. `crates/cli/src/contract/sfx.rs`: the two options and their answer.
2. The page's template beside it: buttons, a star for a pick, and *Copy picks*, which gives the numbers as text for the agent.
3. `skills/shuyi-new-game/SKILL.md`, *Sounds*: "Can't hear it? Give the person the board."

## Acceptance criteria

- [ ] A new game's board has a button for each cue and makes no request.
- [ ] `--takes 5`, then `--keep 3`, leaves one file and one cue.
- [ ] A stopped `--takes` leaves the game as it was.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the numbers' order; a cue with variants.
- Integration: a headless browser presses a button, and sound plays.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
