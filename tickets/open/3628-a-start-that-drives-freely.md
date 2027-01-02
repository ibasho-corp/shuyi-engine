---
id: "3628"
title: "`shuyi new --template arena`: a start that is already a moving game, with rivals, growth, a dash, sounds and every number in one file"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2899", "4658", "4104", "2384", "4912"]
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
- It steers with the mouse or the keys (4912).
- Music from the first drive (2384): the start never ships silent.
- 12 rivals stepped by the same function as the player. They are things in
  the rules, not seats: a `TickInput` holds eight.
- `files/tuning.ron` with every number, and looks as a list of (size, look).
  Counts are given for each 1,000 tiles of arena, so a bigger map stays full.
- A title with Play, a list of the largest, a small map, and play again. The
  end panel gives the cause in one sentence, the best size, what was eaten and
  the time, and one key plays again.
- A chain counter (eats within 3 s: x2, x3), its window in the tuning file.
- Three goals, shown on a card: gather 10, dash once, eat one rival. In the
  live island game behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md)
  our own player was stuck on goal 2 for 15 minutes, so each goal says how.
- A sound and an impact (4104) for each contact.

**Out (do not do):**
- Anything of the video's game: its name, its cars, its art, its songs.
- Walls inside the arena, rooms, a controller type (3610, 1122).
- Online play: 4919. Shots: 4913. A rules crate: `shuyi add rules` makes one later.

**Estimated size:** about 1,400 lines (code 900, tests 300, docs 200).

**Split:** past 1,000 lines, split off step 6 (the power-up in its own file) and the small map into a new ticket.

## Implementation steps

1. `templates/shuyi-default/stages/arena/crates/game/src/stages/arena/rules.rs`: the `TickSim`. The safe time after being bitten is a number in the tuning file, 42 steps to start: nobody can be eaten in it, and dropped pieces can't be gathered. Test: 60 steps after a loss the car is still smaller than before it.
2. `place_fairly` in the same file: no rival or hazard starts within the safe distance of the player. Nothing ten times the player's size starts within a screen of it, and the safe time at a start is 180 steps. Tests: 1,000 seeds; a player that presses nothing is alive at step 600 in 80 % of 20 seeds. The trial's first game ate its player after one second.
3. `files/tuning.ron`: one comment on each number, ending in its least and its most (`// 20..200`), which the sliders read (4154). Among them `view_tiles`, how many tiles are seen across, and `giant_shrinks`, the share of its size a giant loses each minute. Tests: every number has its range; doubling `view_tiles` shows twice the tiles; doubling the arena's side keeps motes for each tile within 5 %; the largest car keeps at least `slowest_percent` of the top speed, 60 to start.
4. `screen.rs`: a view that follows the player, painted with the painter; no number of the rules in it. A new look changes no rules file and no record's hash (test): on the stream the tanks became spiders in one request.
5. `tools.rs`: a pilot that heads for the nearest mote, so the game can be played without hands.
6. The power-up in a file of its own, with its state, step, drawing and test: the pattern 3492 tells several agents to copy.
7. `play.ron`: five scenarios: gathers, eats, is eaten, plays again, reaches the top of the list. Each reads the state one second after the event, not on it: the three.js trial's hidden bug showed only then.
8. `template.ron`: a question `start` (`empty`, `arena`), the part `stage-arena`, and the short name `arena`.
9. `.github/workflows/ci.yml` and `crates/xtask/src/gates.rs`: a `templates (arena)` leg. Bless `plans.golden`.
10. `skills/shuyi-new-game/SKILL.md` and the website's `llms.txt` header: "it moves freely, seen from above: `--template arena`".
11. What the trial with a stand-in for this start asked for: lines with a glow in the painter's use, a count of 20 games a command away (`playtest`), key names in every text read from the keymap, and tests that compile in the made game. Keep the whole stage under 1,000 lines: its agent spent two minutes reading 1,500.

## Acceptance criteria

- [ ] `shuyi new x --template arena`, then `shuyi web --serve`: a moving game on screen with no line edited.
- [ ] "Three times bigger and twice as fast" changes at most 3 numbers in 1 file (the three.js trial: 15 numbers in 11 places), and a change shows without a compile.
- [ ] A record of a run replays to the same hash on desktop and wasm32.
- [ ] Play again to moving takes at most 1 s.
- [ ] All five scenarios pass on desktop and web.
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
