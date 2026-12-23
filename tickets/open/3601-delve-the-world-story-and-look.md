---
id: "3601"
title: "delve: the world, its story, the loop that renews it, the callings, the monsters and items, and the look, written as the design the rules and pictures follow"
type: feature
milestone: "Engine: examples"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2790", "2791", "2618"]
nick_input: sign-off
completed:
---

# 3601 — delve: the world, the story and the look

> **Waits for trails online** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.7): delve pauses until trails, the small online game, runs on a real server (2618) and is played from its title screen (2790).

## Context

Nick's decision of 2026-11-28 (`docs/decisions.md`): after trails is
built fully, the next example is **delve**, a first-person online
dungeon world: a town over a labyrinth of floors, battles from the
front in rounds, players grouping into parties, free-text chat, sign-in
through GitHub or Discord, dozens of players at a peak, on an
always-free host. He said "similar to Wizardry but massively
multiplayer", and that it should run a long time without updates,
"more likely it will have an endless loop somehow".

This ticket writes **what delve is**, before any of its code: the
setting, the town, the floors, the loop, the callings (classes), the
monsters, the items and the look, as a design the rules (3603, 3604)
and the pictures (3602) follow. It waits for trails (2790, 2791), as
the decision says.

**Original, never a copy.** Delve is never named or styled after
Wizardry or any other game: no names of its classes, races, spells,
monsters, places or items, none of their abbreviations, no borrowed
look of its screens, no film or book names. The genre's shape (a town
with an inn, a shop and a temple; a labyrinth of square cells under it;
a party in rows; enemies drawn from the front; unknown items) is old and
common, and ADR-0033 §17 puts such habits in a genre's template or
example, not the engine. The world, its words, its numbers and its
pictures are made for delve.

**What the engine gives** (so the design asks only for those, or says
plainly what is the example's own code): `shuyi-crawl` (2741–2744:
cells and walls, doors, specials as data, the view of slots, picture
skins, the automap), `shuyi-rpg` (2745–2752, 2797: a party of one or
more in rows, sheets of stats and pools, items with unknown names and
curses, making characters, battles from the front with a time to choose,
abilities, encounter and drop tables, shops and services), the shared
world (2631, 2632), chat (2635).

## Nick input

**Sign-off:** Nick reads the design's first page (the pitch, the loop,
and how a player's evening goes) and says yes or what to change. The
rest of the design is the agent's.

## Scope

**In:** `examples/delve/DESIGN.md` (an example's own design notes, like
its `README.md`; the `document` skill's map says where it belongs if
not there), and `examples/delve/files/en.ron` with every name and text
the design gives. No code.

- **The pitch:** one paragraph a player reads on the site card.
- **The setting:** the town above, why people go down, and the story's
  shape in a few lines (an opening shown before a new character's first
  step, in ADR-0033's "opening, then the labyrinth" form: a short scene
  of three to six lines).
- **The loop**, the heart of the decision ("an endless loop"), concrete
  enough to code:
  - **floors:** about five, the first fixed (hand-made, the same for
    everyone always, where new players learn), the deeper ones made from
    a seed, **reshaping on a cycle** (a number of world steps, about a
    real week), each cycle with a name players can say ("the fourth
    turning");
  - **what comes back:** monsters and treasure on a timer per area;
    fixed guardians at the bottom of each floor, back each cycle;
  - **what lasts:** a character's level, items and gold, the automap of
    the fixed floor; what a reshaped floor forgets (its automap);
  - **the end of a cycle:** what happens to a party still down there
    when its floor reshapes (moved to the nearest stair, never killed by
    it);
  - why a level-20 character still has a reason to go down (the deepest
    floor's guardian, a record of which cycles you saw the bottom of).
- **Death**, the genre's habit, said plainly: a fallen character lies
  where they fell; party mates can carry them up; the temple raises them
  for a price; how long a body stays before it is taken to the temple by
  itself (so an offline player is never stuck for good).
- **Callings:** four to six, each with what it does in a party of one
  (Nick's rule: a party of one comes first) and in a party of six;
  starting stats as ranges; what each levels into. The numbers are a
  first guess for 3603 and 3604 to tune, in a table.
- **Abilities:** about twelve, with their costs (charges per level, or a
  pool, as 2750 offers), targets and where each works.
- **Monsters:** about twenty-four over the floors, each with a name, an
  unknown name ("a hunched shape"), a line of look for 3602, its floor,
  its group sizes, and a first guess at its numbers.
- **Items:** about forty: weapons, armour, things to use, a few cursed,
  with unknown names; prices for the town's shop.
- **The town:** the places (an inn to rest, a shop, a temple, a hall
  where characters are made and parties formed), each as a menu, and
  what each costs.
- **Playing together:** how players find each other (the town's hall,
  meeting in a cell), forming and leaving a party (at most six), who
  leads the steps, what a player sees of others in the corridor, and
  what chat's four channels are called in the game's words.
- **The look:** the palette (a few colours, plus the one-bit look if
  delve goes to the Playdate: say whether it should), the frame (400 ×
  240 as the other examples), the size and style of the corridor
  pictures (2743's slots: walls, doors, floors and ceilings at depths 0
  to 3, left, centre and right), the size and style of the monster
  pictures from the front (3602 draws them before there is a battle
  screen, so the size is settled here), portraits or none, and how the screen is laid out (the view, the party
  panel, the chat panel, the automap). A sketch in text of the main
  screen.
- **Sounds:** a short list (steps, a door, a hit, a fall, a level up),
  written as numbers as snake's are.

**Out (do not do):**
- Code, data files other than `en.ron`, pictures (3602, 3603, 3604).
- A name or a word from another game (a reviewer checks the list of
  names against the genre's best-known games' names).
- Anything the engine would have to learn that isn't in the list above:
  if the design needs it, the design marks it "the example's own code"
  and 3603 or 3604 writes it.

**Estimated size:** about 700 lines (the design 450, `en.ron` 250).

## Implementation steps

1. Read the decision, ADR-0033, the trails and snake examples' READMEs
   and `en.ron`, and the engine tickets listed above (their formats and
   limits).
2. Write the pitch, the setting and the loop; ask Nick for his sign-off
   on them (the `ask-nick` skill's format: a short page, then the
   question).
3. Write the rest of the design and `en.ron`.

## Acceptance criteria

- [ ] `DESIGN.md` has every section of the Scope, and each number a
      table gives is marked a first guess.
- [ ] The loop names how many world steps a cycle is, what reshapes,
      what comes back and on what timers, and what happens to a party on
      a reshaping floor.
- [ ] Every name and player text is in `en.ron`, as text keys.
- [ ] A reviewer reads the names (callings, monsters, items, places,
      abilities) and finds none from another game.
- [ ] Nick's sign-off is quoted in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not.
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass (typos, the docs map).

## Tests required

None (a design and a text file). `en.ron` parses, which 3603's tests
check.

## Completion notes
