---
id: "4918"
title: "A vague prompt, or one that asks for everything, still ends in a first play"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4918 — A vague prompt, or one that asks for everything, still ends in a first play

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

Of six prompts sent in one evening ([`docs/research/first-hour.md`](../../docs/research/first-hour.md)), four gave games that were kept.
One that failed named two games that move differently, a login, 30 players and
eight words about graphics, and no goal. `skills/shuyi-new-game/SKILL.md` goes
from installing to picking a template and says nothing about what the game is.
`shuyi new --questions` asks about perspective and saves, never about the verb
or the goal.

## Nick input

`None.`

## Scope

**In:**
- A section in the skill, before *Steps*, and as many words cut elsewhere, so
  the file doesn't grow.
- Two eval tasks, one thin and one overloaded.

**Out (do not do):**
- More questions in `shuyi new`.
- A design document before the first play.

## Implementation steps

1. The section, *When the prompt is vague, or asks for everything*:
   1. Write the game in one line before any code: "You *do this* to *get that*; *this* stops you." Show it, then start. Don't wait for an answer.
   2. Something missing? Take it from the game they named. No game and no goal: write two such lines, say which one you build and why, and build it.
   3. Two named games that move differently? Keep the movement of one, and take a look or a rule from the other. Say which.
   4. The first version holds that verb, that goal, that one danger, a sound for each contact and play again. List everything else under *Next*, in their words. Drop nothing in silence.
   5. The first play waits for nothing. A login, a key, a payment or a server comes later: computer players fill the places.
   6. Words about graphics are a wish, not a parts list. Do what the engine has, and say in one line what it can't.
   7. If they reject the whole game, don't polish it. Keep the art, and offer two new one-line games over it.
2. `evals/tasks/`: "a mage spell game, capture the flag", and a falling-tiles game that also names a hopping game, a required login, 30 players and eight graphics words.
3. `evals/discovery.ron`: "vague idea", "too many features" and "needs a login" find the section.

## Acceptance criteria

- [ ] Both tasks end with a page that plays with no account.
- [ ] Both runs' first answer holds the one-line game, and every unmet request stands under *Next*.
- [ ] The skill has no more words than before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The two eval tasks, run once each by the release's eval (never on Nick's machine), and the three searches.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
