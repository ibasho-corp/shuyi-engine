---
id: "3628"
title: "`shuyi new --template arena`: a start that is already a moving game, with rivals, growth, a dash, sounds and every number in one file"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2899", "4658", "4104"]
nick_input: none
completed:
---

# 3628 — `shuyi new --template arena`: a start that is already a moving game, with rivals, growth, a dash, sounds and every number in one file

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

One spoken prompt gave the video's author a playable driving game [12:42].
His first complaints were numbers: too slow when big [12:50], then twice the
speed and a map three times bigger [19:26]. Here `shuyi new` offers `blank`,
where nothing moves, and `grid`, which takes turns.

The trial (`docs/research/first-hour.md`) built such a game from what ships:
1,710 lines, before the first compile had even ended. It needed neither the
collision kit (1122), nor the camera (1120), nor turned sprites (2335). So
this start waits for none of them. 3610 stays, for games with rooms and walls.

The trial kept its world in decimals, which gives up replays, bots and online
play. Those are where the engine can beat a bare page, and `Fx`, `Angle` and
`Fx::sqrt` have the maths, so this start keeps its rules in a `TickSim` in
fixed point, inside the game's own crate, as Snake does.

## Nick input

`None.`

## Scope

**In:**
- An original toy, with plain round cars of our own drawing: a walled arena
  several screens wide. Cars gather motes and grow, the bigger eats the
  smaller, bigger is slower, and there is a dash on a cooldown and one
  power-up kept until it is used.
- 12 rivals stepped by the same function as the player. They are things in
  the rules, not seats: a `TickInput` holds eight.
- `files/tuning.ron` with every number, and looks as a list of (size, look).
  Counts are given for each 1,000 tiles of arena, so a bigger map stays full.
- A title with Play, a list of the largest, a small map, and play again.
- A sound and an impact (4104) for each contact.

**Out (do not do):**
- Anything of the video's game: its name, its cars, its art, its songs.
- Walls inside the arena, rooms, a controller type (3610, 1122).
- Online play. A rules crate: `shuyi add rules` makes one later.

**Estimated size:** about 1,400 lines (code 900, tests 300, docs 200).

**Split:** past 1,000 lines, split off step 6 (the power-up in its own file) and the small map into a new ticket.

## Implementation steps

1. `templates/shuyi-default/stages/arena/crates/game/src/stages/arena/rules.rs`: the `TickSim`. The safe time after being bitten is a number in the tuning file, 42 steps to start: nobody can be eaten in it, and dropped pieces can't be gathered. Test: 60 steps after a loss the car is still smaller than before it.
2. `place_fairly` in the same file: no rival or hazard starts within the safe distance of the player. Test: 1,000 seeds. The trial's first game ate its player after one second.
3. `files/tuning.ron`: one comment on each number. Tests: doubling the arena's side keeps motes for each tile within 5 %; the largest car keeps at least `slowest_percent` of the top speed, 60 to start.
4. `screen.rs`: a view that follows the player, painted with the painter; no number of the rules in it.
5. `tools.rs`: a pilot that heads for the nearest mote, so the game can be played without hands.
6. The power-up in a file of its own, with its state, step, drawing and test: the pattern 3492 tells several agents to copy.
7. `play.ron`: four scenarios: gathers, eats, is eaten, plays again. Each reads the state one second after the event, not on it: the three.js trial's hidden bug showed only then.
8. `template.ron`: a question `start` (`empty`, `arena`), the part `stage-arena`, and the short name `arena`.
9. `.github/workflows/ci.yml` and `crates/xtask/src/gates.rs`: a `templates (arena)` leg. Bless `plans.golden`.
10. `skills/shuyi-new-game/SKILL.md` and the website's `llms.txt` header: "it moves freely, seen from above: `--template arena`".

## Acceptance criteria

- [ ] `shuyi new x --template arena`, then `shuyi web --serve`: a moving game on screen with no line edited.
- [ ] "Three times bigger and twice as fast" changes at most 3 numbers in 1 file (the three.js trial: 15 numbers in 11 places), and a change shows without a compile.
- [ ] A record of a run replays to the same hash on desktop and wasm32.
- [ ] All four scenarios pass on desktop and web.
- [ ] The part has at most 900 code lines, by `cargo xtask template-lines`' count.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the tests named in steps 1 to 3.
- Integration: the CI leg, with a `frame-png` picture of the running arena.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
