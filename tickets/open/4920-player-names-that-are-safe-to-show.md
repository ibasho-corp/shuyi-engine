---
id: "4920"
title: "Player names that are safe to show: a game's own list of blocked words, and a setting that hides names"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4920 — Player names that are safe to show: a game's own list of blocked words, and a setting that hides names

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

In a public room a player's name is shown to strangers, and on a stream to
everyone watching. On the streams behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md) names had to be dealt with by
hand on the first evening. Nothing here checks a name.

## Nick input

`None.`

## Scope

**In:**
- `NameRules` in `shuyi-core`: blocked words from the game's own text file, and
  one reading for look-alike letters, spaces and repeats.
- *Hide names* in the options screen: "Player 12" in place of each name.
- The name box and `shuyi-server`'s hello both use it.

**Out (do not do):**
- A word list shipped with the engine or in a template: a game brings its own.
- Chat (1149), which uses this later.

## Implementation steps

1. `crates/core/src/names.rs`: `NameRules::parse` and `check`, with no floats and no allocation a frame.
2. The name box says that a name can't be used, and never which word.
3. `shuyi-server`: a refused name becomes "Player N"; the player still gets in.
4. The setting, kept in the profile, and its row in the options screen only in a game with online play.

## Acceptance criteria

- [ ] 50 planted variations of blocked words are refused, and 200 ordinary names of several languages pass.
- [ ] With *Hide names* on, no frame holds another player's name.
- [ ] A game with no list behaves as today.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the table of 250 names.
- Scene: the list of the largest and the feed with names hidden.
- Random bytes for a name from the network.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
