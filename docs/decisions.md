# Decisions

Nick's product decisions for Shuyi Engine. Each records his words verbatim,
then the rule that follows from them. Technical decisions are ADRs in
[`adr/`](adr/README.md).

Each rule carries an id, `D-`, its part's date and its number within that
day, then its topics in brackets. A rule a later one replaces whole ends
with `Revised by:` and that rule's id; one a later rule changes only in
part ends with `Narrowed by:`. [`standing-rules.md`](standing-rules.md)
lists the rules in force by topic, each linked to its part here; the
adr-index bot writes it from this file.

**Topics:**

- `scope`: what the engine is for, the MVP, 1.0 and the end goal
- `game`: the engine and Visions of Shuyi
- `parking`: what is parked, and what is unparked
- `features`: what the engine offers a game: modules, kinds of game, 3D
- `examples`: the examples and demos
- `targets`: the systems a game is exported to
- `platform`: the in-house platform layer and what it replaces
- `sound`: the engine's sound and its replacement of quad-snd
- `networking`: online play, servers and their hosting
- `tools`: the tools for developers and agents: `shuyi`, its MCP server, the editor
- `docs`: the book, the tutorial and the website
- `benchmarks`: comparisons with other engines
- `names`: the names, the crate names held, the logo
- `licenses`: the licenses, and what is never copied
- `releases`: what a release waits for, and how it publishes
- `security`: advisories and a public demo's defenses
- `contributions`: who may contribute, and governance
- `process`: how the engine is developed: tickets, pull requests, CI, reviews
- `crew`: Shuyi Crew and Shuyi Studio
- `money`: what costs money, and who pays

## 2026-10-14: the split, the plan, the repository, the name, the license

Source: game ticket 1101 (the feasibility study,
`github.com/Zafnok/visions-of-shuyi`, `docs/engine/feasibility.md`).

### The goal

> "determine if we can rearchitect the project into 2 separate repos /
> goals: 1. base layer - our engine, which we can add functionality to,
> which is more general purpose. We can ship this eventually with UI /
> graphical coding (like Blueprints from Unreal) 2. game layer - our game
> coded on the engine as an external dependency. engine can become
> free/open source. game remain paid. The engine should serve 2 goals 1.
> make it easy for us to make our current game 2. make it easy for
> prospecting new devs to make their games, not constrained to tactical
> rpgs"

**Rule:** `D-2026-10-14.1` (scope, game) the engine serves the game first, and other people's 2D games
second. It never holds anything of the game (`AGENTS.md`, rule 4). **Narrowed by:** D-2026-10-17.1.

### The plan: B, with parked work written down

The study offered three plans:

- **A**: carve the engine out and stop.
- **B**: carve, publish with the AI tooling, and build other styles and
  networking only when needed.
- **C**: build everything in parallel with the game.

> "anyway I think B is ok, so long as we document the parked (i.e. after
> MVP/parity) tickets for networking, styles for later. I'll probably
> need a new github repo for the engine I guess. Let's do the very
> initial setup in this session (new github repo, push up tickets and
> ADRs etc, push up useful dev skills like the ones we have in this repo
> for dev of the engine). No actual engine work to be done in this
> session."

**Rules:**

- **The MVP is parity.** `D-2026-10-14.2` (scope) The engine reaches the MVP when it does
  everything the game needs today, from its own repository, and is
  usable by agents. [`ROADMAP.md`](ROADMAP.md) lists the tickets.
- **What is parked.** `D-2026-10-14.3` (parking) Other game styles (1119–1128), networking
  (1140–1150) and visual scripting (1135) are written down as `Parked:`
  tickets. They start after the MVP, or earlier only when the game needs
  them:
  - 1119–1125 if the game's ticket 0060 says the army walks around freely;
  - 1140–1150 if the game's ticket 0053 picks an online mode. **Narrowed by:** D-2026-10-20.19.
- **The repository.** `D-2026-10-14.4` (process) The engine has its own repository from 2026-10-14
  (`github.com/Zafnok/shuyi-engine`). It holds plans, tickets and skills.
  The code arrives with the game's ticket 1131, after the carve. **Narrowed by:** D-2026-11-30.1.

### Networking, if it doesn't cost the game

> "if it turns out feasible without jeopardizing our own velocity, I also
> want to look at adding easy, abstracted networking to the game, support
> for P2P (LAN or WAN), support for sessions, support for hosted
> multiplayer (i.e. hosted on one box and connected by others OR by
> another company), support for matchmaking / ELO, and support for MMO,
> and global chat. These can be phased easy to hard. And we can expose
> both abstracted primitives/interfaces as well as the lower level stuff
> if a certain quirk needs to be used."

**Rule:** `D-2026-10-14.5` (networking, parking) [ADR-0006](adr/0006-networking-in-layers-transports-sessions-sync-models-services.md).
The networking tickets are parked as above. Global chat and MMO scale
need Nick's go-ahead after ticket 1150 shows their running costs and
legal duties. **Narrowed by:** D-2026-11-28.15.

### Visibility and license

Asked "public or private for now?", Nick chose **public now**. Asked
which license, he chose **MIT OR Apache-2.0**, the recommended option.

**Rule:**

- `D-2026-10-14.6` (process) The repository is public.
- `D-2026-10-14.7` (licenses) The engine is dual-licensed MIT OR Apache-2.0, at the user's option
  (`LICENSE-MIT`, `LICENSE-APACHE`).
- `D-2026-10-14.8` (licenses, game) The game's own `LICENSE` is unchanged.

### The name: Shuyi Engine

Of the first shortlist (Glyphwright, Gridwyrm, Cellwright, Tilewright):

> "dont like any of these, they are too confined to the tile idea which we
> will expand past at some point, and glyph as well is underselling our 2D
> capabilities (we should still be able to support glyphs). Think more
> creatively, look for inspiration in existing engine names without
> outright copying or parodying them"

Of the second (Planiverse, Lusory, Emaki, Tomte):

> "can I just name after my wife the same as the game? Shuyi Engine. Or
> just "Shuyi". I won't copyright it so she can still use her name lol.
> Does it affect my Visions of Shuyi game title in any way if Shuyi Engine
> is open license and Visions of Shuyi is closed license?"

Claude answered, not as legal advice:

- The licenses cover code, not names. Apache-2.0 grants no trademark
  rights.
- "Visions of Shuyi" can still be registered for the game (game ticket
  0906), and a lawyer should confirm the engine doesn't weaken it.
- People will connect the two names.

Nick then chose **"Shuyi Engine"** over "Shuyi".

**Rules:**

- **Names:** `D-2026-10-14.9` (names)
  - display name: Shuyi Engine;
  - repository: `Zafnok/shuyi-engine`;
  - crates: `shuyi-core`, `shuyi-assets`, `shuyi-ui`, `shuyi-app` and
    `shuyi-cli`, plus later crates under `shuyi-*`;
  - command-line binary: `shuyi`. **Narrowed by:** D-2026-11-30.1.
- **No registration.** `D-2026-10-14.10` (names) The name is not registered as a trademark.
- **Forks.** `D-2026-10-14.11` (names) The README asks forks to choose their own name. It welcomes
  "made with Shuyi Engine".

### Formats as plugins

> "we should also think about, as much as possible, making certain parts
> modular, such as - if we want to introduce a highly optimized file
> format, this should be easier than ever. But also maintain broad
> compatibility with normal, widely used file formats. I'm thinking like
> our dialogue scripts, asset files, etc. If you can find a way to make
> png/jpegs better using AI black magic then we can ship a separate repo
> for that, and support their loading too."

**Rules:**

- `D-2026-10-14.12` (features) [ADR-0007](adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
  makes formats plugins.
- `D-2026-10-14.13` (features) Tickets:
  - 2201: the registry;
  - 2202: dialogue formats (Yarn Spinner, Ink);
  - 2203: more image and audio formats;
  - 2204: an optimized pack format for shipping;
  - 2901: research on better images with machine learning, to be shipped
    as a separate repository with a loader plugin. **Narrowed by:** D-2026-12-02.12.

### Still open

From the game's ticket 0059:

- whether the grid-tactics kit (grid, movement ranges, turns, the battle
  cursor) is open in the engine or stays the game's (the plan assumes
  open);
- who may contribute code (the recommendation is issues only until the
  first public release, then pull requests under a Developer Certificate
  of Origin; since 2026-11-01 it stays open past the first release, with
  1132 parked).

## 2026-10-15: export targets, the Playdate rule, benchmarks

Source: Nick, in a Claude Code session on 2026-10-15.

> "lets make sure there are tickets for export targets like consoles,
> even obscure like playdate, with expected performance benchmarks for
> game exports
>
> like I want my visions of shuyi to run on playdate, so it must be able
> to translate its graphics to 1-bit easily and run at a good fps and
> support dpad/a+b/lever only control scheme if there are more buttons
> necessary (not optional) in any context it simply cannot run on
> playdate
>
> I also want it to be exported to steam deck, and eventually nintendo
> eshop and maybe even mobile and console"

**Rules:**

- **Targets and their order.** `D-2026-10-15.1` (targets) The details are in
  [ADR-0008](adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
  and tickets 3001–3016.
  - **The Steam Deck and the Playdate** are wanted for the game. Their
    tickets come after the MVP and are not parked.
  - **The Nintendo eShop, mobile, and PlayStation and Xbox** ("eventually",
    "maybe") are `Parked:` tickets until Nick unparks them. Each costs
    money and brings an agreement: a developer program, kits, store
    fees.
- **The Playdate rule.** `D-2026-10-15.2` (targets) On the Playdate a game may need only the d-pad,
  A, B and the crank. "A+B" is read as two buttons, plus the A+B chord
  Nick offered on 2026-10-07 (game ticket 1025: "chording A+B if we need
  to"). Nick can veto the chord.
  - If any screen needs more inputs than that for a required action, the
    game doesn't ship on the Playdate. `shuyi check --target playdate`
    fails, and `shuyi export playdate` refuses.
  - Optional actions may go anywhere, the system menu included.
  - The engine never drops a required action to make a game fit.
- **1-bit, easily.** `D-2026-10-15.3` (targets) Graphics are a skin (ADR-0002 §4), so a game gets a
  1-bit look from a pattern map for its palette roles, plus dithering of
  its sprites at bake time.
  - Roles that tell things apart, such as the sides in a battle, must
    stay distinct, or the check fails.
  - Hand-drawn 1-bit art overrides any asset.
- **A good frame rate, as numbers.** `D-2026-10-15.4` (targets) Every target has budgets in its
  profile. On the Playdate the starting budget is 30 frames a second,
  held: no frame over 50 ms, on both hardware revisions, even while the
  enemy thinks.
  - CI gates on exact proxies (instruction counts, memory, size).
  - Device tickets measure the real thing.
  - Every number is provisional until its device ticket measures it.
- **What this doesn't change.** `D-2026-10-15.5` (targets, scope, game)
  - The MVP is still parity with the game.
  - The game's own Playdate port (game ticket 1025) is still parked
    until after launch, in the game repository. These tickets make the
    engine ready for it.
  - Steam itself (the partner account, Steamworks, the store page) stays
    the game's ticket 0903.

## 2026-10-16: modules, many kinds of game, procedural animation

Source: Nick, in a Claude Code session on 2026-10-16.

> "another inspiration hit me and that's rain world
>
> we should support plenty of modules for our engine, so that we don't
> overload devs, but one such module should be procedural animation like
> rain world has
>
> this will be very late addition since it won't tie into visions of
> shuyi game but it's something to think about that we should support a
> wide variety of game types in ways that make sense..."

Then:

> "the way I think about it is, high-level, a dev will set a direction
> and import non-conflicting modules to help them out. So for instance,
> if they decide they want a normal physics/animation system, they will
> use that. Or if they want procedural animation, we will have different
> primitives for that. And same for i.e. side scrolling perspective games
> vs top-down or isometric. Not to say that games can't transition
> perspectives, but we should make it very obvious OK this behavior is
> built for this type of game, this one for this type of game, here is
> how to transition between the two... make it smartly designed and well
> documented at all steps. And eventually we support a visual
> programming like Blueprints or Scratch"

**Rules:**

- **The engine grows in modules.** `D-2026-10-16.1` (features) A game takes only the modules it uses,
  and a developer learns only those. The default engine stays small.
  [ADR-0009](adr/0009-modules-a-small-default-engine-and-opt-in-crates.md)
  says what a module is; ticket 2003 builds the catalog and the way a
  game opts in.
- **A developer sets a direction, then adds modules that fit it.** `D-2026-10-16.2` (features) A
  direction is a choice per concern: the perspective (top-down grid,
  top-down free, isometric, side view), how bodies move and animate
  (drawn clips, rigid-body physics, procedural animation), and so on.
  Modules that answer the same concern differently are alternatives, and
  the engine says so instead of letting them clash.
- **It is obvious what each piece is for.** `D-2026-10-16.3` (features) Every module and kit says
  which direction it is built for. Where the type system can enforce it,
  it does: a side-view controller can't be used in a top-down stage.
- **Moving between directions is documented.** `D-2026-10-16.4` (features, docs) A game may change
  perspective between stages (ADR-0003 §1). Each supported move has a
  guide and an example. Ticket 2004 writes the guides, one per direction
  and one per move.
- **Many kinds of game, where it makes sense.** `D-2026-10-16.5` (features, examples) Each module names the
  kinds of game it serves and shows one in an example. A module is
  written when a kind of game needs it, not to fill a list.
- **Visual programming, eventually.** `D-2026-10-16.6` (tools, parking) "Blueprints or Scratch" is the same
  goal as on 2026-10-14. It stays the parked research ticket 1135
  (ADR-0005 §5: a graph is a view over text). Modules keep their
  settings as data, so a visual editor can show them.
- **Procedural animation is a module, and it is parked.** `D-2026-10-16.7` (features, parking) Bodies and
  limbs that move by rules each step instead of by drawn frames, as in
  Rain World.
  [ADR-0010](adr/0010-procedural-animation-bodies-limbs-and-strips.md)
  sets its design, and tickets 2701–2704 are `Parked:`. They start after
  the MVP and after the real-time tickets they build on, when Nick
  unparks them. Visions of Shuyi doesn't need them. **Narrowed by:** D-2026-11-28.28.
- **Inspired by, nothing copied.** `D-2026-10-16.8` (licenses) No name, creature, art or sound from
  Rain World goes into the engine or its examples.

## 2026-10-17: true 3D, HD-2D, and the GBA and DS

Source: Nick, in a Claude Code session on 2026-10-17.

> "I want you to add the following to the roadmap as engine features
>
> * So we added template support in future, with a create-react-app like
>   interface, I want to expand on this and add true 3D support (all
>   kinds, first person, third, top down with 3D models), and HD-2D (like
>   final fantasy remakes)
> * More port support, of course, not all hardware supports all
>   features, but anyway, I want GBA, and DS ports. Right now I think we
>   have native PC, with consoles planned, and Playdate in infancy. The
>   other targets require their own considerations."

**Rules:**

- **The engine is no longer 2D only.** `D-2026-10-17.1` (scope, features) This lifts "without 3D" from
  2026-10-14 (ADR-0003). 2D stays first: everything already planned
  comes before 3D, and the default engine stays 2D. 3D is modules a game
  opts into (ADR-0009).
- **Three 3D directions and one hybrid.** `D-2026-10-17.2` (features) Each is a template for
  `shuyi new`, with its guide and example, as every direction has
  (ADR-0009 §5–§6):
  - **first person**;
  - **third person**;
  - **top-down 3D**: an overhead camera over 3D models;
  - **HD-2D**: 2D pixel-art characters in a 3D diorama world, with
    lighting, depth of field and bloom, as in Square Enix's HD-2D games
    (Octopath Traveler, the Dragon Quest III and Live A Live remakes).
    It is drawn by a skin, so the rules of a 2D game, grid tactics
    included, run under it unchanged.

  [ADR-0011](adr/0011-3d-fixed-point-space-a-3d-view-in-the-frame-and-hd-2d-as-a-skin.md)
  sets the design. Tickets 3101–3109.
- **The GBA and the DS are export targets.** `D-2026-10-17.3` (targets) Each is a profile, a
  backend and a device ticket, as ADR-0008 set for every target.
  [ADR-0012](adr/0012-gba-and-ds-targets-capabilities-indexed-colour-two-screens-and-homebrew.md)
  sets the design. Tickets 3017–3027.
- **Not every target runs every feature.** `D-2026-10-17.4` (targets, features) A target's profile says what
  its hardware can do (3D or none, colours, screens, memory), and each
  module says what it needs. A game that uses something its target
  lacks doesn't export there: `shuyi check --target` names what doesn't
  fit, as the Playdate's controls rule does. The engine never drops a
  feature silently to make a game fit. Planned:
  - **GBA**: 2D only;
  - **DS**: 3D within its hardware's limits, HD-2D in a reduced form,
    and two screens;
  - **PC, the web, the Steam Deck**: everything.
- **Inspired by, nothing copied.** `D-2026-10-17.5` (licenses) No name, art or asset from Square
  Enix's games goes into the engine or its examples, and nothing of
  Nintendo's (logos, SDKs, firmware) goes into this repository.
- **All of it is parked.** `D-2026-10-17.6` (parking) Nothing in Visions of Shuyi needs 3D, HD-2D,
  the GBA or the DS, and the MVP is still parity with the game. Tickets
  3017–3027 and 3101–3109 are `Parked:` until Nick unparks them. **Narrowed by:** D-2026-11-28.28.
- **To ask Nick when unparked** `D-2026-10-17.7` (targets, parking) (each ticket's *Nick input* says which):
  - **Selling GBA and DS games.** Nintendo no longer licenses either
    system, so a game ships as homebrew: a ROM for flash carts and
    emulators, or a cartridge from a small publisher. Booting needs
    Nintendo's logo in the ROM's header. A lawyer's look is worth it
    before anyone sells one (3018).
  - **Which comes first**, 3D or the handhelds, if both are unparked.

## 2026-10-17: a wizard for new games, and MIDI music

Source: Nick, in a Claude Code session on 2026-10-17.

> "basically I want some create-react-app type command with templates and
> let it be extensible too but it should be like do you want top down?
> side scroller? and it can be both (i.e. transition between them) so let
> player tick off multiple
>
> and if they want physics engine, what kind of physics, if they want
> MIDI sound, what export targets they want to support, etc."

Asked when the wizard should be built, Nick chose **after the MVP**, the
recommended option. Asked whether MIDI should be parked, since the game
doesn't need it, he chose **parked**, the recommended option.

**Rules:**

- **`shuyi new` asks.** `D-2026-10-17.8` (tools) With no template named, it asks the questions a
  new game needs, one per concern, and each answer turns on what it
  needs. The questions:
  - the perspectives, more than one allowed: top-down, side view, and so
    on. With more than one, the new game gets a stage for each and a way
    to move between them;
  - how bodies move: no physics, the movement kit, rigid bodies, or
    procedural animation;
  - the music: recorded files, MIDI, or both;
  - the export targets, more than one allowed;
  - online play.
- **Every answer can be given without the questions** `D-2026-10-17.9` (tools), as flags or as a
  file, so agents and CI make the same games people do.
- **Templates can be extended.** `D-2026-10-17.10` (tools) A template is data, and anyone can write
  one. The engine's own templates use the same format.
  [ADR-0013](adr/0013-starting-a-game-a-wizard-over-the-catalog-and-templates-made-of-parts.md)
  sets the design. Tickets 2501–2505 build it, after the MVP.
- **Planned answers are shown, not offered.** `D-2026-10-17.11` (tools) An answer whose module
  isn't built yet, or is parked, appears with its ticket. It can't be
  picked until it is ready.
- **MIDI is a module, and it is parked.** `D-2026-10-17.12` (features, sound, parking)
  [ADR-0014](adr/0014-midi-music-sequences-and-a-sound-bank-in-a-module.md)
  sets its design. Tickets 2205 and 2206 are `Parked:` until Nick
  unparks them. Visions of Shuyi doesn't need them. **Narrowed by:** D-2026-11-28.28.

## 2026-10-18: real-time strategy at scale, visual novels, detective games

Source: Nick, in a Claude Code session on 2026-10-18.

> "I wanna be able to support high unit count RTS games and also visual
> novel style games and detective games..... make tickets parked for
> after visions of shuyi launches for all of these, I would imagine
> thousand+ unit count RTS games need advanced optimized AI routines
> provided"

**Rules:**

- **Three more kinds of game, each a module** `D-2026-10-18.1` (features) (ADR-0009): the engine
  names the kinds of game it serves, and these three join the list.
  - **Real-time strategy with a thousand units or more**, and the AI to
    run them: pathfinding shared by whole armies, units that steer
    around each other, squads, and computer opponents that manage an
    economy and an army. The engine provides these routines, so a game
    doesn't write them.
    [ADR-0015](adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)
    sets the design. Tickets 2705–2720, 2733 and 2734.
  - **Visual novels**: characters and backgrounds, text, choices, the
    backlog, skipping read text, going back, saves anywhere, a gallery,
    a route chart.
  - **Detective games**: clues, investigation scenes, deductions,
    testimony with contradictions, and a check that every case can be
    solved from what the player can find.

  [ADR-0016](adr/0016-visual-novels-and-detective-games-a-story-stage-a-case-file-and-a-fair-play-check.md)
  sets the design of both. Tickets 2721–2726 (visual novels) and
  2727–2732 (detective games).
- **"Thousand+" is a number the engine is tested against.** `D-2026-10-18.2` (features) The RTS
  module's performance budgets (2718) start at 1 000 units moving and
  fighting at 60 steps a second on the Steam Deck, with 5 000 as the
  stretch. Every number is provisional until its device ticket measures
  it, as ADR-0008 set.
- **The AI is the engine's, and it stays fair and deterministic.** `D-2026-10-18.3` (features) A
  computer opponent sees only what its side sees, unless its difficulty
  settings say otherwise, and it acts only through the commands a player
  could give. It thinks in work units, never time (ADR-0008 §6), so it
  decides the same on every device and replays stay exact.
- **All of it is parked until after Visions of Shuyi launches.** `D-2026-10-18.4` (parking) That is
  later than the other parked work, which waits for the MVP: these
  tickets wait for the game's release. Nothing in the game needs them.
  Tickets 2705–2734 are `Parked:` until Nick unparks them. **Revised by:** D-2026-11-28.28.
- **Inspired by, nothing copied.** `D-2026-10-18.5` (licenses) No name, character, story, art or
  sound from existing strategy games, visual novels or mysteries goes
  into the engine or its examples.

## 2026-10-19: a visual editor, and a debug view in real time

Source: Nick, in a Claude Code session on 2026-10-19.

> "add tickets for UI layer for visual code -- like Godot editor or
> Unreal Blueprints + seeing level layouts and collisions bounds and
> skeletons in realtime (debug mode)
>
> if it doesn't already exist in our roadmap"

**Rules:**

- **What already existed.** `D-2026-10-19.1` (tools) Visual scripting was the parked research
  ticket 1135 (2026-10-14, ADR-0005 §5: a graph is a view over text).
  It decided the graph, not an editor around it, and nothing showed a
  running game's layouts, bounds or skeletons.
- **The debug view comes after the MVP, not parked.** `D-2026-10-19.2` (tools) Tickets 2315 and
  2316 draw gizmos over the running game by channel, and pause and
  step it. They need nothing parked, and they help any game, Visions
  of Shuyi's grid maps included. They never come before the game's
  Chapter 1 work.
- **Each channel is parked with what it draws.** `D-2026-10-19.3` (tools, parking) Collision (2317),
  level layouts (2318), skeletons (2319) and 3D (2320) draw parked
  work. Each starts when that work is unparked and done.
- **The editor is parked, with 1135.** `D-2026-10-19.4` (tools, parking) Research on the workspace
  (2506), then its shell with a live view, a tree and an inspector
  (2507), then the graph panel (2508). It stays a view over text files:
  agents and git read the same files a person edits in it.

## 2026-10-19: a frame cap of 60 by default

Source: Nick, in a Claude Code session on 2026-10-19.

> "I want a default engine fps cap at 60
>
> this can be configurable by developer for their game, turned off
> explicitly, turned on to higher value whatever they like, and should
> respect vsync and VRR
>
> this is because too many engines make fps caps unlocked by default
> which causes even simple games to max CPU which just feels bad
>
> options menu should expose this and we can have a messaging system to
> change it safely i.e. engine::set_cap(120) --> and we have some
> promise or something similar in rust-native terms..."

**Rules:**

- **60 by default.** `D-2026-10-19.5` (features) A game made with the engine runs at most 60 frames
  a second unless its developer says otherwise.
- **The developer decides the default and the choices;** `D-2026-10-19.6` (features) the cap can be
  turned off, but only on purpose.
- **The player can change it** `D-2026-10-19.7` (features) on the options screen.
- **It never fights the display:** `D-2026-10-19.8` (features) with vsync or VRR the cap adds no
  stutter.
- **A game asks for a new cap and can check it took effect.** `D-2026-10-19.9` (features) Ticket
  2321.

## 2026-10-19: the platform layer goes in-house, and the end goal

Source: Nick, in a Claude Code session on 2026-10-19, after asking how
much the engine leans on frameworks. The check (crates.io and the
repositories, 2026-10-19): the core crates (`shuyi-core`, `shuyi-ui`,
`shuyi-assets`) use no framework. Only `shuyi-app` does, through
macroquad, quad-snd and gilrs. gilrs was released in January and May
2026, with commits into August 2026. quad-snd's last release was in May
2024, and the OGG and WAV readers it brings (`audrey`, `lewton`) were last
released in January 2021. The web build's saves (`quad-storage`) were
last released in August 2021, and `include_dir` in June 2024. miniquad,
under macroquad, draws with OpenGL, GLES, WebGL 1 and Metal, and its
README rules out Vulkan and DirectX 12.

> "I think probably at some point we can look at swapping this out for
> in-house. Anything else that's framework sized? text file parsing is
> fine, math is fine"

> "lets check the other deps make sure they have good maintenance...
>
> anyway here's my ordering and reasoning...
>
> 1st - replace gilrs bc that is scary af
> 2nd - replace quadsnd for same reason
>
> lets scope other candidates here...
>
> eventually - macroquad replace
>
> and super down the line - carve each of these new things into their
> own repos which we pull into engine
>
> but this will be super down the line bc we want to make the engine
> work well enough and I want them to be full fledged replacements
> first. Absolutely do not steal source code line by line.
>
> These will also be permissive use like the engine.
>
> And the end goal for my Shuyi engine is to be the #1 AI friendly Rust
> cross plat 2D engine (eventually 3D) with a wide variety of ports!!
>
> it should take less than an hour to make a wide port range game with
> basic functionality, like snake or mario. You should be able to say
> "make me snake game with shuyi engine" and ai can do it super quick,
> with a web ver, a playdate ver, etc. all done in not too many LOC."

Told that gilrs is maintained and quad-snd is the one that went quiet, he
chose **sound first**. Asked when the work starts, he chose **parked until
the MVP**. Shown the full list, he confirmed:

> "Yes: sound (with our own OGG/WAV readers), controllers, the two small
> ones (web saves, asset packing), then macroquad, then separate repos.
> All parked until MVP."

On graphics:

> "it looked like macroquad might be lagging on support for graphics
> libs like GL and Vulkan and Metal etc we should have a wide compat
> with all GFX libs"

**Rules:**

- **The end goal.** `D-2026-10-19.10` (scope) Shuyi Engine aims to be the most AI-friendly
  cross-platform 2D engine in Rust, 3D later, with many ports. The
  measure: an agent asked "make me a snake game with Shuyi Engine" makes
  it, with a web build, a Playdate build and the other targets, in under
  an hour and in few lines. Every new API is judged against it.
- **The platform layer goes in-house, in this order:** `D-2026-10-19.11` (platform)
  1. sound, replacing quad-snd and macroquad's audio. The research
     comes first (2902), then our own WAV, Ogg and Vorbis readers, a
     mixer and sound output on each platform (2210–2214, 3030–3032), if
     the research keeps that plan;
  2. controllers, replacing gilrs. The research comes first (2903), then
     2402 and 2403 if it keeps that plan;
  3. the two small ones: saves on the web, replacing `quad-storage`
     (3033), and putting a game's files in its binary, replacing
     `include_dir` (2215);
  4. macroquad itself: the window, its input and the graphics, through
     winit and wgpu with our own 2D renderer on top. The research comes
     first (3034).
  5. Each replacement moves to its own repository, which the engine
     depends on (2008). **Narrowed by:** D-2026-11-24.5.
- **All of it is parked until the MVP.** `D-2026-10-19.12` (platform, parking) Nobody starts these tickets
  until Nick unparks them. The repositories (2008) wait longer, until
  each piece is a full replacement, and Nick says when. **Narrowed by:** D-2026-10-31.5, D-2026-11-12.1, D-2026-11-22.1, D-2026-11-22.3, D-2026-11-22.6.
- **Written by us, never copied.** `D-2026-10-19.13` (platform, licenses) No source code is copied, translated
  line by line or closely paraphrased from another library. Each piece is
  written from the format's specification and the operating system's
  documentation. [ADR-0021](adr/0021-the-platform-layer-in-house-clean-room-pieces-in-their-own-crates.md)
  says how.
- **Same license as the engine.** `D-2026-10-19.14` (platform, licenses) Every new piece is MIT OR Apache-2.0.
- **Every graphics API, through wgpu.** `D-2026-10-19.15` (platform) The engine draws on Vulkan,
  Metal, Direct3D 12, OpenGL and GLES, and WebGL 2 and WebGPU on the
  web, not only what miniquad covers. Asked whether that meant writing a
  backend per graphics API ourselves, Nick said no:

  > "I mean... I don't wanna rewrite graphics bindings... so I think wgpu
  > is safe...?
  >
  > macroquad is higher level than this by a mile afaik."

  So the graphics go through `wgpu` (MIT OR Apache-2.0), which covers all
  of those APIs, and our own 2D renderer sits on top of it. 3034 plans
  it.
- **The window through winit; controllers and sound decided after
  research.** `D-2026-10-19.16` (platform) Told that Bevy (the engine Nick names as the one to rival
  someday) uses winit for its window, wgpu for its graphics, gilrs for
  controllers and rodio for sound (checked on crates.io, Bevy 0.20,
  2026-10-19):

  > "we can use winit since it's not really something I wanna
  > reimplement. The gilrs seems low stars and barely maintained so I
  > still plan to skip it... I feel like of everything, controller is
  > quite easy to add support for but this can be a 2 way door decision
  > and we can make it much later in the future after additional
  > research in a dedicated ticket. And for audio, we can look at our
  > options as well when we get there."

  So:
  - the window and its input go through `winit` (Apache-2.0), as in
    Bevy. Our own code is the run loop's glue and the 2D renderer;
  - controllers: the plan is still to leave gilrs, but how (our own
    code, or another library) is decided by a research ticket, 2903,
    before 2402 and 2403 start. It can be changed later either way;
  - sound: the same, with 2902 deciding before 2210–2214 and
    3030–3032 start. quad-snd still goes. **Narrowed by:** D-2026-11-24.5.

## 2026-10-20: Steam achievements and cloud saves get tickets

Source: Nick, in a Claude Code session on 2026-10-20, after a comparison
with Bevy 0.20 and Godot 4.6 found features no ticket covered, and two
of them (Steam achievements and cloud saves, and reading Spine's files)
were left as questions for him:

> "anyway make sure steam achievements and cloud saves are covered by
> some ticket so it's not lost"

So, taking the recommendation he was offered (he may veto it):

**Rules:**

- **The engine gets an achievements service with no store in it** `D-2026-10-20.1` (features) (3036):
  achievements and stats as data, a local backend for builds with no
  store, a test backend, an unlock notice and an achievements screen.
- **Steam goes under it, behind the `steam` feature** `D-2026-10-20.2` (features, targets) (3037): Steamworks
  achievements and stats, and saves in Steam Cloud (Auto-Cloud by
  default, the Cloud API when a game needs it). 1144 already puts
  Steamworks in the engine behind that feature for networking.
- **What stays the game's** `D-2026-10-20.3` (game, targets) (2026-10-15, game ticket 0903): the Steam
  partner account, the app id, the store page, and setting up the
  achievements and the cloud quota on the Steamworks site.
- `D-2026-10-20.4` (parking) Both tickets are parked like the rest, until after the MVP.

Reading Spine's files is still open: Nick asked for more checking first.

## 2026-10-20: the engine may read Spine's files, with a reader of our own

Source: Nick, in the same session, after the Spine Editor License
Agreement (last updated 2025-04-05, `esotericsoftware.com/spine-editor-license`)
and the `EsotericSoftware/spine-runtimes` repository were read. Section 2
of the agreement and its Exhibit A (the Spine Runtimes License) restrict
integrating Esoteric's runtime libraries, or works derived from them.
They say nothing about a reader written from the public format
documentation. The editor's own license terms (no commercial use of
Trial or Education work, Enterprise above the revenue threshold) bind
whoever makes the files.

> "to me it sounds like we can load spine output files so long as user
> is using their own ver of spine to make them...?"

Then:

> "Yes. Record in decisions.md that the engine may read Spine files with
> our own reader, written from the public format docs with no Spine
> code, and the user brings their own Spine license. Add a parked Spine
> JSON import ticket beside 2216 on PR 24."

So:

**Rules:**

- **The engine may read Spine's JSON and atlas files** `D-2026-10-20.5` (features, licenses) with a reader we
  write ourselves (2217, parked like 2216; the next entry makes this one
  of two paths). **Narrowed by:** D-2026-10-20.10.
- **It is written from Esoteric's public format documentation only.** `D-2026-10-20.6` (licenses) No
  code from the Spine Runtimes is copied, translated or read while
  writing it, so the engine is neither the Spine Runtimes nor a work
  derived from them. This is ADR-0021 §2's rule (written from
  specifications, never copied) applied to a file format.
- **The user brings their own Spine license.** `D-2026-10-20.7` (licenses) Making the files is
  between the user and Esoteric. The engine's docs say so, and say
  that Spine is Esoteric Software's trademark and the engine isn't
  affiliated with it.
- **The official runtimes stay out, for now.** `D-2026-10-20.8` (licenses) Wrapping them (as
  `rusty_spine` and `bevy_spine` do) is allowed by Esoteric. Each
  developer who builds a game with them needs their own Spine license
  (Section 2.4), and with it may ship the game to players who have none
  (Section 2.2). But the runtimes' license isn't one of the permissive
  licenses ADR-0002 §8 allows, so using them is a separate decision for
  Nick. **Narrowed by:** D-2026-10-20.10.
- `D-2026-10-20.9` (licenses) This is a reading of the license, not legal advice. If Esoteric ever
  objects, or changes its terms to cover the file format, the reader
  stops shipping until Nick decides again.

## 2026-10-20: Spine import: an Essential license or our own reader, picked when unparked

Source: Nick, in the same session, after the entry above was corrected:
Esoteric allows its runtimes inside an engine, as long as each developer
who builds with them has a Spine license, and a developer with one may
ship a game to players who have none. On Esoteric's forum (thread 26587,
2024-07-25), Esoteric's Nate confirms that Essential or Professional is
enough (below the $500k revenue threshold) to put the runtimes into any
number of one's own products.

> "sounds like probably essentials license is all we would ever need and
> it's $69 so I might just pull the trigger if we get to this milestone.
> Otherwise we can park the ticket as TBD between essentials license and
> our own reader but I have a feeling our own reader would cost more than
> $69 in tokens"

So:

**Rules:**

- **Spine import stays parked** `D-2026-10-20.10` (features, parking) (2217), and its first step is Nick's
  pick between two paths:
  - **A. The official runtime under an Essential license** ($69,
    checked 2026-10-20), in an opt-in `shuyi-spine` module. Nick leans
    this way: our own reader would likely cost more than $69 in tokens.
  - **B. Our own reader**, written from the public format docs with no
    Spine code, as the entry above sets out.
- **If he picks A** `D-2026-10-20.11` (licenses, money), it carries duties to record then:
  - an exception to ADR-0002 §8 for that one crate: its license is the
    Spine Runtimes License, not a permissive one. It is never on by
    default, and the engine's repository holds no Spine code;
  - every developer who turns it on needs their own Spine license, and
    the module's docs say so;
  - the Essential license is for one named user (Nick), and ends if
    revenue, investment or financing passes $500k in 12 months. What was
    integrated while it was valid may still ship (Section 2.2); new
    integration then needs Enterprise. (Refined in the next entry: the
    engine needs no license of Nick's to carry the runtime.)

## 2026-10-20: Spine and a free engine; the game never uses Spine

Source: Nick, in the same session:

> "given our engine is intended to be FOSS I think this $500K doesn't
> apply, and visions of shuyi will never use spine so it should be
> stripped in shipping"

What the terms say about it (the Spine Runtimes License, Exhibit A, and
the `spine-runtimes` README, read 2026-10-20; not legal advice):

- **A free engine needs no license of Nick's to carry the runtime.**
  Exhibit A's second branch lets anyone integrate the runtimes into
  software free of charge, as long as each user of that software has
  their own Spine license. The README says toolkits usually take this
  branch. So `shuyi-spine` takes it: the engine pays nothing, and each
  developer who turns the module on brings their own license.
- **The $500k threshold is about the license holder, not the product.**
  It counts all of the holder's revenue, investment and financing, so a
  game's sales count even when the engine is free. It matters only for
  whoever holds an Essential or Professional license: each developer for
  their own games, and Nick only if he holds one to test the module
  (running it is using it). If Nick's revenue passes $500k, testing the
  module needs Enterprise, or a maintainer with their own license.
- **Visions of Shuyi never turns `shuyi-spine` on.** The module is
  opt-in and never a default feature, so the game's builds hold no Spine
  code. The game's own `cargo deny` allows no Spine license, so the
  module can't come in by accident.

So path A of 2217 no longer needs Nick to buy anything for the engine.
He needs a license only to test the module himself.

## 2026-10-20: everything on Bevy's homepage, and a website like Bevy's

Source: Nick, in a session of this repository:

> "every feature outlined on Bevy's homepage should be available in
> Shuyi engine at some point in the not so distant future.
> https://bevy.org/ Ensure we have all features outlined there like hot
> reload, fast compile, ECS system (perhaps optional)"

> "also would be good if we have extensive documentation, a robust
> tutorial, a newspage with automatic changelog, a devlog if I want to
> post a manual update to community, and some sponsor segment. probably
> hosted on github pages to start and can use custom domain later."

Asked when the work happens, he chose the recommendation: **"New after
MVP"**. Asked how people sponsor the engine: **"GitHub Sponsors +
Ko-fi"**. Asked how he posts a devlog:

> "just a normal blog that's hosted in a larger dev website the way Bevy
> does it... I can pick if I wanna use claude or use my own hands and
> brain..."

So:

**Rules:**

- **Every feature on Bevy's homepage (read 2026-10-20) has a ticket.** `D-2026-10-20.12` (features, benchmarks)
  The list and where each one lives is in `docs/ROADMAP.md`, *Bevy's
  homepage*. Features no ticket covered get new tickets.
- **The new engine tickets come after the MVP, not parked.** `D-2026-10-20.13` (features, parking) They are
  ordinary tickets, picked up once the MVP's are done. The ECS is
  **optional**: an opt-in module beside the arena of plain structs
  (ADR-0003 §4 stays the default).
- **Bevy features already parked stay parked** `D-2026-10-20.14` (parking) until Nick unparks them:
  3D (3101–3109), the wgpu renderer (3034, and 2326–2328 on it),
  skeletal animation (2105), and mobile (3015). New tickets that need
  them are parked with them. **Narrowed by:** D-2026-11-28.28.
- **The website is part of the MVP.** `D-2026-10-20.15` (docs, scope) It replaces the docs site in
  1132, which keeps the community files. It is on GitHub Pages, with
  room for a custom domain later (parked until Nick asks; buying a
  domain costs money). It has extensive docs, a tutorial, a news page
  with a changelog made automatically, a blog, and a sponsor page. **Narrowed by:** D-2026-11-30.3.
- **The blog is an ordinary blog on the website, like Bevy's news.** `D-2026-10-20.16` (docs) A
  post is a Markdown file. Nick writes it himself or asks Claude for a
  draft; either way it is his choice, and merging it publishes it.
- **Sponsors through GitHub Sponsors and Ko-fi.** `D-2026-10-20.17` (money) Nick enrolls in both
  himself (money, bank and tax details are his). The ticket lists his
  steps and checks both platforms' fees on the day.

## 2026-10-20: a second comparison, with Unity and Unreal; the engine is built for one game first

Source: Nick, in a session of this repository:

> "I want to ensure we're on track for long-term maintainability, and
> the ability to have a competitive edge. Check our current features,
> our planned features, against the best Rust engine (Bevy, presumably)
> and the best normal game engine (presumably Godot, Unreal, or Unity).
> See if there are obvious gaps in our planned features, or the way we
> are building towards our goals, against these benchmarks."

The comparison (2026-10-20) read Bevy 0.20, Godot 4.7, Unity 6 (6.3 LTS
and 6.6), Unreal Engine 5.8, and the 2D engines GameMaker, Defold and
Construct 3. It looked at features, and at how the engine is built:
its process, its architecture, its upkeep over years and its edge. It
found about 118 gaps a ticket could close, in three groups. Asked when
each group happens, Nick chose the recommendation, **"Split by
group"**:

- about 14 small protections for the code go in the MVP, before the
  first release: a check that names API breaks, Dependabot, a build of
  Visions of Shuyi against the engine's `main`, governance, license
  notices in web builds, and logs and error codes agents can read;
- about 75 features most 2D games expect come after the MVP, not
  parked;
- about 26 for things the game doesn't need stay parked.

Asked whether the real-time work that his end goal's snake and Mario
need should be unparked:

> "unless these real-time work tickets overlap with visions of shuyi
> they should be parked until visions of shuyi is complete since it's
> the first game I want to be launched with the engine... think like
> how Jonathan Blow is handling his Jai programming language, its
> primarily built for one game but it happens to handle a lot of games"

Asked which new kinds of game get parked tickets, he picked
**roguelikes**, **a gallery of small games** and **hex grids**.

**Rules:**

- **Built for one game first.** `D-2026-10-20.18` (scope, game) As Jai is built for Jonathan Blow's
  games, the engine is built for Visions of Shuyi first, and happens to
  handle many other games. Work the game doesn't need never goes ahead
  of work it does.
- **Real time waits for the game's launch.** `D-2026-10-20.19` (parking, game) The real-time tickets
  (1119–1125 and 1127), and the tickets built on them (1126, 1128,
  2106, 2317, 2318, and this comparison's real-time tickets), are
  parked until Visions of Shuyi launches, not only until the MVP. This
  replaces "after the MVP" (2026-10-14) for them. What the game needs
  comes sooner:
  - the game's ticket 0060 (the army walks around freely) still
    unparks 1119–1125;
  - a piece the game asks for through its `engine-change` skill is
    split out and unparked on its own. **Narrowed by:** D-2026-10-30.1, D-2026-11-28.28.
- **The end goal waits with it.** `D-2026-10-20.20` (scope, parking) Snake and a platformer need that
  real-time work, so they come after the launch too. Until then the
  agent check of the end goal measures turn-based games.
  [`ROADMAP.md`](ROADMAP.md), *The end goal*, shows the chain. **Revised by:** D-2026-10-30.5.
- **The protections are in the MVP,** `D-2026-10-20.21` (scope, releases) and the first release (2005) waits
  for the ones a release needs. [`ROADMAP.md`](ROADMAP.md), phase 2,
  lists them. **Narrowed by:** D-2026-11-01.9.
- **The features most games expect come after the MVP, not parked.** `D-2026-10-20.22` (scope, features)
  [`ROADMAP.md`](ROADMAP.md), phase 3, lists them in order. Some take
  the turn-game half of a parked ticket (the mouse in menus and on grid
  maps from 1121, rotated sprites and drawn shapes from 2703); the
  real-time half stays parked.
- **Three more kinds of game, parked until after the launch.** `D-2026-10-20.23` (features, parking)
  Roguelikes, a gallery of small games and hex grids join the kinds of
  game the engine serves (ADR-0009). Under the rule above they wait for
  the launch, as real-time strategy, visual novels and detective games
  do (2026-10-18), not only for the MVP. Nick may veto that reading. **Revised by:** D-2026-11-28.28.
- **Decisions left for later** `D-2026-10-20.24` (scope) are in the tickets that need them
  (`nick_input`): how much the scheduled agent check may spend, paid
  code signing, a backup owner and the repository's settings, sending
  crash reports, the community directory and the names of other
  people's modules, phones' browsers as a target, machine-translated
  engine screens, and stores beyond Steam.

## 2026-10-21: the crate names are held on crates.io

Asked whether the `shuyi-*` names were free on crates.io, Claude checked
the 55 names the docs and tickets plan: none was taken, and a search for
"shuyi" found no crate at all. Ticket 2005 allowed holding the names
early with empty 0.0.0 versions. Nick:

> "is kebab case standard for Rust crates? if so, I guess get a headstart
> on 2005 and reserve the 6 for now"

Claude answered that both styles are common on crates.io (`tokio-util`,
`serde_json`), that crates.io treats `-` and `_` as the same name, and
that code writes `shuyi_core` either way, so the names stay as chosen.

**Rules:**

- **Six names are held.** `D-2026-10-21.1` (names) `shuyi-core`, `shuyi-assets`, `shuyi-ui`,
  `shuyi-platform`, `shuyi-app` and `shuyi-cli` were published on
  2026-10-21 as empty 0.0.0 placeholders, owned by `Zafnok`. Each is a
  library with no code, both license files, and a README that points
  here. The repository's own crates stay `publish = false` until 2005.
- **The token.** `D-2026-10-21.2` (names) Nick made it for this run only: the `publish-new`
  scope, the crates `shuyi-*`, a short expiry. It was revoked after the
  run. Its value is recorded nowhere.
- **Only these six.** `D-2026-10-21.3` (names) The other planned names (`shuyi-sound`,
  `shuyi-playdate` and the rest) are not held. crates.io forbids
  holding names "for a prolonged period" with no development behind
  them, so each is published when its crate is real. (A seventh,
  `shuyi`, followed on 2026-10-22: see *the bare name `shuyi` is held
  too*.) **Narrowed by:** D-2026-10-22.7.
- **2005 publishes the next version of each** `D-2026-10-21.4` (names, releases) through trusted
  publishing, with no publish by hand.

Told that the placeholders would be published, Nick added:

> "yea for now we're just doing name reservation, not any publishing
> until we're more stable unless we have to in order to keep the name
> reservation"

- **No real version before the engine is stable.** `D-2026-10-21.5` (releases, names) The placeholders
  hold the names; 2005 still waits for the MVP and the protections it
  is blocked by. The names do not hurry it. **Narrowed by:** D-2026-11-05.5.
- **Unless the names are at risk.** `D-2026-10-21.6` (names, releases) If crates.io questions a
  placeholder (its policy lets the team ask an owner to justify a
  crate before removing it), the answer points at this repository's
  activity. A real version goes out early only if that is what keeping
  the names takes, and Nick is asked first.

## 2026-10-22: weather, day and night, voice chat and ray tracing get tickets

Source: Nick, in a Claude Code session on 2026-10-22:

> "some random thoughts I have are supporting weather system, day/night
> cycle, and proximity audio and voice chat (voice chat in multiplayer
> enabled games)
>
> also raytraced path traced visuals and audio"

Told which already had tickets and which were engine or game, and that
ray tracing would be a poor fit for the small targets, he added:

> "I mean obv the ray and path tracing would be for diff comp targets
> like PC, new gen consoles and wouldn't be shipped for i.e. GBA... we
> already have feature toggles and target toggles in our roadmap
> right...?"

He then chose to have parked tickets written for the gaps.

**Rules:**

- **Proximity audio already had a ticket** `D-2026-10-22.1` (sound, parking): 2363 (positional 2D sound),
  parked with the real-time work.
- **A day and night is engine look, the day's meaning is the game's.** `D-2026-10-22.2` (features)
  2369 blends named lights over the game's own clock; when shops close
  or what comes out at night stays the game's.
- **Weather's rules are the game's.** `D-2026-10-22.3` (features) 2370 brings its look and sound
  together (particles across the view, a tinted overlay, a looped
  sound, a fade between them); what rain or snow does is the game's.
- **Voice chat is researched first, and shipping it is Nick's call.** `D-2026-10-22.4` (networking)
  2910 ends with a question to him on the duties it brings
  (moderation, minors, the stores' rules).
- **Ray and path tracing are an opt-in module for PCs and current
  consoles.** `D-2026-10-22.5` (features) It is behind a new `ray_tracing` capability (ADR-0012 §1,
  3017) that the Playdate, the GBA and the DS never have, and is
  optional by default, so a game that turns it on still runs elsewhere
  with its usual look. 2911 researches light (3D and 2D) and sound.
- `D-2026-10-22.6` (parking) All four tickets are parked like the rest, until Nick unparks them or
  the game asks for one.

## 2026-10-22: the bare name `shuyi` is held too

Asked whether more crate names should be held, Claude checked crates.io
again: the six placeholders are live, and `shuyi` was still free. Ticket
2003 plans a crate by that name (`crates/shuyi`): it re-exports the other
crates and has one feature per module, so it is the one crate a game
adds and the name people type first. The 2026-10-21 run left it out only
because the crate doesn't exist yet. Nick:

> "Yes, hold `shuyi` too."

**Rules:**

- **`shuyi` is held** `D-2026-10-22.7` (names) as an empty 0.0.0 placeholder like the six (a
  library with no code, both license files, a README that points here),
  owned by `Zafnok`. A crate with real work planned behind it (2003)
  fits the 2026-10-21 rule against holding names with nothing behind
  them.
- **The token.** `D-2026-10-22.8` (names) The 2026-10-21 token's crate scope `shuyi-*` doesn't
  match the bare name, and it was revoked anyway. Nick made a new one
  for this run only: the `publish-new` scope, the crate `shuyi` only, a
  short expiry, revoked after the run. Its value is recorded nowhere.
- **Still no defensive names.** `D-2026-10-22.9` (names) `shuyi-engine` (the repository's name)
  and `shuyi_engine` are free, but no crate is planned under them, so
  they are not held; crates.io's policy is against exactly that. The
  planned module crates are still published when each is real.
- **2003, not 2005, publishes its first real version** `D-2026-10-22.10` (names, releases), since 2003
  (after the MVP) is where the crate is written. It goes through trusted
  publishing like the others, with no publish by hand.

## 2026-10-22: dungeon crawlers, Diablo-likes and more roguelike pieces, engine-shaped, with a demo per genre

Source: Nick, in a Claude Code session on 2026-10-22:

> "another game type I like a lot is Wizardry first person dungeon
> crawler, especially the intro to Variant Daphne... what I would want
> most is a single player party blobber (i.e. 1 character only not 4 or
> 6 party) but anyway support for any character amount is ok... but if
> we can have tickets to add support for this type of game too, however
> you think makes sense to add it or if you think all the tickets in our
> backlog will already support it you can let me know too"

While the tickets were being written, he added:

> "I also want support for roguelikes, and Diablo-likes"

> "ensure these are all 'engine-shaped' tickets and not 'game-shaped'
> tickets -- be sure they pass the bar to be engine features or provided
> templates rather than specific game features shipped in an engine"

> "though certainly we can build one of each genre as a demo of the
> engine..."

**Rules:**

- **Nothing in the backlog served a first-person crawler.** `D-2026-10-22.11` (features) The grid kit
  has cells, not walls between them, and nothing drew a grid from
  inside or ran a party RPG. ADR-0033 adds two modules: `shuyi-crawl`
  (the labyrinth: 2741–2744, 2753, 2755) and `shuyi-rpg` (a party of
  any size, sheets, items, battles, abilities, encounters, shops:
  2745–2752), with the example and template in 2754.
- **A party of one comes first.** `D-2026-10-22.12` (features) Every part of `shuyi-rpg` is tested
  with a party of one and a full one. The crawler template starts with
  a party of one (`max: 1`); raising `max` gives a full party with no
  other change.
- **Daphne's opening needs nothing new.** `D-2026-10-22.13` (features, game) It is a cinematic, then
  dialogue over the labyrinth's view before the first step. The crawler
  example has an opening of that shape, with its own story.
- **Diablo-likes** `D-2026-10-22.14` (features) get ADR-0034: a `shuyi-action` module for real-time
  hits, skills, packs and the HUD, loot rolled from affix tables and an
  inventory grid in `shuyi-rpg`, and waypoints in the default crates
  (2756–2764). They wait for the real-time work, like the rest of it.
- **Roguelikes already had tickets** `D-2026-10-22.15` (features) (2118–2120, 2735). The gaps were a
  turn order by speed (2765), a message log (2766), progress kept
  between runs (2767), and the genre's habits in its template (2768).
- **The bar for engine work** `D-2026-10-22.16` (features, scope) (ADR-0033 §17). A piece goes in an engine
  crate when at least two different kinds of game would use it as it
  is and it names no game's content. A genre's habit (Wizardry's
  trapped chests, a town of an inn and a temple, permadeath, potions
  that look different each run, a town portal) goes in that genre's
  template, as code and data the new game owns, edits or deletes. Each
  engine ticket says which kinds of game use it.
- **One demo per genre.** `D-2026-10-22.17` (examples, licenses) Each genre's example is a small complete game
  made only from the engine, with its own story, numbers and art made
  for it, copying no other game. It is also the genre's integration
  test.
- `D-2026-10-22.18` (parking) All of it is parked until after Visions of Shuyi launches, like the
  other kinds of game. The 3D labyrinth skin (2753) also waits for the
  3D work. **Revised by:** D-2026-11-28.28.

## 2026-10-24: perf traces agents can read, in the MVP, with the live link

Source: Nick, in a Claude Code session on 2026-10-24, while the skill
pack (1134) was being worked:

> "we should also have easily agent-readable / streamable perf traces
> when building in debug -- both timings and heap snapshots"

The frame profiler (2325) and memory in the debug view (2368) draw such
numbers on screen, and both are parked. 2368 left "the reading in the
contract's answers or over the live link" to a follow-up "if an agent
or a developer asks for it". The follow-up is six tickets: frame times
and spans as data, the trace through `run`, MCP and a running build's
file, a heap counter, memory tags, heap snapshots in the trace, and the
trace over the live link. None of them needs the debug view.

Asked when those tickets happen, he chose **"In the MVP"**. The
recommendation was after the MVP, not parked. Asked where the part over
the live link goes, since the live link (2521) came after the MVP, he
chose **"Move 2521 into the MVP"**. The recommendation was a trace file
in the MVP and the link part later.

**Rules:**

- **Perf traces are in the MVP:** `D-2026-10-24.1` (tools, scope) frame times and spans (3063), the
  trace through `shuyi run`, MCP and a running build's file (2553), the
  heap counter (3064), memory tags (3065), heap snapshots and diffs in
  the trace (2554), and the trace over the live link (2555).
  [`ROADMAP.md`](ROADMAP.md), phase 2, has their order.
- **The live link (2521) is in the MVP.** `D-2026-10-24.2` (tools, scope) The link for the web build and
  a Steam Deck on the LAN (2522) stays after the MVP.
- **Only debug builds measure,** `D-2026-10-24.3` (tools) and a new game's debug builds count
  the heap with no setting to turn on, so the traces are there when an
  agent asks.
- **The on-screen views stay parked.** `D-2026-10-24.4` (tools, parking) 2325 and 2368 draw what these
  tickets measure, and wait for Nick as before.

## 2026-10-24: local split screen for two to four players, parked

Source: Nick, in a Claude Code session on 2026-10-24:

> "add parked tickets for adding local split screen multiplayer, both
> vertical and horizontal, and lets say even 3 or 4 player split
> screen. These will be parked since they're not needed for Visions of
> Shuyi"

Seats (2406) and a viewport per world layer with one fixed split per
player count (1120) were planned already. What no ticket had: a choice
of layout (two side by side or stacked, the three-player shapes, four
as a square or strips), a view per seat with its camera, the spare
quarter with three players, a check that views fit a small screen, a
listener per view, an example and a template part.

**Rules:**

- **Split screen is parked** `D-2026-10-24.5` (features, parking) with the rest of the real-time work, until
  Nick unparks it: 2385 (the layouts and the player's pick), 2386 (a view
  per seat and the check per target), 2387 (a listener per view), 2774
  (the example) and 2775 (the template part). **Revised by:** D-2026-11-28.28.
- **Up to four players** `D-2026-10-24.6` (features), the same cap as 2406's seats.
- **Both directions for two players** `D-2026-10-24.7` (features): side by side (a vertical
  divider) and stacked (a horizontal one). The game says which it
  allows, and the player picks among them in the options.

## 2026-10-26: an A/B against Bevy, on a maze chase, parked with real time

Source: Nick, in a Claude Code session on 2026-10-26:

> "can we do an A/B test how easy it is, how many LOC it takes, to make
> a Pac-Man clone in say Bevy vs Shuyi Engine? We can host an example on
> our github pages and in our samples or wherever we're committing
> these"

A maze chase runs in real time, and the real-time work (1119, 2739) is
parked until Visions of Shuyi launches (2026-10-20, above). Built today,
the Shuyi side would fake real time, the pattern 2739 says no agent
should write. Asked how to go, with four options (a turn game compared
now; unpark real time for it; the maze chase as-is today; a parked
ticket), none marked as recommended, he chose **"Ticket it, parked"**.

Then, on what the A/B is for:

> "our goal should be 1) agent can one shot games easier with 2) less
> friction and 3) more deterministic handling (i.e. we have skills and
> MCP) and 4) approx equal LOC (this matters less since it's agent first
> engine but would be a less subjective benchmark)"

**Rules:**

- **The A/B is parked** `D-2026-10-26.1` (benchmarks, parking) with the real-time work, until Nick unparks it:
  2776 (the maze chase, Shuyi's reference) and 2562 (the A/B itself).
  Unparking 1119 and 2739 doesn't unpark these; Nick says. **Revised by:** D-2026-10-30.1.
- **What it measures, in this order:** `D-2026-10-26.2` (benchmarks) whether an agent makes the game in
  one shot, the friction on the way (failed builds, retries, minutes,
  tokens), how deterministically it checks its work (replays, the
  contract and MCP, against looking at the screen), and the lines it
  writes. Lines count least, but they are the measure least open to
  argument, so they are always reported.
- **The same task on both sides:** `D-2026-10-26.3` (benchmarks) the same agent, model, prompt (only
  the engine's name changes), time box and budget, run several times
  each.
- **Its games and its numbers go on the engine's GitHub Pages** `D-2026-10-26.4` (benchmarks, docs), and the
  games' code is committed in this repository. The agents' transcripts
  are not published unless Nick says.
- **It is a maze chase, not Pac-Man.** `D-2026-10-26.5` (examples, licenses) Pac-Man is Bandai Namco's
  trademark, so the A/B uses no name, character, maze layout, sound or
  art from it. Nick may veto this rule.

## 2026-10-26: no build of Visions of Shuyi here; the game's pin moves find its breaks

Source: Nick, in a session of the game's repository, asked whether 2014
(a CI job building the game against each engine PR and nightly `main`)
was still needed now that the game moves its pin by a watcher:

> "the pin system seems better, than having to run whole CI for game as
> well as engine which is what 2014 seems to suggest... should we not
> just axe 2014? [...] I think it's wholly unnecessary"

On 2026-10-20 (*a second comparison*, above) he put "a build of Visions
of Shuyi against the engine's `main`" among the MVP's protections, and
2014 was that build. Since then the game's watcher on this repository's
`main` (game ADR-0096) files an `engine-pin` issue within minutes of a
public API change and within 48 hours of any other change, and each pin
move builds the game and runs all its tests. A break shows within two
days, a few PRs at a time, not weeks later mixed with every change since
(2014's reason). 2010's `api` job names each API change on the PR
itself. Of the game's first five pin moves, three engine PRs needed a
change in the game, each made in the pin move's own PR.

**Rules:**

- **2014 is dropped:** `D-2026-10-26.6` (game, process) its file is deleted, and its number isn't reused.
  This repository's CI builds no copy of the game.
- **The game finds its own breaks** `D-2026-10-26.7` (game, process) at its pin moves (the game's
  `engine-pin` skill). An engine PR that knows it breaks the game says
  so in its `Breaking:` line (2010), as before.
- **The first release (2005) no longer waits for 2014.** `D-2026-10-26.8` (game, releases) When the game
  moves from the git revision to released versions, the game's ticket
  for the move keeps its pin moves working on versions.

## 2026-10-28: pictures in the book, a playground, and a site that keeps up with the tickets

Source: Nick, in a session of this repository, after the book (2802)
went up, and while 2808 (`llms.txt`) was in its pull request:

> "would be good if the book/site also included some screenshots of how
> things play together, plus a playground, plus if it auto updates as
> tickets complete (I know the index.html auto updates but the
> subdirectories like book idk if they auto update as more stuff gets
> added or not yet)."

> "and the same note for llms.txt"

**Rules:**

- **The book shows the engine at work:** `D-2026-10-28.1` (docs) its chapters carry pictures of
  a game running, made by the engine's own tools from a script and
  checked like the book's code, so a picture can't go stale (2813).
- **The site has a playground:** `D-2026-10-28.2` (docs, money) a game playing in the page beside its
  data files, which a reader edits and runs again with no install. It
  edits files, not Rust code: compiling Rust in the browser needs a
  build server, which costs money (3069, 2814). **Narrowed by:** D-2026-11-17.3.
- **What the site says follows the tickets.** `D-2026-10-28.3` (docs) The home page's feature
  cards take their status from the tickets they name, and a change to a
  public item changes the book or says why not (2815). `llms.txt` and
  `llms-full.txt` are made from the Learn pages at each deploy (2808),
  so they follow the book, and the pictures and the playground are in
  them too.

## 2026-10-30: real demos: snake, the maze chase and the A/B unparked

Source: Nick, in a session of this repository:

> "we need better demos. hello, grid is garbage it's too easy and
> simple. now that our engine is growing robust we can have real demos,
> like snake or pac-man. I think we had pac-man clone referenced in the
> tickets parked behind realtime. what's the golden path to get there"

Shown the chain (2115, 1119's tick part, 2739, 2776, 2562) and that
real time waits for the game's launch (2026-10-20, above):

> "I think we've already unblocked visions of shuyi entirely from an
> engine perspective and now we're just doing victory laps. so this is a
> good time to add more features."

On that day the game's open requests here were wide glyphs and the line
breaking of Chinese and Japanese text (2301–2303), scripts (2101,
2102) and two tidy-ups of the bots (2133, 2544). None held up the game.
Asked how far the unpark reaches (all 30 real-time tickets, the demo
chain alone, or every one of the 193 parked tickets), he chose **"Just
the demo chain"**. Asked whether the A/B against Bevy unparks too, with
the cost of its agent runs, he chose **"After the maze chase"**.

**Rules:**

- **The demo chain is unparked** `D-2026-10-30.1` (parking, examples, benchmarks), in this order:
  - 2115 (timers, already open);
  - 2137, 1119's tick part split out of it: `TickSim`, records that
    replay, and `TickDriver` with the latch that gives each press to
    one step;
  - 2739 (snake and the arcade template part);
  - 2776 (the maze chase example);
  - 2572 (the maze chase's eval task, split out of 2776 so the game
    doesn't wait for the eval);
  - 2562 (the A/B). It still asks Nick what it may spend before any
    agent runs.
- **The rest of real time stays parked** `D-2026-10-30.2` (parking), 1119 among them, now
  fixed-point numbers and the entity arena, after 2137. So do
  collision, cameras, the platformer, and the brick-breaker and the
  shooter (2738). The 2026-10-20 rule holds for them. A gap the demos
  find becomes a ticket, open if a demo needs it, parked if not. **Narrowed by:** D-2026-11-28.28.
- **The game still comes first** `D-2026-10-30.3` (game) when it asks for something: a request
  from the game goes ahead of the demo chain.
- **Not Pac-Man** `D-2026-10-30.4` (examples, licenses) (2026-10-26): the maze chase takes no name,
  character, maze, sound or art from it.
- **The end goal's snake is measured again** `D-2026-10-30.5` (scope, examples): the agent eval's snake
  task gets its reference (2739) and is graded in CI (2524's grader, CI's
  job in 3421).

## 2026-10-29: a ticket is one PR of about 1,500 changed lines or fewer

Source: Nick, on the limit of about 600 changed lines:

> "Engine work is more technical than game so 1500 is about right there"

**Rule:** `D-2026-10-29.1` (process) a ticket is one PR of about 1,500 changed lines or fewer, without
fixtures and snapshots (the `write-ticket` skill). Estimates and periodic checks
keep to it, and no CI check measures a PR.

## 2026-10-31: sound takes the hybrid path behind automated parity gates

Source: Nick, after asking to do research ticket 2902 and reading the
ownership options and their implementation risks:

> I want A but only if we can have some way of automated parity checking (speed + correctness). Additionally A should be surrounded by a first ticket which gates progress (i.e. do not immediately rm quad-snd) and slowly reduces dependency on it as we get confirmation each goal has been met... and end ticket removes it after everything is checked out

**Rules:** `D-2026-10-31.1` (sound, platform) choose the hybrid ownership plan: library codecs and desktop
output, an owned small mixer and current-loader browser bridge. A first
ticket (2573) must establish working automated correctness and speed
checks before replacement implementation starts. Keep old and new paths
side by side; advance each stage only after its comparative checks pass.
A final ticket (3079) removes quad-snd and macroquad audio only after all
consumers and required behavior qualify. The research request unparks
2902 alone; the replacement and parity build tickets stay parked. The
technical plan is [ADR-0066](adr/0066-sound-uses-library-codecs-and-output-with-an-owned-mixer-and-parity-gates.md). **Narrowed by:** D-2026-10-31.5.

## 2026-10-31: public demo defenses get a ticket track

Source: Nick, after research into AI-assisted video imitation, demo extraction,
binary analysis, watermarking and capture controls:

> "ok all of these countermeasures are worth a ticket track so go ahead and make tickets in engine repo and make a pr"

**Rules:**

- `D-2026-10-31.2` (security) Preserve separate tickets for what a game discloses, what its final
  package contains, hosted previews, release identity and bounded
  experiments. A future implementation still follows one ticket, one
  branch and one PR.
- `D-2026-10-31.3` (security) The ticket track does not claim that a public clip can be made
  human-readable and reliably AI-inaccessible. Measure video and binary
  hardening before promising it as protection.
- `D-2026-10-31.4` (security, networking, parking) Hosted networking work stays parked until Nick explicitly unparks
  it. Putting it in the backlog is not starting that work. **Narrowed by:** D-2026-11-23.1, D-2026-11-25.5.

## 2026-10-31: the sound build chain starts now, ahead of the MVP

Source: Nick, in a Claude Code session, after asking to do 2573 and being
asked whether to unpark it alone, unpark the chain, or keep it parked until
the MVP as decided on 2026-10-19. His answer:

> "Unpark the whole chain"

**Rules:** `D-2026-10-31.5` (sound, parking) 2573, 2210, 3030, 3031, 3032, 2397 and 3079 are no longer parked.
This commits to leaving quad-snd now rather than after the MVP. Everything
else about the plan of 2026-10-31 above holds: they run one ticket at a time,
in the order of their blockers, each behind 2573's gates, and only 3079
removes quad-snd. The controllers, the two small ones and macroquad, the
later steps of the platform layer's plan, stay parked. **Narrowed by:** D-2026-12-14.1.

## 2026-10-31: the sound replacement stays reversible

Source: Nick, in a Claude Code session, while 2573 was being worked:

> "btw, quad-snd replacement and the whole chain should be easily reversible if we encounter an unclimbable hurdle. Ensure this is the case"

> "btw by reversible I mean... say we hit a roadbump and it adds 50 more tickets at that point I might decide (not as a rule, so don't independently decide for me) that it's not worth it and to scrap all progress. It should be a clean revert no matter what stage im at until quad-snd is removed outright. Then I understand it will be more difficult"

> "like I would wanna one shot say \"ok lets give up on sound replacement\" and then its done in one session"

**Rules:**

- `D-2026-10-31.6` (sound) Whether to give up is Nick's alone. An agent that hits a roadbump reports what
  it found and what it costs, and goes on with what it can. It never gives up,
  stops the chain or drops a ticket on its own judgement.
- `D-2026-10-31.7` (sound) At any stage until 3079 merges, Nick saying so scraps all of it in one session
  (the `give-up-sound-replacement` skill): one PR, with the game on quad-snd.
- `D-2026-10-31.8` (sound) After 3079 it is harder, as he says: a revert, which later work can conflict with.
- `D-2026-10-31.9` (sound, game) Making the new backend the default (3084) and deleting quad-snd (3079) are
  separate steps. 3079 waits until the game has run on that default through a
  moved pin, and its removal must be proven undoable before it merges.
- `D-2026-10-31.10` (sound) How this is held is technical:
  [ADR-0068](adr/0068-the-sound-replacement-stays-reversible-at-every-stage.md).

## 2026-11-01: `shuyi-alloc-count` and `shuyi-playdate` are held too

Asked how close the first release was and whether more names should be held,
Claude checked crates.io: the seven placeholders were live, and two crates
written since were still free. `shuyi-app` and `shuyi-cli` need
`shuyi-alloc-count`, so the release can't go out without it, and 2005's list
had left it out. `shuyi-playdate` is the Playdate backend. Nick:

> "Yes, reserve shuyi-alloc-count and shuyi-playdate as 0.0.0 placeholders, record it in decisions.md, and add both to ticket 2005."

**Rules:**

- **Both are held** `D-2026-11-01.1` (names) as empty 0.0.0 placeholders like the seven (a library with
  no code, both license files, a README that points here), owned by `Zafnok`.
  Each is a real crate in this repository, which fits the 2026-10-21 rule that a
  name is published when its crate is real.
- **The token.** `D-2026-11-01.2` (names) Nick made one for this run only: the `publish-new` scope, the
  crates `shuyi-*`, a short expiry. Nick revokes it after the run. Its value is
  recorded nowhere.
- **2005 publishes the next version of both** `D-2026-11-01.3` (names, releases) with the others, through trusted
  publishing.
- **Still no defensive names.** `D-2026-11-01.4` (names) The planned crates that don't exist yet, and
  `shuyi-engine`, stay unheld.

## 2026-11-01: the tutorial and the book teach from nothing

Source: Nick, in a session of this repository, reading the tutorial's pages:

> "our tutorial pages are ok but a bit content sparse, for instance on page
> 01, we just list all files and don't really give more info. I want the
> tutorial to be very in-depth. Assume the developer is brand new to
> programming and game development. Introduce Shuyi primitives, Shuyi
> concepts, Rust-isms that are necessary for Shuyi, and so on. Same notes for
> the book, but we can file that as a later ticket. Tutorial will be read by
> humans, AI can infer all Shuyi directives from its source and useful
> indices."

> "I'd also want some screenshots showing i.e. ok now what if we want this
> color to be blue? or this size to be 2x? etc and show a before/after with
> code changes rn we have no screenshots only playable demos. Btw, will we
> implement a coderpad thing once we have hot reload? We should do that --
> its probably already in another ticket but just make sure it wires to
> tutorial as well."

**Rules:**

- **The tutorial's reader has never programmed or made a game.** `D-2026-11-01.5` (docs) It explains
  the engine's ideas and as much Rust as a game needs, on the lines that use
  them (2818). The book gets the same treatment (2819). **Narrowed by:** D-2026-11-03.5.
- **The tutorial is written for people.** `D-2026-11-01.6` (docs) Agents read the engine's source and
  its indices, so `llms-full.txt` leaves the tutorial out (2818).
- **The tutorial shows before and after.** `D-2026-11-01.7` (docs) Its pictures come from real edits to
  a step, so they can't go stale (2818).
- **The playground reaches the tutorial** `D-2026-11-01.8` (docs, money, parking) (2820), and still edits data files:
  this doesn't change the 2026-10-28 decision. Hot reload doesn't give a code
  pad, as a browser has no compiler, so editing Rust in a page needs a build
  server, which costs money. That is researched in 2916, parked until Nick
  decides whether it is worth its cost. **Narrowed by:** D-2026-11-03.9.

## 2026-11-01: governance and the community files are parked

Told that the first release was waiting on 2016 and 1132, Nick:

> "why is 2016 MVP tbh I don't get it I would rather park it altogether"

> "for 1132 I will probably make it post-MVP if I get any traction otherwise park as well"

Claude answered that 2016 was in the MVP through the "protections" group of
2026-10-20, and recommended parking both while 2005 kept three small parts.
Nick:

> "Yes. Park 2016 and 1132, take both off 2005's blockers, and keep the small replacements you listed in 2005."

**Rules:**

- **2016 and 1132 are parked,** `D-2026-11-01.9` (contributions, releases, parking) and the first release no longer waits for
  them. This replaces "governance" among the MVP's protections
  (2026-10-20). 2016 waits until Nick asks; 1132 comes back if the engine
  gets traction and he asks.
- **2005 keeps three parts:** `D-2026-11-01.10` (releases, security) `main` requires its checks, private
  vulnerability reporting is on (both Nick's clicks), and a short
  `SECURITY.md`: the latest release only, a private channel, best effort with
  no promised time. **Narrowed by:** D-2026-11-28.47.
- **No backup is named.** `D-2026-11-01.11` (names, releases) `Zafnok` stays the crates' one owner, and 2005 no
  longer asks.
- **Outside pull requests stay closed** `D-2026-11-01.12` (contributions, releases) at the first release, and
  `CONTRIBUTING.md` no longer promises a decision before it.
- `D-2026-11-01.13` (contributions) 2525 and 2807 no longer wait for 2016.

## 2026-11-03: Bad Apple and DOOM

Source: Nick, in a session of this repository:

> "as is tradition we simply must have a Bad Apple and DOOM demo for our
> engine... anything that can display graphics must run Bad Apple and
> anything that can run video game logic must be able to run DOOM... add
> some tickets for this with whatever deps you think make sense"

Told that DOOM's released code is GPL-2.0, so it can't live in the
engine, and asked where the port lives (a new GPL repository; a GPL
folder in this repository; or an original DOOM-like shooter instead of
DOOM), with the first recommended, he chose **"New GPL repo"**. Asked
whether the tickets are open or parked, given that real time and video
wait for the game's launch (2026-10-20), he chose **"Open, after the
maze chase"**.

**Rules:**

- **DOOM runs from its own released code,** `D-2026-11-03.1` (examples, licenses) through doomgeneric, in a
  new public repository, `Zafnok/shuyi-doom`, under the GPL (the version
  its vendored files allow: GPL-2.0-or-later if every file says "or
  later"). It uses the engine as any game does, under the engine's MIT
  license. This repository gets no GPL code, only the generic pieces DOOM
  needs, and a link to the port. Nothing of id Software's game data is
  shipped: the port plays Freedoom (BSD-style), and a player may load
  their own WAD.
- **Bad Apple!! isn't shipped either.** `D-2026-11-03.2` (examples, licenses) The video and its song belong
  to their makers (`AGENTS.md` rule 7). The engine ships a flipbook
  player, an original clip of our own, and a recipe for the player to
  make a flipbook from their own copy.
- **The tickets are open, after the maze chase (2776)** `D-2026-11-03.3` (examples, game), and the game
  still comes first. Bad Apple: 2399 (pictures painted at run time),
  2248 (one-bit flipbooks), then 2779 (the example). DOOM: 2399, 2249
  (sounds made at run time) and 2137, then 2780 (the port on the
  desktop), then 2781 (its demos replayed), 2782 (the browser) and 2783
  (the Playdate). 3092 (files dropped on the window) lets a player bring
  their own clip or WAD. DOOM's music (2784) needs MIDI and is parked
  with it.

## 2026-11-03: one book, read at the reader's level, and the code pad researched now

Source: Nick, in a session of this repository:

> "I want to fold the book and tutorial together. How it should work is,
> the Book will contain everything. The Tutorial can be an example game or
> project (several programming books have project walkthroughs)."

> "The Book should then have an option to skip ahead, to filter content,
> etc depending on familiarity. Familiarity with general programming,
> familiarity with Rust, familiarity with Shuyi. So new ppl to programming
> and game dev can pick up. New ppl to Rust can pick up. Experienced devs
> only wanting to see how Shuyi Engine differs can just filter to that
> experience level and get rid of the novice crap. Or even someone that
> used Shuyi in v1.0 (yet to be launched, but bare with the example) and
> now wants to check out Shuyi in v12.0 can see how it's changed."

> "It should be a unified learning resource and highly interactive (we def
> wanna have a coderpad thing soon!)"

Asked whether to unpark 2916 (the code pad's research, parked for the cost
of a build server), he chose **"Unpark research"**: the research is free,
and he decides on paying for anything after it reports. Asked when the
merge lands, he chose **"All before public"**: the merge, the familiarity
marks, the reader's filter and the exercises come before the engine goes
public. Asked what a first-time visitor sees, he wrote his own:

> "short welcome page with skip to bring to full book & a bar to tune at
> top to revisit if they picked wrong onboarding option or skipped"

**Rules:**

- **One book holds everything.** `D-2026-11-03.4` (docs) The tutorial becomes the book's project,
  a whole game built step by step, as the Rust book's guessing game and
  its later projects are. The concept chapters stay, and the book can
  take more projects later (2823, 2824). **Revised by:** D-2026-11-08.1.
- **Every passage says who it is for:** `D-2026-11-03.5` (docs) a reader new to programming and
  game making, new to Rust, or new to Shuyi. What is left is what everyone
  reads (2825). **Revised by:** D-2026-11-08.2.
- **A reader filters the book to what they know.** `D-2026-11-03.6` (docs) A short welcome page
  asks the three questions, with a skip to the whole book, and a bar at
  the top of every page changes the answers later. A reader can skip
  ahead to where their knowledge ends (2826). **Narrowed by:** D-2026-11-08.3.
- **A reader who knew an earlier Shuyi sees what changed since.** `D-2026-11-03.7` (docs) It has
  nothing to show until there are two releases, so it comes after the MVP
  (2829).
- **The book is interactive:** `D-2026-11-03.8` (docs, releases) quick checks in the page (2827), exercises
  done in the playground and checked by the game (2828), and the
  playground on the project's steps (2820). So the playground's chain
  (3069, 2814, 2820) comes before going public too.
- **The code pad's research is unparked** `D-2026-11-03.9` (docs, money, parking) (2916). Renting a build server
  still waits for Nick's answer to what it reports, and the playground
  keeps editing data files until then. **Narrowed by:** D-2026-11-17.1.

## 2026-11-05: the first release waits for everything before going public

Source: Nick, in a session of this repository, reading 2823 and 2005:

> "imo [2823] and [2005] shouldn't be unblocked yet I think we have a lot
> of extra stuff before either. Granted, for book, it might be worth
> completing the consolidation sooner than later. But [2005] is def not
> ready yet imo. Let's be more honest about blockers and lay them out."

Claude found that 2005's `blocked_by` held only the protections of
2026-10-20, all done, while five MVP tickets were still open; and that
2823, a design with no code, had one real blocker. It proposed the lists
below. Nick:

> "Yes, update both"

**Rules:**

- **A ticket's `blocked_by` names everything it waits for,** `D-2026-11-05.1` (process) not only the
  tickets a decision named at the time. "Waits for the MVP" means the
  MVP's open tickets are in the list.
- **The first release (2005) is the public launch,** `D-2026-11-05.2` (releases) so it waits for the
  MVP's open tickets (2041, 3085, 2577, 2250, 2251) and for everything
  that comes before going public: the one book (2823–2828), the
  playground (3069, 2814, 2820), 2817, 2822, 2777 and 2576. The blog
  (2805) and sponsors (2806) don't hold it up.
- **Breaks already planned land before the release:** `D-2026-11-05.3` (releases) 2544 (the `bots`
  operation), 2391 (one picture type) and 2389 with 2388 (the inks).
  They join the MVP. **Narrowed by:** D-2026-12-01.1.
- **The tutorial is finished before it is redesigned:** `D-2026-11-05.4` (docs) 2817 comes
  before 2823. The exercises' design moves from 2823 to 2828, which
  comes after the playground they are done in.
- `D-2026-11-05.5` (releases) This sharpens "no real version before the engine is stable"
  (2026-10-21): stable means the tickets above are done.

## 2026-11-08: the book's project folds into its chapters, and a fourth kind of reader

Source: Nick, in a session of this repository, reading a mock of 2823's
welcome page and contents in the browser:

> "we have 3 sections devoted to where to start now. The starting
> questions, the where to start, and start here. This is entirely
> redundant. The onboarding questions should be a modal popup on first
> visit, with the skip option on the modal. Additionally, we have no
> question currently for the Coming from Godot, Unity... etc on the
> questions onboarding section so should add that. That would affect
> stuff like Game Design sections like if they don't know about game
> loops or ECS or sprites. Additionally, I am not a fan of the current
> folding of book and tutorial, it looks like you appended when it
> should be a fold. For instance, many tutorial books for lets say Rust
> Book will have an end of chapter project or something or a keystone
> project or followup project after finishing the whole book. This is
> what I'm envisioning when I say fold tutorial and book."

Asked how the project folds in, he chose **"Both"**: each chapter ends
with the project's step that uses its idea, and a second, bigger
follow-up project comes after the whole book. Asked how to ask about
making games, he chose **"One game question"**: "Have you made a game
before?", answered No, Yes in another engine, or Yes with Shuyi. Shown
the revised mock, he signed it off: **"Yes, signed off"**.

**Rules:**

- **The project is folded into the chapters.** `D-2026-11-08.1` (docs) The chapters go in the
  project's order, and each ends with the steps that use its idea. A
  follow-up project, a new game, comes after the whole book (2830).
- **Four kinds of reader:** `D-2026-11-08.2` (docs) new to programming, new to making games, new
  to Rust, new to Shuyi. Game loops, sprites and ECS are notes for a
  reader new to making games (2825).
- **The questions open as a popup on a first visit,** `D-2026-11-08.3` (docs) with the skip in
  the popup. Nothing else on the page says where to start (2826).
- `D-2026-11-08.4` (docs) ADR-0090 holds the design.

## 2026-11-08: the export targets in tiers, and PICO-8 as tier 3

Source: Nick, in a session of this repository:

> "lets add PICO-8 support parked for after all tier 1 and tier 2
> release targets PICO-8 can be a tier 3 release target"

Asked which targets are tier 1 and which tier 2, he chose **"Desktop/web,
then devices"**. Then:

> "yes even tho I am working on playdate support concurrently it still
> is tier 2 its just the first tier 2 consideration."

**Rules:**

- **Tier 1:** `D-2026-11-08.5` (targets) Windows, Linux, macOS and the web (3004).
- **Tier 2:** `D-2026-11-08.6` (targets) the Steam Deck, the Playdate, the Switch, Android and iOS,
  PlayStation and Xbox, the GBA and the DS. The Playdate is the first of
  them being worked, alongside tier 1, and is still tier 2.
  **Narrowed by:** D-2026-12-30.4.
- **Tier 3:** `D-2026-11-08.7` (targets, parking) PICO-8. Its ticket (3098, a research ticket) is parked
  until Nick unparks it, and not before every tier 1 and tier 2 target
  is done.
- `D-2026-11-08.8` (targets, parking) A tier orders the targets; it doesn't unpark any. The parked tier 2
  targets (2026-10-15 and 2026-10-17) stay parked until Nick says.

## 2026-11-08: Rhai for mods' scripts, with one license exception

Source: Nick, in the session working ticket 2101. Rhai, the scripting
language 2101 planned, always brings the crate `smartstring`, under
MPL-2.0, which ADR-0002 §8 denies. With Rhai's `compact_str` switch, none
of its code goes into a game: it is downloaded and built only (checked
on 2026-11-08 in Windows release, debug and web builds). Asked whether
to allow it, he said:

> "if Rhai license is unclear then run a research agent to figure it out.
> I rather not work on our own language as well as our own engine that's
> major feature bloat. Also check about Lua support?"

> "check more about Rhai 2.0 release date rumors. Also, aren't there other
> Rust scripting langs like Rune and stuff? im just concerned cuz Rhai
> seems individually maintained and can be a liability. Why not like
> Python or something thats more popular... are you sure Lua wont work...????????"

> "tell me why we cant use emscripten or the c toolchain for lua or
> cpython needing c why is that a problem"

> "do a more in depth comparsion on rhai vs rune and why bevy swapped"

Shown the research (ADR-0093 holds it: Lua and Python need C or
emscripten, which the web build doesn't have, and aren't deterministic as
they come; Rune's maps iterate in a different order from one build to
another and it can't drop floats; Bevy's scripting plugin swapped for the
speed of its own reflection glue), he chose **"Yes, Rhai
(Recommended)"**.

**Rules:**

- **`shuyi-script` is Rhai** `D-2026-11-08.9` (features) (ADR-0093). No language of our own.
- **`smartstring` is the one exception to ADR-0002 §8** `D-2026-11-08.10` (licenses), in `deny.toml`,
  for version 1.0.1 alone, while Rhai's `compact_str` feature keeps its
  code out of every program (a test checks the feature). Its RustSec
  advisory (unmaintained, RUSTSEC-2026-0249) is ignored for the same
  reason.
- **The exception goes when Rhai drops `smartstring`** `D-2026-11-08.11` (licenses) (its 2.0, or a
  release that makes it optional). Not legal advice: MPL-2.0's duties
  come with distributing its code, and no game does.

## 2026-11-09: the reader's filter leaves out what a reader knows

Source: Nick, signing off ticket 2826 in the desktop app's browser. He
answered the popup, read a page, and opened a folded note:

> "notes should have both show and hide, right now they only have show
> button and not hide / collapse button."

Shown hide on every note, he wrote:

> "in onboarding / global toggles, the notes should then not even have
> the notes hidden when the user selects they know something, since a
> hidden note still takes up a lot of space. Instead if user selects for
> instance they know Rust, we should trust them, and outright not render
> even hidden Rust notes to them. Show/Hide should be only for notes user
> is manually interacting with within their comfort level"

Shown the filter built that way, he answered **"Yes, signed off"**.

**Rules:**

- **A note of an audience the reader knows is left out whole,** `D-2026-11-09.1` (docs) with no
  line in its place. The popup's answers and the bar's toggles decide
  which.
- **Every note the reader sees has hide,** `D-2026-11-09.2` (docs) which folds it to a line, and
  the line has show.
- `D-2026-11-09.3` (docs) The bar still says how many notes it leaves out, and **Show all** shows
  them for the visit.
- `D-2026-11-09.4` (docs) ADR-0098 holds the design; it amends ADR-0090 §6.

## 2026-11-10: no PRs or issues on other projects

Source: ticket 3307, which asked for a fix "upstream in miniquad (a PR
there)". The session that worked it offered to open the PRs; Nick
answered:

> "we will never open any upstream PRs so any approach that necessitates
> that is out of the question. I don't want to vibecode upstream PRs ok.
> Make sure to never do that and rethink how we do these tickets."

**Rules:**

Asked whether the same holds for filing issues upstream (tickets 2061
and 2028 planned one), he answered **"Yes, issues too"**.

- **No PR and no issue on another project, ever** `D-2026-11-10.1` (process, contributions) (`AGENTS.md`, rule
  12), from any session, on any account, whatever a ticket says.
- **A bug in a dependency is fixed here:** `D-2026-11-10.2` (process) a workaround in our own code,
  a vendored file with a local patch, or a backend that does the work
  itself. A ticket names that fix, never a PR upstream.
- **The workaround stays** `D-2026-11-10.3` (process) until a release of the dependency fixes the
  bug on its own. The bump that brings that release checks it (the
  `dependency-upkeep` skill), and takes the workaround out then.
- **A tool's wrong finding** `D-2026-11-10.4` (process) is argued with here, where the gate says
  (a `Breaking:` line saying why, for the `api` job: ADR-0105), with no
  issue upstream.

## 2026-11-12: in-house web saves unparked

Source: Nick, asking a session to do ticket 3033 (our own `localStorage`
plugin, replacing `quad-storage`), parked with the in-house platform
layer on 2026-10-19. Asked whether to unpark it alone or keep it parked
until the MVP, he chose **"Unpark 3033 only"**.

**Rules:**

- **3033 is unparked** `D-2026-11-12.1` (platform, parking) and worked now.
- **The rest of the in-house platform layer stays parked** `D-2026-11-12.2` (platform, parking) until the
  MVP, as decided on 2026-10-19: unparking 3033 unparks no other ticket.

## 2026-11-12: `shuyi new` sets up a game's repositories

Source: Nick, in a session on 2026-11-12, after Visions of Shuyi spent
many commits setting up its private assets repository:

> "we're spending a lot of commits lately on setting up private assets
> repos, to hold scripts (the writing), sprites, sounds, etc to limit AI
> copying capability. But I wonder if this can be part of new project
> setup. It can ask when you do shuyi new if you want to make a git repo
> setup, and automatically setup i.e. if you name game "Visions of
> Shuyi" the base repo will be "visions-of-shuyi" and assets repo
> "visions-of-shuyi-assets" (append *-assets) and automatically generate
> all tokens and secrets we had to manually setup, and make the base
> repo public by default and assets private by default, or ask the user
> on the setup steps how they prefer (this is preferred by default since
> CI is free on GH on public repo and assets don't require CI). The
> assets repo can be setup in the opinionated way we have now with
> folders for scripts and sounds and sprites and such. Or they can
> specify folders / which things they want there. And we can ship the
> skill that works with assets from the game where it is now as part of
> the template for shuyi new."

**Rules:**

- `D-2026-11-12.3` (tools) `shuyi new` asks whether to put the game on GitHub. The game's
  repository is named from the game (`visions-of-shuyi`), the private
  files' repository the same with `-assets`.
- **Defaults:** `D-2026-11-12.4` (tools) the game's repository public, the files' private; the
  developer is asked and may choose otherwise.
- `D-2026-11-12.5` (tools) Every key and secret the game's builds need to read the private
  repository is made by the engine's tools, not by hand.
- `D-2026-11-12.6` (tools) The private repository has an opinionated layout (writing, sprites,
  sounds…), or the folders the developer names.
- `D-2026-11-12.7` (tools) The skill for working with the private files ships with the
  template.

Tickets 2590–2593.

## 2026-11-13: a new game's example files are optional

Source: Nick, in the sign-off of ticket 2592 on 2026-11-13, after a run
of `shuyi new` listed every file it wrote:

> "there's a lot of crap included in a default setup, probably should be
> an option ticked by default to include example stuff, otherwise a more
> skilled person might not want all this default stuff like bots.rs,
> playtest.ron, etc"

**Rules:**

- `D-2026-11-13.1` (tools) `shuyi new` asks whether to include the example files; the answer is
  yes by default, so a newcomer gets them as today.
- `D-2026-11-13.2` (tools) Answering no leaves them out, and the game it makes still builds,
  passes its gates and keeps its skills.

Ticket 2597.

## 2026-11-13: a chapter's quick checks have no most

Source: Nick, during ticket 2816 on 2026-11-13, after `check-book`
refused a fourth quick check in chapter 9:

> "imo, quick checks don't need to be limited to 3. Go ahead and alter
> that restriction and add your quick check"

**Rules:**

- `D-2026-11-13.3` (docs) A concept chapter or a project step ends with `## Check yourself`
  holding two quick checks or more; there is no most.

Made in ticket 2816's PR, at Nick's word.

## 2026-11-14: no run of breaking versions after the MVP

Source: Nick, in a session of this repository on 2026-11-14:

> "I want to ensure we're not gonna have a thousand version bumps after
> mvp. We'll follow semver. So I want all major feature plans to be
> surfaced to me now if they will require a ver bump. Some that I know of
> that I am fine to have a ver bump are things like 3D game support and
> such. But maybe sound backend and controller backend should be worked
> out now."

An audit of every open ticket found about 120 that would break a game's
code as planned. Shown the result, he chose "Write them": the tickets
that remove those breaks come before the first release.

**Rules:**

- `D-2026-11-14.1` (releases) The engine follows semver. Before the first release (2005), every
  planned break that a release can't soften is done, or its shape is
  settled:
  - every exhaustive public type an open ticket plans to grow moves
    under ADR-0039 (2082–2086);
  - pad events carry their pad (2412);
  - no outside crate's type is in a game's way in (2087);
  - the contract's version says what a client may rely on (2088);
  - the assets' lifetimes are decided (2906);
  - the breaks no attribute softens land: 2347, 2348, 2405, 2409, 2133,
    2136, 2239, 3041 and 3044. **Revised by:** D-2026-12-01.1.
- `D-2026-11-14.2` (releases, sound, platform) The sound backend's swap and the controllers' swap stay internal
  after the release: games never see quad-snd or gilrs. The
  `in-house-sound` feature keeps its name for good, and no feature is
  named for quad-snd (2084). The release ships with quad-snd as the
  default. **Narrowed by:** D-2026-12-21.2.
- `D-2026-11-14.3` (releases, parking) A breaking release after the MVP is fine for 3D (31xx) and other work
  of that size. Parked work that would break stays parked; when it is
  unparked, its ticket says whether it needs a breaking release.

## 2026-11-17: the code pad is a Codespace, with one free prebuild

Source: Nick, in a session of this repository on 2026-11-17, shown
2916's research (`docs/research/2916-code-pad.md`): a build server
compiles a step's edit in about 1.3 s and would cost about $10 a month on
one small box, plus its upkeep and the risk of running strangers' code; a
Codespace per step costs him nothing, as each reader's own GitHub account
pays, and takes about 10 minutes to the first game, then about 5 s an
edit.

Asked how a reader edits a step's Rust, he chose **"Codespaces only
(Recommended)"**. Asked whether to turn on Codespaces prebuilds, he asked:

> "does this use my free allotment? or it actually bills me some amount?
> I am on pro plan. If prebuild each step is better then probably that
> unless it costs $"

Told that his Pro plan includes 20 GB-month of Codespaces storage, shared
with his own Codespaces, that one prebuild of about 5 GB fits in it ($0),
and that one a step (about 50 GB) would bill about $2 a month past it, he
chose **"One shared, free"**.

**Rules:**

- `D-2026-11-17.1` (docs, money) The code pad is a Codespace on the reader's own GitHub account, opened
  from the book, with a command that checks an exercise that edits Rust
  (ADR-0126, 2837, 2838). No build server: editing Rust inside the page
  waits until Nick asks for it again, and costs money then.
- `D-2026-11-17.2` (docs, money) One Codespaces prebuild, kept within his included storage: one
  configuration with every step of the book's project built in it, one
  region, one version kept, made when its dev container changes, not on
  every push. Nothing on his account bills for it; if it would, it isn't
  turned on, and he is asked again (2837).

## 2026-11-17: the book's Codespace hosts the book

Source: Nick, in a session of this repository on 2026-11-17, after 2837
made the book's Codespace (VS Code at the book's project, a step's game
served beside it):

> "we added codespace option for changing the rust but why cant it just
> host the book and unlock new tabs for the rust code like we have tabs
> for the .ron files
>
> it opens a vscode session and we cant follow along the book now? seems
> weird"

Told that the public site can't build Rust (no build server, the decision
above) nor reach a reader's Codespace, but that the Codespace can serve
the book itself, its playground's tabs then editing the step's Rust and
rebuilding it there, he said: "Write the ticket".

**Rules:**

- `D-2026-11-17.3` (docs) The book's Codespace serves the book, and a step's page there plays the
  step as the reader has changed it (2840); its playground edits the
  step's Rust in tabs as it edits the data files (2841). The reader
  follows the book in the Codespace, not only in the editor.
- `D-2026-11-17.4` (docs, money) The public site is unchanged: it edits data files only, and links the
  Codespace for the Rust. Still no build server: the Rust is built in the
  reader's own Codespace, on their account.
- `D-2026-11-17.5` (docs, money) It stays within the one free prebuild (the decision above): if the
  book's site and tools would push it past his included storage, he is
  asked again.

## 2026-11-18: a release publishes nowhere until the developer picks where

Source: Nick, in a session of this repository on 2026-11-18 (3406).
Asked where a game's downloads go when the developer pushes a version
tag, when its code is public and its writing, art and sounds private (the
default `shuyi new` sets up, which until then put the whole game on the
public GitHub page as a free download), with four options (a hidden
draft the developer publishes by hand; itch.io or a store only, else the
draft; the private repository's own release page; a free public download
as before):

> "should have options for all major storefronts. otherwise its not set
> by default. we should absolutely not publish to public github pages by
> default"

Asked whether a game with no private files should follow the same rule
or keep the free public download on GitHub:

> "it can be another option, for where to publish. so if they want they
> can publish to public github pages."

Asked whether the session may make a scratch game repository and its
private repository on his GitHub account with `shuyi repos`, push a tag
to run the release for real, and delete both afterwards: "Yes, then
delete them".

**Rules:**

- **A tag's release publishes nowhere by default,** `D-2026-11-18.1` (releases, tools) whether or not the
  game has private files. CI builds the packages and keeps them in a
  **draft** GitHub Release of the tag, which only people who can change
  the game see; nothing is public until the developer chooses.
- **The developer picks where it publishes,** `D-2026-11-18.2` (releases, tools) each place an option they
  turn on: itch.io (`ITCH_GAME`, there already), the major storefronts,
  and a public GitHub Release with the packages (`PUBLISH_ON_GITHUB`),
  which is never the default.
- `D-2026-11-18.3` (releases, tools) "The major storefronts" is read as Steam, GOG and the Epic Games Store
  beside itch.io, each its own ticket (3321, 3322, 3323), and `shuyi
  repos` asking which ones the developer wants (3410). Nick may name
  others.
- `D-2026-11-18.4` (releases, tools) A private repository's release is private already: it is published
  there as before.
- `D-2026-11-18.5` (releases, tools) A game's debug files are never published anywhere: each release keeps
  them in a draft of their own, `<tag>-debug`.
- `D-2026-11-18.6` (process) The scratch run: made and run by the session that works 3406; Nick
  deleted the two repositories himself, keeping `delete_repo` from the
  session.

## 2026-11-22: in-house file embedding unparked

Source: Nick, asking a session to do ticket 2215 (our own build-script
file table in `shuyi-embed`, replacing `include_dir`), parked with the
in-house platform layer on 2026-10-19. Asked whether to unpark it now or
keep it parked until the MVP, he chose **"Unpark 2215 now"**.

**Rules:**

- **2215 is unparked** `D-2026-11-22.1` (platform, parking) and worked now.
- **The rest of the in-house platform layer stays parked** `D-2026-11-22.2` (platform, parking) until the
  MVP, as decided on 2026-10-19: unparking 2215 unparks no other ticket.

## 2026-11-22: the research of replacing macroquad unparked, not the build

Source: Nick, in a Claude Code session, after asking whether 3034 (the
research of replacing macroquad with winit and wgpu) was unblocked. Told
that its three blockers were done, but that it was parked until the MVP
(2026-10-19) and that ADR-0068 kept it until the sound chain ends (3079),
because replacing macroquad's web loader ends the way back to quad-snd,
he chose **"Unpark research now"**, then:

> "I only want to unpark the research not the implementation. So I don't
> think 3034 needs to be parked until 3079. We can just have the rest be
> blocked by 3079, whatever comes of this."

**Rules:**

- **3034 is unparked** `D-2026-11-22.3` (platform, parking) and worked now. It writes the report, the ADR and
  the tickets, and builds nothing that ships, so it closes no door on
  sound.
- **Every ticket it writes is `Parked:`,** `D-2026-11-22.4` (platform, parking) as the rest of the in-house
  platform layer is until the MVP (2026-10-19), and each has 3079 in its
  `blocked_by`, directly or through the chain: nothing of the build
  starts before quad-snd is removed (or the sound chain is given up).
- `D-2026-11-22.5` (platform, parking) The rest of the platform layer's order stands: controllers (2903) stay
  parked, and unparking 3034 unparks nothing else. File embedding (2215)
  was unparked on its own the same day (above).

## 2026-11-22: the controller research unparked

Source: Nick, asking a session to do ticket 2903 (the research on
controllers after gilrs), parked with the in-house platform layer on
2026-10-19. Asked whether to unpark it alone, unpark it with the build
it picks, or keep it parked until the MVP, he chose **"Unpark 2903
only"**. Asked which controllers he has at hand for the tests, he
chose all four: an Xbox pad, a PlayStation pad, a Switch Pro pad and
the Steam Deck.

**Rules:**

- **2903 is unparked** `D-2026-11-22.6` (platform, parking) and worked now. It ends by asking Nick which way
  to go.
- **The build it picks stays parked** `D-2026-11-22.7` (platform, parking) until the MVP, as decided on
  2026-10-19: 2402, 2403, 2408 and any ticket the research writes.

## 2026-11-23: the hosted preview (2602) unparked, built and tested locally only

Source: Nick, in a Claude Code session, asking what was left before the
reverse-engineering research scripts could be removed (2093, after 3083,
after 2602). Told that 2602 builds the preview server but that building
and testing it costs nothing, that only running it publicly for real
invitees costs a machine and its traffic, and that it could be unparked
with the line "runs locally and in CI only; no paid hosting until Nick
approves its measured cost", he said:

> "ok sure do that"

**Rules:**

- **2602 is unparked** `D-2026-11-23.1` (networking, parking) and may be worked now.
- **2602 runs on Nick's machine and in CI only.** `D-2026-11-23.2` (networking, money) No server is rented,
  no hosting account is opened, and nothing is deployed where the
  public can reach it. Its measured CPU, memory, traffic and session
  limits are the cost estimate Nick decides a real deployment from.
- **Paid hosting waits for Nick's go-ahead** `D-2026-11-23.3` (networking, money) on that measured cost, as
  any server does (2026-10-14, *Networking, if it doesn't cost the
  game*).
- `D-2026-11-23.4` (networking, parking) Unparking 2602 unparks nothing else: 2603, 3083 and 2093 stay parked,
  and the rest of networking stays parked.

## 2026-11-24: the last five engine crate names are held

Asked which crate names still needed holding, Claude checked crates.io:
the nine placeholders were live, and five real engine crates that the
release must publish were free (`shuyi-embed`, `shuyi-embed-macros`,
`shuyi-script`, `shuyi-sound`, `shuyi-sound-out`; ticket 3510 lists who
needs each). Nick:

> "ok lets reserve these names now"

**Rules:**

- **All five are held** `D-2026-11-24.1` (names) as empty 0.0.0 placeholders like the nine (a
  library with no code, both license files, a README that points here),
  owned by `Zafnok`, published by Nick on 2026-11-24. Each is a real
  crate in this repository, which fits the 2026-10-21 rule.
- **The token.** `D-2026-11-24.2` (names) Nick made one for this run: the `publish-new` scope,
  the crates `shuyi-*`, a 7-day expiry. Its value is recorded nowhere.
- **This answers 3528's question 3 and is 3510's setup.** `D-2026-11-24.3` (names, releases) All fourteen
  engine crates now have a name on crates.io, so 3510's
  `cargo xtask check-publish --index` can join CI as soon as it exists.
- **Still no defensive names.** `D-2026-11-24.4` (names) `shuyi-contract` (planned, not yet a
  crate) and `shuyi-engine` stay unheld.

## 2026-11-24: controllers through SDL3, with our own start-up for Switch 2 pads

Source: Nick, in the session working 2903, shown the
[research](research/2903-controllers-after-gilrs.md) and the probe's
results on his pads (SDL3 read an Xbox pad and a DualSense completely;
gilrs missed the Xbox pad's logo button and didn't list the DualSense;
neither read a Switch 2 Pro pad). Asked which way the engine reads
controllers on desktop (A. SDL3, like Godot, recommended; B. keep gilrs;
C. our own code, 2402 and 2403):

> "either sdl3 with a fix for switch, or write our own. if no fix for
> switch can exist with sdl3, then write our own. make sure it is
> maintainable and not a clone of existing stuff. maybe needs its own
> repo. as long as its not an endless project and can be finished in few
> days I don't mind make our own as long as you dont clone existing
> stuff."

Asked earlier about the Steam Deck: "rn we leave untested but have it as
a followup". He allowed the session to install CMake through MSYS2 for
the probe.

The fix for Switch 2 pads was then tried the same day: switchbrew.org's
protocol page for the Switch 2 Pro Controller documents one
"Initialize" command, sent over the pad's second USB interface. A
scratch program written from that page sent it, and gilrs then read all
17 buttons, the sticks and the triggers of Nick's pad. So a fix exists,
and the first branch of his answer holds.

**Rules:**

- **Desktop pads go through SDL3** `D-2026-11-24.5` (platform) (Zlib), built from source with only
  its input parts. gilrs leaves the engine. 2402 does it. The web keeps
  `gamepad.js`.
- **Switch 2 pads get a fix of our own:** `D-2026-11-24.6` (platform) a small `shuyi-pads` crate
  sends the documented start-up command over USB, and the pad is then
  read through SDL3 or, if SDL3 won't take it, by the crate itself.
  2403 does it, in a few days' work, and the crate can move to its own
  repository later (2008).
- **Nothing is cloned.** `D-2026-11-24.7` (platform, licenses) The fix is written from switchbrew's protocol
  description and from what the pad does when tried; no library's source
  is read for it (ADR-0021 §2).
- **"Write our own" (2402 and 2403 as first planned) is not taken** `D-2026-11-24.8` (platform),
  because the fix exists. If 2403 finds the fix can't work beside SDL3
  on a platform, the crate reads that pad itself there; that is still
  SDL3 with a fix for Switch.
- **The Steam Deck is a follow-up:** `D-2026-11-24.9` (platform, targets) 2414 tries both on the Deck.
- **The build stays parked** `D-2026-11-24.10` (platform, parking) until the MVP, as decided on 2026-10-19:
  2402 and 2403 are still `Parked:`.

Asked nothing more, Nick added, on hearing SDL3 adds about 1.8 MB to a
game:

> "so since it costs more storage we should make that a toggle (default
> ON) to include controller support on game build for non-console
> targets like PC/mac/linux
>
> and ppl using the engine can decide to toggle off to save space for
> whatever weird desire they want"

- **Controller support on desktop is a toggle, on by default.** `D-2026-11-24.11` (platform, features) A game
  for Windows, macOS or Linux includes SDL3's pads unless its developer
  turns them off; turned off, the game reads no controllers there and
  is about 1.8 MB smaller. 2402 builds the toggle (ADR-0147 §5).
- `D-2026-11-24.12` (platform, targets) The web (whose pad reading costs nothing to speak of) and the consoles
  (their own backends) are not part of the toggle.

## 2026-11-24: an optional dependency that makes games bigger is a toggle

Source: Nick, in the session working 2903, right after making controller
support a toggle because SDL3 adds about 1.8 MB to a game:

> "this should be a rule going forward, if its not strictly required and
> we introduce a new dep that adds final build storeage req, make it a
> toggle"

**Rules:**

- **A new dependency that a game doesn't strictly need, and that makes
  a shipped game bigger, comes behind a toggle** `D-2026-11-24.13` (features): a cargo feature a game
  can turn off.
- **On or off by default is decided per case** `D-2026-11-24.14` (features) and said in the ticket
  or ADR that adds it; controllers are on by default (the entry above).
- `D-2026-11-24.15` (features) "Strictly required" means the engine can't build or run a game
  without it (the window, drawing, the run loop). A dependency only
  build tools or tests use doesn't count: it never reaches a game.
- `D-2026-11-24.16` (features, process) The ticket that adds such a dependency says how much bigger a game
  gets, measured on a stripped release build, and what turning it off
  costs the game.

## 2026-11-25: the next example is an online light-trail arena, served free with bots in empty seats

Source: Nick, in the session that planned the next example game:

> "our next example game should be an .io style, tron style game … the
> one with the bikes … it can be a simple style but the idea is to
> introduce networking / multiplayer … lets use an always free infra for
> hosting. Capped room sizes. And under a max room size we introduce
> bots, where players can drop in / drop out … this would be still grid
> style, still top down … Find what always free infra can support say 10
> rooms at any time, allowing players to join into them until they're
> full. And bots running on them until a player joins, or replacing a
> player if they drop. Also file or amend tickets which support real time
> mp on a server + blackbox matchmaking."

**Rules:**

- **The next example is "trails", an original light-trail arena.** `D-2026-11-25.1` (examples, licenses)
  - It is a grid, top-down, real-time game on TickSim, after the snake example (2739).
  - It is never named or styled after Tron or any other existing game, its look or its marks.
  - It plays offline against bots first, then online.
- **Its online play is real-time rooms on a server that decides everything.** `D-2026-11-25.2` (examples, networking)
  - The server runs the simulation. Clients send their inputs and follow the server's steps.
  - Rooms have a capped number of seats, 8 for trails. Bots ride every empty seat.
  - A joining player takes over a bot's seat (drop in). A player who leaves or goes silent is replaced by a bot (drop out).
  - Rounds restart without end.
- **Matchmaking is a black box.** `D-2026-11-25.3` (examples, networking)
  - The player presses "Play online" and the server picks a room with a free seat, or opens one, up to about 10 rooms.
  - There are no accounts, ratings, room browser, invite codes, player names or chat.
  - No personal data is kept: addresses are held only in memory, for rate limits.
- **Hosting must be always free.** `D-2026-11-25.4` (networking, money)
  - Oracle Cloud's Always Free tier is the host.
  - Nick does every account step himself: signup, the card Oracle asks for to verify identity, two-step sign-in, a $1 budget alert, creating the VM and opening its ports. Agents never do these.
  - The rule of 2026-11-23 still holds: anything that costs money waits for Nick. That includes upgrading to Pay As You Go (reported to stop idle reclaim, possibly with a temporary card hold), a domain for a Cloudflare fallback, and a paid host such as Fly.io or Hetzner.
  - If the free tier changes or the VM is reclaimed, the server is rebuilt from the repository's setup script, and Nick is told before any money is spent.
- **This unparks, for the example only:** `D-2026-11-25.5` (networking, parking)
  - 1142 (WebSocket in the web build);
  - the new tickets 2612–2619 (seats, `shuyi-net`, rooms, quick play, `shuyi-server`, the native client, the host and its watch);
  - 2788–2791 (the trails example, its server, its online client, its load test);
  - 2854–2856 (the book's online chapter, the skill pack, the hosting page).
  - 2522 was already ready.
- **The rest of networking stays parked.** `D-2026-11-25.6` (networking, parking, game)
  - 1140, 1141, 1143–1150, 2529, 2550, 2551, 2601, 2603–2608, 2720 and 2774–2775 stay parked. Some are amended to build on the new work.
  - This does not answer the game's 0053: nothing networked reaches Visions of Shuyi through this decision (ADR-0006 §10). **Narrowed by:** D-2026-11-28.17, D-2026-11-28.28.

## 2026-11-25: the research scripts move to a repository of their own

Source: Nick, in a Claude Code session, rescoping 2093 (remove the
reverse-engineering research scripts, after 3083):

> "since i dont wanna do [2611] for a while which means [3083] wont be
> done for a while if at all but if I ever do resume it after say
> getting funding I dont want stuff to be lost so lets organize it into
> a new repo and link to it if its ever necessary. Just link w/in
> tickets + research docs. Dont link inside of documentation and such."

**Rules:**

- **2093 is unparked and no longer waits for 3083.** `D-2026-11-25.7` (process, parking) It moves
  `tools/research/` with its history to a public repository of its own
  and removes it from the engine.
- **Only tickets and the research reports link that repository.** `D-2026-11-25.8` (process, docs) The
  book, the README and the other docs don't.
- `D-2026-11-25.9` (process) 2611 and 3083 stay as they were; 3083 takes what it needs from the
  new repository when it starts.

## 2026-11-25: shuyi new's prompts show only what can be answered

Source: Nick, signing off ticket 3423 (the wizard's prompts in a
terminal), on the id question, then on a skipped question's line:

> "this is a very confusing question and I also wonder if this is the
> folder an end user would have their saves for?? its a little weird
> this would be the save folder. And does Rust namespace this way? looks
> Java centric"

> "I think probably these questions shouldn't be listed at all from a
> regular user using the prompt if there are no options available
> however for debugging its good for me to be able to see them skipped
> so I can check the wording"

**Rules:**

- **The id question says what the id is for** `D-2026-11-25.10` (tools), in plain words, with an
  example from the game's name: "A unique id for the game, like
  io.github.yourname.<crate name>: app stores ask for one." The id
  still names the save folder by default
  ([ADR-0059](adr/0059-a-games-identity-once-in-shuyi-ron-written-as-a-rust-constant-checked-like-generated-files-and-the-storage-name-following-the-id.md)),
  but the question doesn't say so: then
  > "since we said they can modify the save folder locaiton manually,
  > it should be a followup question. Rather than say here the saves
  > will be under com.example.doom it should be just the unique id in
  > this question. Next question should be what folder name are game's
  > saves under and pre-filled with the id used from prev answer. Then
  > they can overwrite that."
- **The save folder is a question of its own, right after the id** `D-2026-11-25.11` (tools),
  prefilled with the id the developer just gave (ticket 3430). At 3430's
  sign-off, the same day, it doesn't call the id a good name:
  > "id rather it not suggest the id is a good name. Just prefill with
  > id and mention its the default bc its nearly guaranteed to be
  > unique. But its not player friendly so I wouldnt say its "a good
  > name""

  It reads: "Which folder are the game's saves kept in, on the player's
  computer? The id is the default, since it is nearly sure to be
  unique."
- **A question with nothing to pick is not shown** `D-2026-11-25.12` (tools) in a terminal: it
  takes its default unseen.
- **`shuyi new <dir> --questions` is the view that shows them all** `D-2026-11-25.13` (tools),
  each skipped one with why, so their wording can still be checked.

## 2026-11-25: the publish list (3510) joins the MVP

Nick asked what was left before the first release. Claude found four
open tickets on 2005's list, and that the release also depends on 3510
(the publish list from the workspace, exact pins between the engine's
crates, and a runbook for a publish that stops part way), which was
After MVP and not on the list. Asked "Should 3510 join the MVP, ahead
of the release?", Nick:

> "Yes, add it"

**Rules:**

- **3510 is an MVP ticket,** `D-2026-11-25.14` (releases) and 2005 waits for it.
- **This answers 3528's question 6 for 3510 only.** `D-2026-11-25.15` (releases) 3511, 3512 and the
  question's other picks are still Nick's to make there.

## 2026-11-25: the benchmark is a blind race against other engines

Source: Nick, in a session of this repository:

> "the ultimate benchmark for Shuyi Engine's success imo has to do w
> beating
>
> 1. time from prompt to working game, in the intended design
> 2. number of follow up prompts needed to refine the game
> 3. LOC
>
> measured against Bevy and other competitors
>
> I should be able to one shot with a fully working Shuyi Engine a
> simple game. Like "Make Doom from Shuyi Engine" should be one prompt
> and work very well, as compared to saying "Make Doom" and the agent
> deciding what engine / programming language to use, vs "Make Doom with
> Bevy" or "Make Doom with Godot" or "Make Doom with Unreal"
>
> basically Shuyi Engine should shine as a very easy to understand
> agentic first game engine. This is the ultimate goal, to be the one
> agents lean on. Secondary is LOC since then humans would gravitate
> towards it.
>
> We should have blind tests. Agents running in empty folders with no
> personalization etc and just given prompt "Make X with Shuyi Engine -
> link" vs "Make X with Bevy - link" and Shuyi Engine should have less
> friction points and higher quality in less time
>
> Make a ticket for this"

**Rules:**

- **What the benchmark measures, in his order:** `D-2026-11-25.16` (benchmarks) the time from the
  prompt to a working game in the intended design; the follow-up prompts
  needed to refine it; and lines. Friction points and quality are
  reported with them. Being the engine agents lean on comes first; lines
  come second.
- **It is blind:** `D-2026-11-25.17` (benchmarks) a fresh agent in an empty folder, with no
  personalization, gets one line, "Make X with <engine> - <link>", and
  nothing else. The same line with no engine named is an arm too, so the
  agent picks.
- **Against other engines:** `D-2026-11-25.18` (benchmarks) Bevy first, and the others he named
  (Godot, Unreal). Which arms run, and what a round may spend, are asked
  in 3432.
- **The tickets:** `D-2026-11-25.19` (benchmarks) 3432 (the blind start, the arms, one shot) and 3433
  (the follow-up prompts), after the A/B (2562). They don't replace
  2562's warm-start A/B or the eval (2524, 2525).
- **A brief names no existing game,** `D-2026-11-25.20` (benchmarks, licenses) under the 2026-10-26 rule: "Make
  Doom" becomes an original first-person shooter in corridors, and DOOM
  itself stays the port in `Zafnok/shuyi-doom` (2026-11-03). Nick may
  veto this, as he may the 2026-10-26 rule.

## 2026-11-26: shuyi-net's name is held now, shuyi-server's with its crate

Ticket 2613 adds the crate `shuyi-net`, and since 3510 CI's `layers` job
fails an engine crate whose name isn't on crates.io. Claude checked
crates.io's index on 2026-11-26: `shuyi-net` and `shuyi-server` (2616's
crate, not yet written) were both free. Asked which to hold, with
`shuyi-net` alone recommended, Nick chose:

> "shuyi-net now (Recommended)"

**Rules:**

- **`shuyi-net` is held** `D-2026-11-26.1` (names) as an empty 0.0.0 placeholder like the
  fourteen (a library with no code, both license files, a README that
  points here), owned by `Zafnok`, published by Nick with a short-lived
  `publish-new` token for `shuyi-*`, as on 2026-11-24. 2613's PR merges
  after it.
- **`shuyi-server` waits for its crate.** `D-2026-11-26.2` (names) It is held when 2616 makes it
  real, under the 2026-10-21 rule (a name is held when its crate is
  real); 2616's **Nick input** asks for it then.

## 2026-11-28: the first release's guards

Ticket 3528 asked Nick six questions from a blind-spot audit of the first
release (2005). He had answered the third already (the five crate names,
held 2026-11-24) and the sixth for 3510 (2026-11-25). Claude re-checked
the facts that day:

- 2524 (the graded eval tasks) was done since 2026-11-24.
- The blank template had 213 code lines by 2512's count, under its cap
  of 220.
- RustSec's contributing page takes a new advisory as a pull request or
  an issue on its repository, and lists no email. So the email option
  was dropped.

### An agent's smoke test, before every release

Asked whether a fresh agent should make a small game before the first
release, given only the website's `llms.txt` and the MCP server, with
each wrong guess, failed call, its minutes and its lines written down,
Nick chose:

> "Yes, every release"

**Rules:**

- **Before every release,** `D-2026-11-28.1` (releases, tools) a fresh agent session, in an empty folder
  outside this repository, makes the tutorial's box pusher (2803) from
  the website's `llms.txt` and the MCP server alone. Snake waits for
  real time. The session writes down each name it guessed wrong, each
  failed tool call, its minutes and its lines. **Narrowed by:** D-2026-12-24.6.
- **Each miss becomes a ticket.** `D-2026-11-28.2` (releases) The release waits for the ones the
  session judges are breaks.
- `D-2026-11-28.3` (releases, money) It runs in a normal session of Nick's usual use: no API key and no
  money beyond that. The paid scheduled runs and their monthly money
  stay 2525's.
- **The tickets:** `D-2026-11-28.4` (releases) 3459 (the smoke test, and the line in
  `docs/releasing.md` that repeats it each release), which 2005 waits
  for, and a line in 2005's sign-off.

### A release waits for the game, checked by a machine

Asked whether an engine release should wait until Visions of Shuyi,
pinned to that exact commit, builds and passes its tests, Nick chose:

> "Yes, machine-checked"

**Rules:**

- **The game reports back.** `D-2026-11-28.5` (releases, game) The game's CI, once it is green at an
  engine commit, says so to this repository, and the release can't be
  tagged at a commit without that green report.
- **The tickets:** `D-2026-11-28.6` (releases, game) game#1426 (the game sends the report) and 3551 (the
  release refuses a tag without it), linked both ways. Both are done
  (3551 on 2026-12-01: `cargo xtask game-green`), and 2005's release
  workflow runs that check first.

### Our own security advisories: GitHub only, for now

Asked whether a warning about a hole in our own crates may be sent to
RustSec, Nick first asked:

> "does rustsec care about low user, AI written crates? I don't wanna
> get community hate"

Claude said that RustSec sets no minimum on a crate's users, and
welcomes advisories from a crate's own authors. It said it couldn't
find a rule on AI-written PRs. It offered a pull request that Nick
reads first. Nick:

> "I really don't want to lose legitimacy by filing thousands of RUSTSEC
> crap. I also don't want to make our users vulnerable. What's a good
> middle ground here. Please check all AI policies or low user crate
> policies."

Claude checked the written policies that day:

- RustSec's `CONTRIBUTING.md`, README and contributing page say
  nothing on AI-written contributions and set no minimum downloads.
  Advisories "filed by crate authors" may skip steps.
- Its criteria are narrow: code execution, memory corruption, file
  disclosure, injection, broken crypto and the like.
- GitHub's advisory database imports RustSec's. RustSec doesn't import
  a GitHub advisory with no RustSec entry: its synchronizer only adds
  aliases, and leaves the rest for a person to review.
- The Rust Foundation's post of 2026-06-16 warns about plausible but
  worthless AI-written reports.

Claude offered a middle ground: a GitHub advisory for every real hole,
and a RustSec entry only for a serious, reproduced one that Nick reads
first. Nick:

> "until we have users and stars I dont wanna bother RUSTSEC ppl. Our
> repo is not serious til we have users and I simply dont think its a
> good look flooding cyber db with a 0 user repo vulnerabilities. github
> advisory only"

**Rules:**

- **A hole in our own crates gets a GitHub security advisory on this
  repository, and nothing on RustSec.** `D-2026-11-28.7` (security) `AGENTS.md` rule 12 stays as it
  is, with no exception. Projects that check with `cargo audit` or
  `cargo deny` don't hear of it unless someone else files it.
- **Until the engine has users and stars.** `D-2026-11-28.8` (security) Then this is asked again.
  Nick named no number, so a session doesn't decide when; it asks him
  when it sees users.
- `D-2026-11-28.9` (security) 3512's runbook sends advisories to the GitHub advisory only.

### No backup, and a list of the services

Asked whether someone should be able to act if he can't before the first
release, Nick chose:

> "Nobody"

Asked whether a short list of the project's accounts and where each is
set up should be written now, and whether a successor's name may appear,
Nick:

> "list but do not mention emails or usernames. i.e. you can list we
> have Sonar, we have Crates, we have GitHub, etc but do not mention
> anything beyond that"

**Rules:**

- **No account successor and no second crates.io owner,** `D-2026-11-28.10` (names, process) as on
  2026-11-01. Nick clicks nothing.
- **`docs/continuity.md` lists the services the project runs on:** `D-2026-11-28.11` (process) the
  service's name and, in a few words, what the project uses it for. It
  has no username, email, organization or project name, login, holder,
  recovery detail or secret, and no settings page that names an account.
  2869 writes it. 2849 and 2016 no longer plan a table with holders or
  logins. Nick may veto even the few words of use.

### What the first release waits for: all of the audit's picks

Asked which of the audit's tickets the first release should wait for,
Nick picked all four groups:

> "Publish itself (Rec.),Later breaks (Rec.),Drift & bad files,Newcomer's first look"

**Rules:** `D-2026-11-28.12` (releases) each of these is an MVP ticket, and 2005 waits for it:

- the publish itself: 3511 (the oldest Rust a game may use, stated apart
  from ours) and 3512 (the security-release runbook);
- changes that would break games if they came later: 3442 (one spelling
  of identifiers), 3518 (an outside module tries the extension API) and
  3520 (the genre kits behind default-on features);
- drift and bad files: 2020 (fuzzing the file readers; if its session
  splits it, only the first part joins the MVP), 2035 (a moved golden
  value needs a `Breaking:` line) and 2847 (agent-written code's
  provenance policy and license scan);
- what a newcomer sees first: 2842 (examples and docs.rs), 2843 (the
  README as a front door, how-to pages, site search) and 2786 (the
  cookbook).

2524 was done already. The friction tickets 3518 files that break the
API go in 2005's `blocked_by` too. The ones that don't stay After MVP.

## 2026-11-28: after trails, a first-person online dungeon world, signed in through GitHub or Discord, with free-text chat

Source: Nick, in a Claude Code session on 2026-11-28:

> "after trails example game is built fully our next example game I want
> is a MUD type game, but first person and with graphics. Think similar
> to Wizardry but massively multiplayer. Write up tickets to support the
> example game."

Asked how a returning player is recognised, he chose **accounts with
sign-in**; asked how, he chose OAuth through Discord or GitHub:

> "oauth probably makes most sense just so we don't have to care about
> security."

Asked which talking players get, he answered:

> "free text, do I really need word filters? let em type whatever like
> 4chan we don't care about filters lol
>
> mute and block is ok
>
> nobody gonna read reports sorry this is an "example game""

Asked how big the world is and where it runs, he answered:

> "idk if it can run on the *same* vm as trails we'll have to measure
> usage but certainly would prefer an always free tier vm like if not
> oracle then what about ec2 or something basically its highly unlikely
> we'll ever have thousands but probably dozens on launch/peak and 0-5
> people on avg these are not broad appeal games and we don't intend to
> have al ong lifecycle with many updates more likely it will have an
> endless loop somehow"

**Rules:**

- **The example after trails is "delve", an original first-person
  online dungeon world.** `D-2026-11-28.13` (examples, licenses)
  - It starts when trails is built fully: its first ticket waits for
    2791 (trails measured) and 2790 (trails online).
  - It is first person on a grid, drawn as pictures per slot (2743's
    picture skin), the way the old crawlers drew their corridors. The 3D
    labyrinth skin (2753) is not needed and stays parked.
  - It is never named or styled after Wizardry or any other game, its
    look, its classes, its monsters or its words. The genre (a town, a
    labyrinth of floors under it, battles from the front) is old and
    common; the world, the story, the numbers and the pictures are ours,
    made for it.
  - It is one shared world. Each player has one character (a party of
    one, ADR-0033's rule), and players group into parties to go down
    together. Battles are in rounds, with a time to choose.
  - It runs without updates for a long time: the world renews itself in
    a loop (the deep floors reshape on a cycle, monsters and treasure
    come back), so the same release keeps being worth playing. Nick may
    veto the shape of the loop when the design ticket (3601) shows it. **Narrowed by:** D-2026-11-28.28.
- **Players sign in through GitHub or Discord (OAuth).** `D-2026-11-28.14` (examples, networking)
  - The server keeps no password and no email. It keeps, per account,
    a keyed hash of the provider's user id, the character, mutes and
    blocks, and when it was last seen.
  - A player can delete their account and character from the game.
  - Nick registers the two OAuth apps himself (free); agents never do.
  - This is not 1148's accounts (ratings, matchmaking): 2633 and 2634
    build the sign-in alone, and 1148 builds on them later.
- **Chat is free text, unfiltered, with mute and block, and no
  reports.** `D-2026-11-28.15` (examples, networking)
  - Channels: the players near you, your party, the whole world, and a
    whisper to one character.
  - Messages are relayed, never stored on the server.
  - The engine's chat (2635) has a filter hook that passes everything
    by default; delve sets none. 1149 (parked) still plans the word
    filter and reports for games that want them.
  - **Not legal advice, but flagged:** a public service where strangers
    type to each other can fall under online-safety laws whatever its
    size (the UK's Online Safety Act, the EU's Digital Services Act).
    Signing in through GitHub or Discord keeps players at those
    services' minimum age of 13. A lawyer's look is worth it before
    delve is announced. What stays possible without reading reports:
    Nick (or an agent he asks) can ban an account and delete a
    character with the server's operator command (2636).
- **Hosting is always free.** `D-2026-11-28.16` (examples, networking, money)
  - Dozens of players at a peak, 0 to 5 on average, one world on one
    server.
  - 3608 measures delve's server. If it fits beside trails on trails'
    VM (2618), it runs there as a second service; if not, on a second
    Always Free VM (Oracle's Always Free tier has room for a second
    micro VM); if Oracle refuses, Google Cloud's always-free e2-micro.
    AWS EC2's free offer runs out (12 months, or credits for new
    accounts) and is not always free: 3609 checks each offer on the day
    and says so.
  - The rule of 2026-11-23 still holds: anything that costs money waits
    for Nick.
- **This unparks, for delve only:** `D-2026-11-28.17` (examples, parking)
  - the dungeon-crawler pieces it needs: 2741–2752 (the labyrinth, the
    view, the 2D skins, the automap, the party, items, making
    characters, battles, the battle screen, abilities, encounters and
    drops, shops and services);
  - the message log, 2766.
  - 2753 (the 3D skin), 2754 (the single-player crawler example and
    template) and 2755 (its bots) stay parked, and so do the rest of
    networking and 1150's MMO-scale research: dozens of players are not
    MMO scale. **Narrowed by:** D-2026-11-28.28, D-2026-12-21.7.
- **The new tickets:** `D-2026-11-28.18` (examples, networking) 2631–2637 (the shared world, its views, sign-in,
  chat, the server's world host and its files), 2638 (a country check on
  the server, below), 2797 (party battles
  with several players), 3272 (a line of free text and the chat panel),
  3356 (opening a web address in the browser), 3601–3609 (delve
  itself) and 2870–2871 (the skill pack and the book). 36xx is a new
  block, since 27xx is full.
- `D-2026-11-28.19` (networking, game) This does not answer the game's 0053: nothing networked reaches
  Visions of Shuyi through this decision (ADR-0006 §10).

### delve is offered in the United States only

Told that unfiltered chat between strangers may fall under the UK's
Online Safety Act or the EU's Digital Services Act, Nick answered:

> "yea idc this isnt our main product so we're spending the minimum
> possible on supporting it and so if that means georestricction to US
> only then yea"

**Rules:**

- **delve's server admits players from the United States only.** `D-2026-11-28.20` (examples, networking) It
  looks up the country of a connection's address when the connection
  opens, and refuses others with a message saying delve isn't offered in
  their country. 2638 adds this check to `shuyi-server` for any game, and
  delve turns it on with `US` (3607, 3609).
- **No personal data comes of it.** `D-2026-11-28.21` (examples, networking) The country is looked up in memory
  and never logged or kept, like the address itself (2616).
- **The lookup costs nothing.** `D-2026-11-28.22` (examples, money, licenses) The country table is a free file under a
  permissive licence (DB-IP's *IP to Country Lite*, CC BY 4.0 as last
  known; 2638 checks it on the day and asks Nick before using anything
  else), refreshed monthly on the server, with its credit on delve's
  privacy page.
- **A check by address is not airtight.** `D-2026-11-28.23` (examples, networking) A VPN gets around it. It
  shows that delve is not offered elsewhere, and that is as far as Nick
  wants to go. The site card, the sign-in screen and the privacy page say
  "United States only".
- **The legal flag stays as it is, for the US.** `D-2026-11-28.24` (examples, networking) This is not legal
  advice. Even in the US, a service where people type to each other has
  duties: one example is reporting child sexual abuse material it learns
  of. The operator's ban and delete (2636) are how Nick acts. A lawyer's
  look is still worth it before delve is announced, and Nick may skip
  it.
- **Trails is unchanged.** `D-2026-11-28.25` (examples) It has no chat, so it needs no country check.

## 2026-11-28: parity with the other engines, the tiers, and the north star

Source: Nick, in a session of this repository that compared Shuyi with
the other agentic game engines (ticket 2924; the field is in
[`research/2924-agentic-engines.md`](research/2924-agentic-engines.md)):

> "analyze other agentic game engines like wanaka and
> https://github.com/jsvd/arcane and ensure we are ahead of the pack in
> all areas. when uncertain if it fits in my philosophy you can ask me
> ahead of time."

and, while the research ran:

> "do not assume our engine is superior in any way, don't be a glaze
> bot. We want to be fully fledged, the first choice, no trade offs."

**Rule:** `D-2026-11-28.26` (benchmarks, scope) a comparison never assumes Shuyi is ahead. A feature another
engine has and Shuyi lacks, or does worse, is a gap and gets a ticket;
"ours is better" needs evidence from the code.

### The tiers

Asked what happens to the work parked until Visions of Shuyi launches,
Nick:

> "visions of shuyi has most of the features it needed already so we can
> unpark some now but ensure their milestones are reflected
> appropriately. anything visions of shuyi affecting is tier 0, anything
> mvp affecting is tier 1, anything to get us up to parity with the other
> engines is tier 2."

and, for the rest:

> "north star tier 3, with near term in tier 2. 3D and genre packs tier
> 2. Consoles tier 3"

**Rules:**

- **Four tiers** `D-2026-11-28.27` (scope, process) (`tickets/README.md`, *Tiers*): 0 affects Visions of
  Shuyi; 1 the MVP; 2 parity with the other engines, 3D and the genre
  packs included; 3 past parity: the north star's app and the consoles.
  A ticket's `tier:` says which; 3563 gives every open ticket one and
  makes the lint require it.
- **Unparked to tier 2** `D-2026-11-28.28` (parking), by the groups he picked ("Real-time core,
  Visual effects, Grids and generation, Real-time verification", then
  "Online play, Accessibility + MIDI + split screen", then 3D and the
  genre packs): 181 tickets, listed in 2924's completion notes. Among
  them: real time (1119–1125, 1127, 1128, cameras, collision, clips,
  Tiled and LDtk), animation (skeletal, state machines, procedural),
  particles and the wgpu renderer's effects (3325 still waits for 3079),
  hex, isometric, field of view, noise and level generators, the tick
  soak, online play (lockstep, relay, LAN, sessions, referee, rollback,
  peers), accessibility, MIDI, split screen, all of 3D, and the genre
  packs (real-time strategy, visual novels, mysteries, crawlers, RPG,
  action RPGs, roguelikes, fighting, idle, racer, tower defense, the
  small examples). The crawler pieces delve had unparked the same day
  (2741–2752, 2766) are tier 2 as well, and 2753–2755, which delve's
  entry above kept parked, are unparked by this answer. **Narrowed by:** D-2026-12-16.3.
- **Still parked:** `D-2026-11-28.29` (parking) the editor (2506–2508; 3526 decides its path),
  phones (2407, 3015), the consoles and old handhelds (tier 3), the
  in-house platform's winit chain, store services, Steam networking,
  accounts and chat, and the rest no group named.

### Generative models: compare first

Asked whether Shuyi should help an agent use AI models for art, music
and voices, Nick: "make a ticket to compare options". **Rule:** 2922
compares them; nothing generative is built before he decides it. **Narrowed by:** D-2026-12-14.9.

### The install and the session's cost join the MVP

Asked whether prebuilt binaries and a one-command install join the MVP,
Nick picked "MVP, unsigned + checksums". On the MCP session's cost (every
`step` answering everything since `start`, a tool list of about 325 KB):

> "some of this is covered in https://github.com/Zafnok/shuyi-engine/pull/690
> and I am working 2873 right now. Likely yes we should work this before
> mvp"

**Rules:** `D-2026-11-28.30` (releases) 3562 (binaries, unsigned, with `SHA256SUMS`), 3467 (the
session answers only what is new) and 3471 (the tool list's size and
access markers) are MVP tickets, and 2005 waits for them.

### No service of ours, and no telemetry

On hosting games, a gallery or game servers:

> "we won't offer this functionality. We don't plan on monetization for
> the engine so we don't want to offer an at cost service."

Asked whether `shuyi publish` to the developer's own itch.io or GitHub
Pages is still fine: "Yes, own accounts only". On learning from
strangers' sessions:

> "I don't want any way of automatic data collection or telemetry sent
> without consent. T3code got in trouble for this recently. There should
> be no mechanism not even opt in to automatically hand us telemetry."

Asked about a command that writes a local report:

> "yes, local file, and the agent is expressly never allowed to run it.
> Only a human should be able to execute it."

On vision-model or LLM playtesters that cost money per run:

> "again we will not provide a charity, the game engine already takes 0
> royalties or subscription fees or buy in, we don't want to run at
> cost."

**Rules:**

- **Shuyi runs no service and pays for nothing on a user's behalf:** `D-2026-11-28.31` (money, scope) no
  hosting, gallery, game servers or paid model runs for users.
  `shuyi publish` (3357) uploads only to the developer's own accounts,
  off until the developer picks a place.
- **No telemetry of any kind, not even opt-in.** `D-2026-11-28.32` (scope) Nothing in the engine,
  its tools or its templates sends data anywhere on its own.
- **`shuyi feedback` (3497) writes a local file, and only a person runs
  it:** `D-2026-11-28.33` (tools) it refuses without a terminal, under an agent's environment, and
  without a typed word; the skills tell agents never to run it.

### The benchmark publishes every row

> "absolutely publish every row. We don't want to hide anything. If we
> are missing in a category, our next release(s) should focus hard
> there."

**Rule:** `D-2026-11-28.34` (benchmarks) 3432 publishes every row, losses included; a lost category is
what the next releases focus on.

### Rules: Rust and Rhai, and a Rhai template measured

Asked whether the short path should offer Rhai rules that reload live,
Nick picked "Rhai template, measured" (3498). Asked about a rules-as-data
layer like Vitric's: "No".

### 3D

Asked whether Shuyi is 2D first: "3D is tier 2 parity". The 3D tickets
(3101–3123, 2320) are unparked.

## 2026-11-28: the north star, a studio for games in one pane

Source: Nick, in the same session:

> "beyond what the comparison finds, or in addition to it or amendment to
> it, I want to also raise the bar with regards to parallelization /
> compaction / one session agentic game development. It may be a huge
> breakthrough to deliver something similar to Claude projects / Cursor
> but for games. One chat pane, never need to start a new session per
> ticket or manually care about context windows, auto compact,
> orchestrate multiple tickets in a DAG, even when tickets are wrong
> about blockers / concurrency (i.e. 2 tickets that mention sprites
> almost certainly conflict somehow, recognize this and don't run
> concurrently), raise issues as directed by user (if they want full
> technical control or only game design control or they want to one shot
> the game)
>
> this would be an amazing vision for us to shoot against for a major
> overhaul, much after MVP. a north star of sorts."

Asked whether Shuyi builds its own app or rides on the harnesses:

> "harnesses first, shuyi app later (shuyi studio sounds ok but we can
> workshop other names).
>
> but ideally if we're going harnesses first, then that's tier 2 work,
> and not really north star. north star tier 3 is the studio.
>
> and harnesses should then include i.e. plugins / mods that
> fundamentally shift the UI of the harness and behavior not just skills
> and mcps."

Asked whether it is for the engine's tickets or for games:

> "the studio is for games NOT the engine. So I will test it by using it
> on Visions of Shuyi work. It will be for every game made with the
> Shuyi Engine."

Asked whether its small near-term pieces may start before the MVP:

> "the ones that fix major issues go in with mvp. The cheap ones go in
> with tier 2. and the north star hard work goes tier 3."

Asked whether one chat may conduct several tickets at once: "Yes, per
worker". Asked about the long-horizon eval's spend:

> "I have claude ultra plan, what are we doing asking about model
> tokens, I am not on api pricing and have a high subscription cap."

Asked how many control levels: "Four". The floor: "Money + anything
leaving the machine". How a non-coder gets the toolchain:

> "if the release download doesn't violate license terms or cost money
> then we can do that but otherwise why does it matter they will be fine
> just asking Claude "build me DOOM using Shuyi Engine" and im sure your
> auto perms will work fine to one shot"

**Rules:**

- **The studio is for games,** `D-2026-11-28.35` (crew) every game made with Shuyi, tried first
  on Visions of Shuyi's work. The engine's own ticket tools are separate
  repository work. **Revised by:** D-2026-12-03.17.
- **Harnesses first, at tier 2:** `D-2026-11-28.36` (crew) the studio rides on Claude Code, Codex
  and Cursor through skills, MCP, and plugins and mods that change the
  harness's own UI and behaviour (3721). Its tickets are 2923 and
  3701–3721 but 3718, open at tier 2.
- **The north star, tier 3, is Shuyi Studio** `D-2026-11-28.37` (crew, parking) (a working name), an app
  of our own; its research, 3718, stays parked.
- **The engine-repository pieces that fix major problems join the MVP:** `D-2026-11-28.38` (process, releases)
  reserved ids (3564), the ADR index's union (3565), and footprints and
  the conflict check (3567, 3568), which holds the sprite case. The
  cheap ones are tier 2 (3566, 3569–3573).
- **Four control levels:** `D-2026-11-28.39` (crew) `engineer`, `designer`, `director` and
  `one-shot`. **The floor** at every level: money, accounts, publishing,
  licenses, and anything that leaves the machine.
- **Rule 1 holds per worker:** `D-2026-11-28.40` (crew, process) each worker works one ticket or item, one
  branch, one PR; one chat may conduct several, up to the user's agent
  count. 3708 updates `AGENTS.md` when the conductor lands.
- **No token budget questions:** `D-2026-11-28.41` (crew, money) the evals run on Nick's subscription.
- **The toolchain:** `D-2026-11-28.42` (crew, licenses) a bundled download only if every bundled tool's
  license passes ADR-0002 §8 and it costs nothing; otherwise the agent
  installs the official toolchain (3562's `shuyi setup`, 3718).

## 2026-11-28: games show a "Made with Shuyi Engine" card unless they turn it off

Source: Nick, in a Claude Code session on 2026-11-28:

> "would be good to have an opt out title intro card like "Made with
> Shuyi Engine" similar to other game engines which probably needs our
> own logo and such make tickets for this and to port to our own Visions
> of Shuyi"

**Rules:**

- **Every game shows the card unless it turns it off.** `D-2026-11-28.43` (features, licenses) It is on by
  default, in every new game and every game that moves its pin past
  3279, and one call turns it off. Turning it off is always allowed and
  free: the licenses (MIT OR Apache-2.0) ask nothing of the kind. **Narrowed by:** D-2026-12-19.6.
- **The engine gets a logo of its own.** `D-2026-11-28.44` (names) 2874 draws it, a mark and a
  wordmark, with the card's pictures in colour and in one bit. Nick picks
  one of three candidates. It is original, nothing of the game's, and
  not like another engine's mark.
- **Visions of Shuyi shows the card** `D-2026-11-28.45` (game) (`game#1430`), and its credits name
  the engine.

## 2026-11-28: no up-to-date branch rule for `main`

Ticket 3574's survey found that two PRs, each green on its own base,
broke `main` once merged close together four times (2026, 2072, 2276,
3550). Asked whether `main`'s ruleset should require a branch to be up
to date with `main` before it merges, Nick answered:

> "no, this slows down concurrent development."

**Rule:** `D-2026-11-28.46` (process) `main`'s ruleset never requires an up-to-date branch, and no
merge queue is planned. Parked 2016 no longer turns the setting on. A
PR that breaks `main` next to another is caught after the merge
instead: ticket 3580 makes a red `main` open an issue that the next
session fixes before its own ticket.

## 2026-11-28: a green `main` only at a release, Nick's own order, and `shuyi-net` in 0.1

The retro of PRs #489–#680 found that `main` broke twice from PRs
merged seconds apart (#544, #675), and that no check is required to
merge. It reported After-MVP work done while the release waited. It
asked whether `shuyi-net` should publish in the first release. Nick
answered:

> "dont care enough about this to slow down concurrent development, we
> can always revisit red main for releases i.e. require a green passing
> main before cutting a release but not in general day to day dev"

> "I will work on whatever I like, I work thru release blocker at same
> time as online just because a lot of the tracks block themselves by
> working on the same files so it makes sense to work on 2 separate
> tracks at same time"

> "Unnecessary, but if its minimally viable, it can"

> "I'm fine with growing the backlog, you can file amendments and new
> tickets as many as required. But combine small, related tickets
> together."

**Rules:**

- **No required checks day to day.** `D-2026-11-28.47` (process, releases) `main`'s ruleset keeps a pull
  request and no required status check. Merges aren't held until a
  branch is up to date. This answers 2060's first question. 2005 no
  longer turns those settings on at the release.
- **A release needs a green `main`.** `D-2026-11-28.48` (releases) A tag is refused unless this
  repository's CI finished green on the tagged commit itself (a
  cancelled or skipped run doesn't count). That comes on top of the
  game's green report. 3551 checks both.
- **Nick picks the tickets.** `D-2026-11-28.49` (process) No skill, lint or ticket ranks one track
  above another, and a retro doesn't report After-MVP work as a problem
  in itself. Release blockers and other tracks run side by side.
- **`shuyi-net` may publish in 0.1** `D-2026-11-28.50` (releases, networking) if it is minimally viable: its
  rooms bound what a peer can make them send (2623), and its public
  types follow ADR-0039 (3556, then 3904 for its last two). 2005 doesn't wait for 2623: if it isn't
  done by the release, `shuyi-net` stays unpublished for that release.
  **Narrowed by:** D-2026-12-23.3.
- **The backlog may grow.** `D-2026-11-28.51` (process) A retro or an audit files every ticket and
  amendment it needs, combining small related ones. No cap.

## 2026-11-29: CodeRabbit on the engine, as a trial

Asked whether to try CodeRabbit, an AI reviewer free for public
repositories, Nick installed its GitHub App on this repository and said:

> "installed, lets get it set up."

**Rules:**

- **It reviews every PR of this repository** `D-2026-11-29.1` (process) except Dependabot's and the
  News posts, as `.coderabbit.yaml` says (ticket 3584, ADR-0174). It is
  free; nothing is paid for it. **Revised by:** D-2026-12-15.2.
- **It is a trial.** `D-2026-11-29.2` (process) Ticket 3585 judges it after three weeks, on how
  many of its comments led to a fix, and says whether to keep, tune or
  remove it. Uninstalling the app ends it. **Revised by:** D-2026-12-15.1.
- **It is advice, never a gate,** `D-2026-11-29.3` (process) and it doesn't cover the game
  repository.

## 2026-11-29: Macs from the M1 on, no older Macs

3032 (#534) left follow-ups for older Macs: 3349, to make a game with the
in-house sound start on macOS before 14.2, and Intel runners beside Apple
silicon in 3348's capture route. Nick said:

> "I don't need to support these Macs. This is my cutoff - must support
> M1 gen of Mac and later. Don't need to support super old Macs. Let's
> clean up any tickets trying to add legacy support for legacy macs."

**Rules:**

- **Shuyi supports Macs with Apple silicon, the M1 and later.** `D-2026-11-29.4` (targets) Intel
  Macs aren't supported, and no ticket adds or keeps work for them.
- **macOS 14.2 may be the floor.** `D-2026-11-29.5` (targets) Every M1 runs it and later releases,
  so CPAL's 14.2 (ADR-0142) isn't worked around. 3349 is dropped, and
  3084 no longer waits on it. `mac-floor.sh --expect 14.2` stays, so a
  CPAL that asks for a newer macOS is still seen.
- **3348 records Apple silicon alone.** `D-2026-11-29.6` (targets) Its `macos-15-intel` runner is
  out of scope.
- **The Intel half of what we build goes,** `D-2026-11-29.7` (targets) in 3359: the
  `x86_64-apple-darwin` slice of `shuyi export macos`, the Intel runner
  of `sound-macos`, the Intel `shuyi` binary of a release, and the docs
  that name Intel Macs, with the floor written in
  `docs/targets/desktop.md`.

## 2026-11-30: the engine moves to Ibasho's organization and stays Nick's

Nick is moving his repositories into a GitHub Team organization owned by
Ibasho Corp., the company that makes Visions of Shuyi. Asked whether the
engine should stay on his own account, since it is his, he said:

> "I own it but github support won't raise actions concurrency for
> individual accounts even on Pro plan and it's slowing engine dev down
> that's why I need Teams plan to request a concurrency raise to 120"

and, of the website's new address:

> "since the engine doesn't belong to Ibasho I figure it's best to put
> that one there."

**Rules:**

- **The engine is Nick's.** `D-2026-11-30.1` (process, licenses) Hosting it in Ibasho Corp.'s organization
  is for Actions' concurrency alone, and gives Ibasho Corp. no rights
  beyond the licenses'. The README's *Who owns it* says so (ticket 3588).
- **The licenses' copyright line stays in Nick's name.** `D-2026-11-30.2` (licenses)
- **The website moves to `shuyi.dev`,** `D-2026-11-30.3` (docs, names) Nick's own domain, not one of
  Ibasho Corp.'s.

## 2026-12-01: what 1.0 is for

Ticket 3525 asked Nick eleven questions from the blind-spot audit of
2026-11-23, which found that the first release (2005) would be a kit for
grid and turn games rather than a general 2D engine. Since the ticket was
written, his answer of 2026-11-28 (*the tiers*) had already unparked
every ticket it named to tier 2. So each question became: does it join
the first release, or stay at tier 2, after it? The "1.0" below is the
first release, whatever its version number (2005's version policy).

### Cameras and draw order

> "I think scrolling and zooming can be later, but Z-ordering should be
> mvp"

Asked whether 1.0 should still leave room for cameras, so that adding
them later doesn't break games:

> "if the lift is low the support can be shipped in mvp but I want to
> stay hyperfocused on shipping *something* to crates.io soon. And I have
> no problem bumping ver frequently (though we will need a manual
> trigger from me on major feature addition / release time). So
> basically I would rather not account for them just so we have
> something to ship and we can break it later as long as we already have
> the agentic notification of version bump breaks setup by then"

### Numbers, animation and maps

> "I want to consolidate all similar types we need before mvp so
> probably should be 1.0"

> "since Visions of Shuyi will need animated tiles and sprites I think
> they should be 1.0 but the importers seem firmly tier 2"

### The rest

Nick took the recommendation on each of the others, picking these
answers:

- the real-time core: "After 1.0, say so (Recommended)";
- 3237's effects on today's renderer: "Keep 3237, tier 2 (Recommended)";
- pixel art or smooth 2D: "Smooth 2D too, after 1.0 (Recommended)";
- positional sound: "After 1.0 (Recommended)";
- a game's whole rules as a script: "After 1.0 (Recommended)";
- two reference games: "Neither, after 1.0 (Recommended)".

Tiled and LDtk (2274) was not asked on its own: his answer on
animation ("the importers seem firmly tier 2") was recorded as its
answer, and he was told so.

**Rules:**

- **1.0 ships soon, and breaks are fine after it.** `D-2026-12-01.1` (releases) Nothing joins the
  first release only to spare a later break. A break comes in a new
  version, and the version is raised and a release cut only when Nick
  says so: nothing tags or publishes on its own (2005's release starts
  from a tag he pushes).
- **Draw order is in 1.0:** `D-2026-12-01.2` (releases, features) 3282, split out of 1120. Sprites and
  overlays carry a sort key, and every painter draws each layer by it.
  It is tier 1, and 2005 waits for it.
- **Cameras, scrolling and zoom wait** `D-2026-12-01.3` (releases, features) (1120, tier 2), and 1.0 leaves no
  room for them. When they come they may break the frame's API and its
  snapshots, but only once the game's watcher of engine changes works
  on released versions, so the game is told of the break (2005's game
  ticket keeps it working). 3343 (culling to the camera) stays tier 2
  with them. **Narrowed by:** D-2026-12-14.6.
- **One number type is in 1.0:** `D-2026-12-01.4` (releases, features) 2139 (fixed-point numbers, vectors,
  rects, angles, square roots), tier 1. The real-time work built on it
  (1119, 1122, 2124, 2701) stays tier 2.
- **Animation clips and animated tiles are in 1.0,** `D-2026-12-01.5` (releases, features, game) because the game
  will need them: 2231 and 2359, tier 0. The sheet importers (1123),
  Tiled and LDtk (2274, 1124) and particles (2103) stay tier 2.
- **1.0 is for turn-based and grid games drawn as pixel art, and says
  so.** `D-2026-12-01.6` (releases, scope) 2843's README and the book say that real time (free movement,
  collision, cameras) and smooth 2D come in later releases. Online
  real-time play (2604, 2605) is not in 1.0. **Narrowed by:** D-2026-12-24.4.
- **Tier 2, after 1.0, unchanged:** `D-2026-12-01.7` (releases, features) 3237 (effects on today's renderer),
  3236 (smooth 2D's research, which reports to Nick before anything is
  built), 2363 (positional sound), 2146 (a game's rules as a script),
  2736 and 2738 (the match-3 and the brick-breaker).
- **The tickets:** `D-2026-12-01.8` (releases) 2005 waits for 2139, 2231, 2359 and 3282, and no
  ticket is blocked by this decision any more.

## 2026-12-01: shuyi-procgen's name is held, once its scope is checked

Ticket 2118 adds the crate `shuyi-procgen`, and CI's `layers` job fails
an engine crate whose name isn't on crates.io. Claude checked the index
on 2026-12-01: `shuyi-procgen` was free. Asked to hold it as
`shuyi-net`'s was, Nick said:

> "ensure new crate has enough scope and no overlap w existing crates before deciding we need this new one and if so we can hold it now"

Claude checked both:

- **Scope.** Four tickets build it: noise (2118), the level generators,
  regions and generate-and-test (2119), wave function collapse (2165),
  and the roguelike example and template (2735). 2764's generated areas
  use 2119's generators. The catalog has planned it as the `roguelike`
  answer since 2003.
- **Overlap.** None to merge. `shuyi-assets`' corner sheets (`corners`)
  have a small value noise of their own: a lattice that tiles each
  picture, rolled from `SimRng`, made at tool time. A default crate
  can't depend on a module (ADR-0009 §4), and moving it would move every
  corner sheet a seed made. `WeightedTable` goes in `shuyi-core`, not
  here (2119, the redundancy sweep of 2026-11-28), and field of view is
  the core's (2120). The `delve` example (3603) makes its floors
  with 2119's `rooms`. A kit of `shuyi-core` (ADR-0173) would be on in
  every game, where few kinds generate maps.

**Rules:**

- **`shuyi-procgen` is held** `D-2026-12-01.9` (names) as an empty 0.0.0 placeholder like
  `shuyi-net` (a library with no code, both license files, a README
  that points here), owned by `Zafnok`, published by Nick with a
  short-lived `publish-new` token for `shuyi-*`. 2118's PR merges after
  it.

## 2026-12-02: the studio's layers serve the engine too, and sessions talk while they work

Source: Nick, in a Claude Code session on 2026-12-02, amending *the
north star* (2026-11-28):

> "for the planned orchestrator and such, I know i said to focus on the
> game, but I also guess some layers can also be used by the engine too
> so yea I guess expand some layers
>
> and one thing I think of is a way to minimize merge conflicts or
> otherwise redoing work
>
> say ticket A working on MCP has supposedly no blockers and ticket B
> working on CLI has supposedly no blockers, typically I would start both
> at one time and when we have a DAG it would be expected both would feed
> into it at the same time but if it turns out they have overlapping
> areas of concern in some part it would slow us down or cause
> duplication of work or cause divergent ways of doing things which would
> only be found in a later retro
>
> it would be good to have a cross-session messaging protocol (or find if
> one already exists - since I know claude code for instance can message
> cross-session) which broadcasts "hey I'm working on this file now for
> this reason, lmk any concerns" and any concerned session can ping back
> "hey I'm also working on this file" or "hey please let me know early
> what you decide to do around this" and they can keep an open line of
> communication *during* the dev process rather than only finding out
> later during merge conflict and quick path to resolution process"

Claude checked what exists, on 2026-12-02: each harness has messaging of
its own, and none crosses harnesses or knows which files a session is
on. Claude Code's local sessions message each other (`SendMessage`), and
its experimental agent teams share a task list and a mailbox; Codex's
`codex queue` sends a message into a running session. MCP Agent Mail
gives agents an inbox and advisory file leases, but as a server of its
own, which ADR-0187 §8 rejects for live state, and its Rust version's
license carries a rider. So Shuyi's channel is a part of the journal
(3703), delivered through each harness's own messaging and hooks.

**Rules:**

- **The studio's layers serve the engine's own tickets too, where they
  fit.** `D-2026-12-02.1` (crew) Games stay first: Visions of Shuyi is the first test, and where
  a game's need and the engine's pull apart, the game's wins. Which
  layer fits the engine is technical, the agent's to say:
  - already for both: the planner, the live state, landing, `status`
    and the charter, context packs, answers by ref, the conductor and
    stacked items (3701–3708, 3720);
  - widened now: the validator, for an engine ticket's acceptance lines
    (3714), and the harness plugins' surfaces, for the engine's
    repository as well (3721);
  - for games only, by their nature: a game's items, design, acceptance
    files and asset footprints (3709–3711), the control levels (the
    engine keeps its fixed profile, ADR-0187 §5), taste memory (the
    engine's profile asks Nick every product question), the eval's
    brief (3716, 3717), a game's conductor (3719), and the parked app
    (3718).
- **Sessions say what they are about to change, while they work.** `D-2026-12-02.2` (crew, process) A
  session broadcasts the files and resources it is starting on and why;
  a session on the same ones answers "me too", "tell me what you
  decide" or a concern, and the line stays open until both land. 3729
  does it now through the harness's own messaging, in the `work-ticket`
  skill; 3730 makes it part of `shuyi work`'s journal, for the engine
  and every game; 3731 delivers it through each harness's hooks.
- **A message between sessions on one machine doesn't leave it,** `D-2026-12-02.3` (crew, process) so it
  is not on the floor. A peer's message is advice: it never changes a
  ticket's scope by itself, and an agreement between two sessions is
  written in both tickets' completion notes.

Later in the same session, on how the loop should feel (one misspelt
word is in brackets, as Nick meant it):

> "im envisioning for the user interfacing w the engine provided studio
> one continuous thread, like Claude Desktop's Projects interface, and
> just continuously hammering thru all unblocked tickets, only stopping
> to prompt on explicit design decision questions (our current "needs
> Nick" tickets) or setup tickets
>
> and the user can at any point turn on braindead mode and the
> orchestrator will not prio those type of tickets and just do the ones
> that don't need human in the loop
>
> and each ticket would get its own sub-session, potentially using
> multiple agents per session (defaulted to not and only using rec model
> / effort, but for research type tickets I find ultracode with a handful
> agents [works] ok, and retro often needs a few agents too)
>
> and we would have to be smart about context mgmt
>
> basically we should take a bit of inspiration from i..e Lauren Tan and
> Matt Pocock skills for making some bits work but without outright
> stealing all their ideas bc a lot of this should be automatic behind
> the scenes glue
>
> I want a nice looping infra"

> "user might say "priority 0 is now getting 3D support on the engine"
> and then we're unfolding the 3D as a track into a DAG and finding the
> top lv blockers, getting them sorted, and just going thru the list,
> concurrently if possible, up to a hardware limited cap (i.e on a
> powerful machine like mine, maybe 10 sessions can run at once)"

> "should be as few mrg conflicts or manual human touchpoints as possible
> once they set the course... like a ship with autopilot"

> "without compromising on involving the human in real design decisions
> (or if their profile is to be very involved can involve whenever)"

**Rules (the loop):**

- **One thread runs until nothing is ready** `D-2026-12-02.4` (crew, process) (3732). It loops through
  every ready ticket or item, each in its own worker session, and stops
  for the human only at a design decision, a setup step or a sign-off
  (an engine ticket's `nick_input: decision`, `setup` or `sign-off`; a
  game's blocking question or the floor). While one waits, the loop goes
  on with the rest; it stops only when nothing else is ready.
- **The user sets the course** `D-2026-12-02.5` (crew, process) (3732): "priority 0 is 3D" unfolds the
  goal's tickets and everything they wait on into one graph, top-level
  blockers first, and the loop works that graph before anything else.
  A parked ticket in it is a question to the user, never started on its
  own (`AGENTS.md`, rule 3).
- **Hands-off mode** `D-2026-12-02.6` (crew, process) (Nick's "braindead mode"; `hands-off` is the
  working name in commands, which he may rename): the loop skips what
  needs a human and does everything else, then lists what waits. It
  never answers a design decision for the user and never crosses the
  floor; it holds them.
- **Real design decisions stay the user's.** `D-2026-12-02.7` (crew, process) Fewer touchpoints come
  from better plans and fewer conflicts, never from deciding for the
  user: what is asked is the user's control level (ADR-0187 §5), and an
  `engineer` level is asked whenever it wants. The engine keeps its
  fixed profile.
- **The default is to check in on heavy design work only.** `D-2026-12-02.8` (crew, process) Nick, last
  in the session:

  > "but usually the person prob wanna be like me and only check in
  > around the heavy design work not around technical minutiae that
  > nobody who doesn't read the code would care about"

  So `shuyi new` recommends `director` (3710), and at `director` a feel
  or look-and-sound decision whose answers lead to large, different work
  is asked, batched, instead of assumed (3712). Technical choices are
  never asked below `engineer`.
- **Each ticket gets its own session** `D-2026-12-02.9` (crew, process), with one agent and the ticket's
  recommended model and effort by default; a ticket that says so (a
  research ticket, a retro) gets a handful (3733).
- **The cap is the machine's** `D-2026-12-02.10` (crew, process), and the user's agent count is a hard
  cap over it (3733): about 10 sessions on Nick's machine, measured from
  its cores, memory and disk, not assumed.
- **Inspiration from others' skills, in our own words** `D-2026-12-02.11` (crew, licenses) (2925): Matt
  Pocock's and Lauren Tan's published skills are studied for what the
  studio should do automatically, behind the scenes; nothing is copied.

## 2026-12-02: better images with machine learning failed; no separate repository

Ticket 2901 measured whether machine learning makes a game's pictures
smaller, faster or better looking ([its result](research/2901-better-images.md)).
It didn't: the learned codec (Cool-chic) wasn't reliably smaller than
JPEG XL at equal looks and took about 3.4 s and 0.5 GB to decode one
1920 × 1080 backdrop in wasm32, and the neural upscalers scored below a
plain filter. Asked whether to start the separate repository ADR-0007 §6
planned, and its name, Nick said:

> "sounds like the experiment was a failure so I say we record it as such
> and put the stuff in the research repo and only record the result here
> and what versions we tried"

and, for the name: "No name needed now".

**Rules:**

- **No separate "better images" repository, and no plugin.** `D-2026-12-02.12` (features, process) ADR-0007
  §6's plan waits for a learned codec worth shipping; the result says
  what would make one.
- **The materials go to the research repository** `D-2026-12-02.13` (process) that ticket 2093 made
  (the decision of 2026-11-25), in a folder `2901/`: the measuring tool,
  the test set, the full report and tables, the figures and the notes.
  As that decision says, only tickets and the research reports link it.
- **The engine keeps the result and the versions tried** `D-2026-12-02.14` (process), in
  [`research/2901-better-images.md`](research/2901-better-images.md), and
  no measuring code: 2901's scripts are not kept in `xtask`.

The engine's follow-up tickets are Claude's, not part of the answer:
3808 and 3809 fix what the measuring found, and 3810 (the bake shrinks
pictures with the same pixels) is Claude's recommendation from the same
question, which Nick may veto.

## 2026-12-02: shuyi-server's name is held

Ticket 2616 makes the crate `shuyi-server` real (PR #796), and CI's
`check-publish --index` fails an engine crate whose name isn't on
crates.io. Claude checked crates.io's sparse index on 2026-12-02:
`shuyi-server` was still free. Asked whether to hold it now, under the
decision of 2026-11-26 (*shuyi-server's with its crate*), with holding
it now recommended, Nick chose:

> "Hold it now (Recommended)"

**Rules:**

- **`shuyi-server` is held** `D-2026-12-02.15` (names) as an empty 0.0.0 placeholder like
  `shuyi-net` and `shuyi-procgen` (a library with no code, both license
  files, a README that points here), owned by `Zafnok`, published by
  Nick with a short-lived `publish-new` token for `shuyi-*`. 2616's PR
  merges after it.

## 2026-12-03: which of others' agent habits the studio's loop takes

Ticket 2925 read Matt Pocock's skills, Lauren Tan's pstack and her own
repositories, gstack and Everything Claude Code at their sources, and
mapped each idea to a layer of the studio
([`research/2925-skills-as-glue.md`](research/2925-skills-as-glue.md)).
Nick had asked, in the ticket's session:

> "I wasn't particularly specific but I think if we do Matt Pocock
> grill-me on a loop and Lauren Tan formal verification they might be
> good
>
> but otherwise I wanna study all avenues of theirs (and i.e. gstack, or
> everything claude code) for what concepts we can borrow w/o outright
> plagiarizing."

Shown the report's ten build tickets (A to J) and the edits to open
tickets, he picked A, B, C, D, E, H, I, J and the edits, and on the
worker tickets wrote:

> "since this isn't web based I think anything around API specifically
> is unnecessary
>
> and we already have coderabbit and I think self checks are token
> wasters"

Asked whether his sign-off should still count when a PR he signed off
is rebased onto a newer `main` with its own changes unchanged
(recommended: ask him again), he chose:

> "Keep it if patch unchanged"

**Rules:**

- **Built:** `D-2026-12-03.1` (crew) the question pass, as skill steps (3735) and as data in
  `shuyi-work` (3736); a goal with no tickets becomes tickets (3737);
  invariants over a game's real rules (3738); the studio's protocols
  checked over every order of events, with an ADR (3739); a guard is
  seen failing (3740); the floor's guards as checks (3741); the loop
  learns in its idle time (3742); shipped skill text is linted (3743).
- **Not built:** `D-2026-12-03.2` (crew) the worker's routine by ticket kind (the report's F),
  and the worker and conductor self-checks (G): a fresh-eyes review
  before each push, testing the belief after two failed fixes, stuck
  detection. CodeRabbit already reviews each PR, and the self-checks
  cost tokens on every ticket. Nothing that adds a reviewer or a design
  round because a diff touches the public API is built either.
- **The studio's words avoid the sources' own.** `D-2026-12-03.3` (crew, licenses) Its interview is the
  *question pass*; no command, skill or file is named after another
  collection's skill.
- **A sign-off survives a rebase that leaves the patch unchanged.** `D-2026-12-03.4` (crew)
  `land` (3704) accepts the user's sign-off when the item's patch is
  the same as the one signed off; any change to the patch makes it
  stale. The patch's identity is
  the SHA-256 of `git diff --no-color --no-ext-diff -U0` from its
  merge base to its head (`--binary` too), with the line numbers
  dropped from each hunk header and each text file's `index` line
  dropped, since its blob ids change when `main` changes other lines
  of the file; a binary change keeps its full content in the hash.
  Each hunk is tagged with its place in the base file without a line
  number: how many earlier places in that file hold the same text
  as the hunk's removed lines (for a pure insertion, the line above
  it). Two patches making the same change at two places that read
  alike then differ, and lines added or removed elsewhere don't move
  the tag.
  With no context lines, a rebase that moves or changes
  only the lines around the change keeps the sign-off; whitespace
  counts, which `git patch-id` would ignore.
  This changes 3732's rule, which bound it to the head commit.

## 2026-12-03: a Linux game needs ALSA's library, and tells the player when it's missing

Ticket 3351 asked whether a Linux game must start, without sound, on a
system with no ALSA library (`libasound.so.2`): some minimal containers
and servers lack it, every desktop Linux and SteamOS has it. 3032 had
measured that neither sound backend starts there today: quad-snd's
program and the in-house one both name the library in `DT_NEEDED`, so
the system's loader refuses them before any of the game's code runs.
Offered keeping the requirement (like Bevy and macroquad, recommended)
or starting silent by loading ALSA at run time (like Godot and SDL;
about 600 lines, after the parked 3079), Nick answered:

> "require and notify player if they don't have"

**Rules:**

- **A Linux package needs `libasound.so.2` to start.** `D-2026-12-03.5` (targets, sound) No run-time load
  of ALSA is planned, and nothing waits for one: 3084 may make the
  in-house sound the default, and 3079 removes quad-snd, with the
  library still a requirement. `docs/targets/desktop.md` says so.
- **A player without it is told so, in words.** `D-2026-12-03.6` (targets) Where the library is
  missing, the player sees which library their system lacks and how to
  install it, not the loader's error alone, and the game doesn't start.
  The loader refuses before the game's code runs, so the notice comes
  from the package around the program: ticket 3361 builds it, for every
  system library the package needs, not ALSA's alone.

## 2026-12-03: a ticket that waits on the user blocks only what needs its answer

Source: Nick, in a Claude Code session on 2026-12-03, on the conductor
(3708) and the loop that runs a course (3732):

> "another thing I envision is setting it on long horizon DAGs, and not
> blocking on decisions to pick up new work
>
> so here is what I mean
>
> say some feature "ABCD" requires tickets 1, 2, 3, 4, 5, 6, 7, and 8
>
> ticket 1 - no blocker
> ticket 2 - need my direction
> ticket 3 - no blocker
> ticket 4 - blocked by ticket 1, and 3
> ticket 5 - blocked by ticket 2 and 4
> ticket 6 - blocked by ticket 5
> ticket 7 - blocked by ticket 4
> ticket 8 - blocked by ticket 7
>
> so what this looks like is, I would say, "do feature ABCD" and then I
> go to sleep
>
> then it would fan out and pick up first unblocked / only needs my input
> tickets into separate sub-sessions
>
> ticket 1 - completes no problem, alerting ticket 2 and 3 sessions along
> the way
> ticket 2 - waits on my input
> ticket 3 - completes no problem, alerting ticket 1 and 2 along the way
>
> now, of the first cohort, ticket 2 is still waiting since im asleep
>
> ticket 4 can now start, since it has no ticket 2 blocker
> once ticket 5 gets 4 unblocked, it cant start since 2 isnt done
>
> but ticket 7 and then ticket 8 can start
>
> we shouldnt block everything on ticket 2
>
> but ticket 2 should get the updates from other sessions while still
> blocking the critical path on the user input"

The decision of 2026-12-02 (*the studio's layers serve the engine too,
and sessions talk while they work*, its rules on the loop) already has
the loop go on while one ticket waits, and 3732 already asks a ticket
that needs the user as soon as it is ready, in the first cohort. It
gave that ticket no session of its own, though: the conductor asked
its question as written, and no session told it what the others did.

Later in the same session, Nick:

> "Remember we'd be making the studio as a mod of Claude desktop so
> even the inbox UI and UX and holding a question etc can all be
> modified from the base understanding."

**Rules:**

- **A ticket that needs the user is asked as soon as it is ready and
  gets a session of its own.** `D-2026-12-03.7` (crew, process) Its question goes to the user as
  written, as 3732 asks it, in the first cohort for a ticket with no
  blocker, within 3732's limit of three questions at a time. The
  session, as soon as the cap gives it a slot, prepares what the user
  will answer (the question with its options, costs and
  recommendation; a setup's steps) while the rest of the course runs,
  brings the question up to date as a new version of it, then waits
  (3751). An answer that comes first is final.
- **Waiting blocks only what needs the answer.** `D-2026-12-03.8` (crew, process) The tickets whose
  `blocked_by` reaches the waiting one wait for it; every other ticket
  runs as though it weren't there. The answer is never assumed: no
  ticket that needs it starts on the recommendation.
- **A waiting ticket hears the course.** `D-2026-12-03.9` (crew, process) The other sessions' landings
  and choices reach it while it waits, and its question is brought up
  to date when what landed changes it, so the user answers what is true
  when they read it, not what was true when it was asked.
- **Asking never stops the loop.** `D-2026-12-03.10` (crew, process) A question is posted where the user
  will see it, and the conductor goes on; it waits on the user only
  when nothing else is ready or running, as the rule of 2026-12-02 says.
- **The studio's mod owns how a question is shown and held.** `D-2026-12-03.11` (crew) The
  studio reaches Claude's desktop app as a mod (3721), so the inbox of
  questions, how one is held and how it is answered are the mod's to
  shape, not the base harness's. `shuyi work` keeps the question as
  data; the base harness's own ways are only the fallback.

## 2026-12-03: the orchestrator and the studio's mod leave the engine, as Shuyi Crew and Shuyi Studio

Source: Nick, in a Claude Code session on 2026-12-03:

> "for our orchestrator, the studio UI / mod, etc they should probably be
> decoupled from the engine itself since they are probably totally
> separate initiatives that could be applied outside of a game engine
> context
>
> so I guess we can come up with imaginative names for them and make repo
> for the claude mod for UI and orchestrator thing etc.....
>
> [...] generate tickets to make it so and ensure its very low friction
> with our engine process so it doesnt slow everything down to a halt"

Offered three families of invented names, he answered:

> "dont think we have to be cute w it, imo, this type of software is
> easily reverse engineered and is worth $0 unless its cloud vended... so
> it will also be free like the engine, and thus can be tied by name to
> the engine. Shuyi _____."

Asked whether the orchestrator and the mod share one repository:

> "I guess for now it can be one new repo, but later would like to see
> them get their own repos since they don't need to be tightly coupled."

Asked who owns it and how it is licensed:

> "Ibasho corp org, with readme / IP assignment / license like Shuyi
> Engine (given to me the individual)
>
> MIT Apache"

Offered "Shuyi Work" (ADR-0187's planned crate `shuyi-work`) for the
orchestrator and "Shuyi Studio" for the mod, he answered of the first:

> "not a huge fan of this name"

and of the second:

> "this is ok... since it'll be owned by me the individual makes more
> sense than Ibasho probably"

Offered longer names (Shuyi Conductor, Shuyi Orchestrator, Shuyi
Foreman, Shuyi Loom): "some more short names since it's already by
Shuyi should be shortish". Offered Crew, Baton, Helm and Hive: "crew is
ok lets get few more candidates". Offered eighteen short names, he chose
**Shuyi Crew**.

**Rules:**

- **Shuyi Crew is the orchestrator:** `D-2026-12-03.12` (crew) the planner, the live state and
  claims, landing, `status` and the charter, context packs, the
  conductor and its loop, the messages between runs, and the evals of
  all of it (the studio's tickets of ADR-0187). It knows no game and no
  engine: it works for any git repository with tickets or work items,
  and reaches a project only through the commands that project offers.
  Its crates are `shuyi-crew` (the program, `shuyi-crew`) and
  `shuyi-crew-plan` (the pure planner); its repository is
  `ibasho-corp/shuyi-crew`.
- **Shuyi Studio is the mod:** `D-2026-12-03.13` (crew) the plugins and hooks that turn a
  harness (Claude's desktop app and Claude Code first, then Codex and
  Cursor) into the studio's one pane. It lives in `studio/` of Shuyi
  Crew's repository for now, under the plugin id `shuyi-studio`, and
  gets its own repository, `ibasho-corp/shuyi-studio`, when a ticket
  moves it there. The parked app (3718) keeps the name Shuyi Studio.
- **Their names carry Shuyi, not Ibasho:** `D-2026-12-03.14` (crew, names) they are Nick's, as the
  engine is, and short, since "Shuyi" already says whose they are.
- **Ownership and license are the engine's.** `D-2026-12-03.15` (crew, licenses) Both are Nick's
  personally, hosted in Ibasho Corp.'s organization for convenience
  only, which gives Ibasho Corp. no rights beyond the licenses' (as the
  decision of 2026-11-30 says of the engine). Both are MIT OR
  Apache-2.0, public, and free. Their READMEs say so as the engine's
  *Who owns it* does, and the name "Shuyi" stays outside the licenses.
- **The engine never waits on them.** `D-2026-12-03.16` (crew, process) No engine gate, CI job, git hook,
  tracked harness hook or required skill step runs Shuyi Crew or Shuyi
  Studio, the engine has no Cargo edge to them, and no engine ticket
  names one of their tickets in `blocked_by`. Shuyi Crew adapts to the
  commands and JSON the engine owns; when it needs an engine change, it
  asks for one here as a ticket, the way the game does. The engine's own
  ticket tools (`cargo xtask next-id`, the ticket lint, `tickets
  footprint`, `conflicts`, `doubt`, `check-merges`, the ADR index bot)
  stay in the engine and keep changing there. **Narrowed by:** D-2026-12-12.1.
- **What still holds:** `D-2026-12-03.17` (crew) the decisions of 2026-11-28 (the north star),
  2026-12-02 and 2026-12-03 on the studio carry into Shuyi Crew: Visions
  of Shuyi and the engine stay its first users, harnesses first at tier
  2, the app parked at tier 3, the four control levels and the floor,
  rule 1 per worker, hands-off mode, and a ticket that waits on the user
  blocking only what needs its answer. Superseded: the studio "is for
  games NOT the engine" (it is for any repository now, the engine and
  games first), and ADR-0187's placement of it inside the engine.
- **The tickets that make it so** `D-2026-12-03.18` (crew) are 3756 (the ADR, `AGENTS.md`, the
  roadmap, and the ticket lint's `crew#` and guard), 3757 (the
  repository, its seed and its first tickets) and 3758 (the studio's
  tickets leave the engine).

## 2026-12-08: Shuyi Engine, Crew and Studio are never monetized; the mod leads to an app if billing allows

Source: Nick, in a Claude Code session on 2026-12-08, after Claude
reviewed whether Shuyi Crew and Shuyi Studio raise the bar or add
little value (its answer: a ready queue over a ticket graph is
becoming common; a ticket that waits on the user blocking only what
needs it, the check that a constraint survived compaction, control
levels by kind of decision and golden replays as the conflict check
are not; and the long-horizon eval, 3717, is the only evidence of
which):

> "At the very least I don't want to monetize any part of Shuyi Engine,
> Crew, or Studio. I just want them to be helpful dev tools. And afaik,
> such a graph based tool doesn't exist at least for free. Claude Code
> Ultra would still not be able to do this natively without skills. And
> the mod is just a launching point for a native app imo - though this
> might change depending on how non-CC Claude tokens are billed. I know
> Hermes had some trouble with billing subscriptions."

What Claude checked on 2026-12-08, all from secondary sources (the
projects' READMEs and docs, GitHub issues, news reports; Anthropic's
own terms were not read):

- Free graph tools exist: Steve Yegge's Beads (`bd`), a git-backed issue
  tracker over a dependency graph whose `bd ready` lists the unblocked
  work, and his Gas Town, which runs 10 to 30 Claude Code agents over
  Beads; its reviews are mixed. Microsoft's Freehand (MIT, alpha), found
  by Nick on 2026-12-08, is a one-agent harness, not an orchestrator.
- Since early to mid 2026, a Claude subscription login is reported
  banned outside Claude Code and Claude.ai, and third-party tools that
  use one are reported billed as paid extra usage; Hermes Agent's users
  were.

Asked on 2026-12-11 whether to record this and amend the tickets it
touches, Nick answered: "go ahead".

**Rules:**

- **Nothing of Shuyi Engine, Shuyi Crew or Shuyi Studio is sold.** `D-2026-12-08.1` (money, crew) No
  paid edition, paid feature or paid hosted version of any of them:
  they are free dev tools, as the decision of 2026-12-03 (*the
  orchestrator and the studio's mod leave the engine*) already makes
  them MIT OR Apache-2.0, public and free. Anything else that touches
  money stays Nick's to decide (the `ask-nick` skill).
- **The mod is the starting point; a native app is the aim, if billing
  allows.** `D-2026-12-08.2` (crew, parking) Shuyi Studio stays a mod of the harness at tier 2 (3721),
  and the app stays parked at tier 3 (3718). When 3718 is unparked, its
  research first settles whether an app can run on the user's own
  subscription under the vendors' terms on the day; if it can't, the
  mod may be Shuyi Studio's final form, and Nick decides.
- **Shuyi Crew studies the free tools beside it:** `D-2026-12-08.3` (crew) Beads, Gas Town and
  Freehand (3766), in its own words, as 2925 did for others' skills.
  Its findings amend the Crew tickets Nick picks; no Crew ticket waits
  on it, since Nick set no order.
- **The long-horizon eval gains a third arm** `D-2026-12-08.4` (crew) (3717): the conductor with
  workers on the full reading list instead of 3706's context packs. It
  measures what a large up-front reading list costs on our own work;
  Freehand's finding, that a harness's own prompt and tools cost
  frontier models points and spend, is why the question is asked, and
  an arm that tests that finding itself is 3766's to propose.

## 2026-12-12: Shuyi Crew is required to develop the engine and the game, and optional to use the engine

Source: Nick, in a Claude Code session on 2026-12-12, after 3758 moved
the studio's tickets to Shuyi Crew and Claude had written crew#0006 as
Shuyi Crew pinning the engine:

> "ok I think u misunderstood me or smth cuz doesnt the engine need crew
> to be more efficient so then isnt the idea engine needs to pin crew"

Asked whether Shuyi Crew stays optional for the engine (pinned, never
required) or whether the engine requires it, which reverses part of the
decision of 2026-12-03:

> "it will be optional for game developers as a pass thru but I want to
> use crew for both game and engine development so as far as developing
> the engine - it is required, as far as using the engine - optional"

**Rules:**

- **Developing the engine requires Shuyi Crew** `D-2026-12-12.1` (crew, process), and so does developing
  Visions of Shuyi. The engine's own process (its gates, CI, git hooks,
  tracked harness hooks and the skills that work its tickets) may run
  Shuyi Crew, at a version the engine pins, as the game pins the
  engine. This replaces the decision of 2026-12-03's rule *the engine
  never waits on them* for the engine's development (3771).
- **Using the engine never requires it.** `D-2026-12-12.2` (crew, scope) Nothing a game gets from the
  engine (its crates, the `shuyi` command, the templates `shuyi new`
  writes, the skill pack in `skills/`, the MCP server) depends on Shuyi
  Crew. A game's developer may take it as a pass-through: offered, never
  needed, and a game without it works as before. **Narrowed by:** D-2026-12-20.3.
- **The engine pins a Shuyi Crew release** `D-2026-12-12.3` (crew, process), and a new release reaches it
  as a pin PR the engine's CI checks, never as Shuyi Crew's `main` (3772,
  crew#0006).

Asked later the same day whether the game pins Shuyi Crew too:

> "probably the game will just use the ver of shuyi crew the pinned
> engine distributes..? so why is game even needed to have a separate
> pinning ticket"

- **The game runs the Shuyi Crew its pinned engine pins** `D-2026-12-12.4` (crew, game), read from the
  engine's `shuyi-crew.rev` at the game's engine pin, and keeps no pin,
  watcher or ledger of its own. A Shuyi Crew change reaches the game
  when the game moves its engine pin. **Revised by:** D-2026-12-20.2.
- **What still holds** `D-2026-12-12.5` (crew) of the decision of 2026-12-03: Shuyi Crew and
  Shuyi Studio live in their own repository, know no engine (they reach
  it through commands it owns), keep their state apart from the
  engine's, and are written `crew#NNNN` here.

## 2026-12-12: the engine pins Shuyi Crew by revision until it ships versions

Source: Nick, in a Claude Code session on 2026-12-12, asking for ticket
3771 with one adjustment:

> "the pinned rev will turn to a classic version call out once shuyi crew
> is shipping versions rather than commits. So pinned rev bandaid for now
> and versions in cargo toml later"

**Rules:**

- **Now, a revision:** `D-2026-12-12.6` (crew, process) until Shuyi Crew publishes versions, the engine
  pins one of its commits (`shuyi-crew.rev`, 3772) and runs the program
  built from it, with no Cargo edge. It is a stopgap.
- **Later, a version in `Cargo.toml`:** `D-2026-12-12.7` (crew, process) once Shuyi Crew ships versions
  (its first release, crew#0005), the pin is a version requirement in
  the engine's development tools' `Cargo.toml`, as any dependency, and
  the revision pin goes (3775, ADR-0214 §3). What a game gets from the
  engine still never depends on Shuyi Crew.

## 2026-12-13: shuyi-ecs's name is held

Ticket 2107 makes the crate `shuyi-ecs` real (PR #907), and CI's
`check-publish --index` fails an engine crate whose name isn't on
crates.io. Claude checked crates.io's sparse index on 2026-12-13:
`shuyi-ecs` was free. Its scope is the ECS alone (2107, 2179, 2108, the
extras 2153 to 2156, and 2221's scenes build on it), and it overlaps no
crate: the default arena stays in `shuyi-core` (ADR-0189). Asked whether
to hold it now, as `shuyi-procgen`'s and `shuyi-server`'s were, with
holding it now recommended, Nick chose:

> "Hold it now (Recommended)"

**Rules:**

- **`shuyi-ecs` is held** `D-2026-12-13.1` (names) as an empty 0.0.0 placeholder like
  `shuyi-procgen` and `shuyi-server` (a library with no code, both
  license files, a README that points here), owned by `Zafnok`,
  published by Nick with a short-lived `publish-new` token for
  `shuyi-*`. 2107's PR merges after it.

## 2026-12-13: the tickets' model pairs move to the current models

Source: Nick, in a Claude Code session on 2026-12-13, asked whether the
pairs move to the current Claude models (`haiku-5.5`, `sonnet-5.5`,
`opus-5.5`, `fable-5.2`) and the open tickets' `model` lines are
rewritten (ticket 3949):

> "yes, and rewrite open tickets, also use the new OpenAI equivs I think
> they're on 6.2 and 6.3"

**Rules:**

- **The pairs name current models on both sides:** `D-2026-12-13.2` (process) the Claude halves
  are `haiku-5.5`, `sonnet-5.5`, `opus-5.5` and `fable-5.2`; the OpenAI
  halves move to OpenAI's current equivalents (Nick thinks the 6.2 and
  6.3 generations), checked against OpenAI's model list when 3949 is
  worked. **Revised by:** D-2026-12-21.1.
- **Open and parked tickets' `model` lines are rewritten** `D-2026-12-13.3` (process) to the new
  pairs in the same PR; done tickets keep theirs as history.

## 2026-12-14: the default sound waits for the game, sessions pick as before, and follow-ups join the release on their own

Source: Nick, in a Claude Code session on 2026-12-14, answering the
retro of PRs #838–#941. The retro found that the in-house sound, the
default since #852 (3084), can't build from crates.io while quad-snd is
in the graph (ADR-0203), and that 3079, which removes quad-snd, is
parked:

> "this is intentional until the game is proven working w the default
> sound..."

On closing 3559 (what sessions work on until the first release) as
answered by the decision of 2026-11-28 (*Nick picks the tickets*):

> "this sounds reasonable"

On its second question, whether the outside review's open tickets 3558
(a cap on Markdown table cells) and 3464 (a cap on the eval references'
lines) join the release (2873 and 2921 were already done):

> "dont really think these should be release blockers they arent very
> mvp feeling to me"

On which tickets join 2005's `blocked_by` (3913), after the retro found
that agents added 8 of the 9 tickets that joined it in the window
(3916, 3933–3938 and 3952):

> "id assume these are all filed as follow ups of the initial cohort
> then if thats the case its reasonable they would join release
> blockers and I see no issue"

> "I mean I guess we just say "only follow ups of the cohort already
> there can automatically join as blockers" otherwise its my (Nick's)
> decision..."

**Rules:**

- **The default sound stays unpublishable on purpose** `D-2026-12-14.1` (sound, releases, game) until the game
  is proven on it. 3079 stays parked; a retro or a ticket doesn't
  report the crates.io build of the default sound as a problem before
  then. **Revised by:** D-2026-12-21.2.
- **3559 is answered by the decision of 2026-11-28:** `D-2026-12-14.2` (process) sessions pick as
  before (its option C), and 3558 and 3464 stay `After MVP` (option C).
- **A follow-up joins the release on its own:** `D-2026-12-14.3` (releases, process) a ticket that is a
  split or a follow-up of a ticket already in 2005's `blocked_by` may
  join it without asking. Any other ticket joins only by Nick's
  decision. 3913 checks it.
- **3916 and 3934–3938 stay in the release** `D-2026-12-14.4` (releases) as follow-ups of 3906 and
  3933, which 2005 named. **Revised by:** D-2026-12-16.4.

## 2026-12-14: a one-week sprint toward agent-made games that look finished

Source: Nick, in a Claude Code session on 2026-12-14, after a Reddit
post showed OpenAI's Codex, left alone for 12 hours, making a
third-person 3D shooter by scripting Unreal Engine and Blender:

> "use about 10 agents and figure out a plan to drastically overhaul
> our offering in a streamlined path. Identify critical path tickets
> and any gaps and make or amend tickets to close the gaps. I want a
> solid one week sprint for us dedicated to closing our offering in on
> the state of the art."

> "we need to make our engine compelling quickly without delay"

Ten agents compared the post's bar with the repository and planned the
sprint (`docs/ROADMAP.md`, *The sprint of 2026-12-15*). Asked whether
the sprint goes before the first release, Nick picked both in
parallel. Asked whether it stays 2D, he picked including a 3D slice.
Asked about the overnight runs that measure it:

> "CC only for now, Codex potentially later, keep results private
> unless they are good enough to show off"

Asked whether generative models make the art, music and voices:

> "qwen3-tts is good enough for tts I already use it for visions of
> shuyi but the image / music models I don't think we should pursue,
> the demo used deterministic methods like Blender scripts, I don't see
> why we'd pursue generative here"

> "so imo, I think we can also lean on Blender a bit rn, I think it has
> its use in the industry, artists usually use Blender or Maya so no big
> deal to make that stuff fall outside our engine rn as long as we have
> compat, and for sprites we find some other deterministic method"

**Rules:**

- **A one-week sprint, 2026-12-15 to 2026-12-21,** `D-2026-12-14.5` (scope, features, examples) makes an
  unattended agent able to turn a one-line brief into a complete 2D
  action game that looks finished: real time on fixed point, a camera,
  collision, hits, shots, waves and a boss, a HUD, a game shell, a
  look, juice, tunes, voices, and a done bar and a contact sheet the
  agent checks itself against. Its tickets are in the roadmap's
  section; they stay tier 2.
- **The release goes on in parallel:** `D-2026-12-14.6` (releases) 2005 and its blockers are
  unchanged, and a lane keeps working them. 1.0 is still for turn-based
  and grid games (D-2026-12-01.6). 1120's camera may land on `main`
  before the release, with a `Breaking:` line, and the game's pin bump
  follows it.
- **A 3D slice joins the sprint:** `D-2026-12-14.7` (features, parking) 3101, 3102 and 3103, then 4101,
  which draws 3103's software raster in the window. 3104 and 3017 stay
  where they are.
- **Overnight runs use Claude Code only for now,** `D-2026-12-14.8` (process, examples) Codex maybe later,
  through the vendor's own CLI on Nick's machine. A run's log, score
  and game stay private unless Nick says a run is good enough to show.
- **Voices come from Qwen3-TTS;** `D-2026-12-14.9` (features, licenses) the engine pursues no image or
  music models. 2922 is parked. Voices come through an opt-in tool
  outside the engine (4006).
- **Blender is the outside modelling tool:** `D-2026-12-14.10` (features, licenses) the engine reads what it
  makes (glTF, 3102) and runs it as an outside program (4007), never
  linked and with no `bpy` script shipped, because Blender is GPL.
  Sprites come from deterministic methods: shape recipes (2299) and
  renders of models (4008).

## 2026-12-14: the agent eval runs Claude Code on Nick's subscription, by hand and before each release, and its numbers go on the site

Source: Nick, in the Claude Code session working 2525 (the scheduled
agent runs of the eval). The money question 2525 asked first ("how much
may it spend a month?") was already answered on 2026-11-28: "No token
budget questions: the evals run on Nick's subscription"
(`D-2026-11-28.41`). So the runs use a token of his Claude plan (`claude
setup-token`), not an API key. Two questions were left.

Asked whether the numbers (tasks, pass rate, minutes, cost, lines) get a
page on the website, the transcripts never published, he picked
"Numbers on the site".

Asked which agents run the eval, the first being Claude Code on his
subscription:

> "claude code now, codex later, but not on critical path"

The session first set the runs weekly, each task three times (up to
about nine agent-hours a week of his plan). Asked whether it would run
always and use up his plan, and whether a subscription is charged:

> "I want to make sure this doesn't run always since otherwise it will
> destroy my usage... also, does it even work on a subscription or will
> it charge me usage $$"

Told that a `setup-token` token runs on the subscription, not API
billing (Claude Code's docs), unless his account's extra usage is on,
and asked how often it should run, he answered:

> "manual and as a release gate (i.e. before we release mvp, before we
> release a major / minor ver bump)"

**Rules:**

- **Claude Code runs the eval, on Nick's subscription:** `D-2026-12-14.11` (benchmarks, money) its
  token, made with `claude setup-token`, is the `agent-eval`
  environment's only secret, and no API key is bought for it. The
  budget in `evals/budget.ron` caps the runs by Claude Code's own
  estimate of their cost, so they stay a small share of the plan.
- **The numbers go on the website:** `D-2026-12-14.12` (benchmarks, docs) a results page shows each task's
  pass rate, minutes, cost and lines by week (2884). The agents'
  transcripts and reports are never published. The overnight runs of
  the sprint (4005, 3992) are another matter: they stay private unless
  Nick says one is good enough to show (`D-2026-12-14.8`).
- **Codex follows, off the critical path:** `D-2026-12-14.13` (benchmarks) a second adapter, OpenAI's
  Codex CLI on Nick's ChatGPT plan (3986), comes after 2525 and blocks
  nothing.
- **By hand and before each release, never on a schedule:** `D-2026-12-14.14` (benchmarks, money, releases) the
  "Agent eval" workflow has no schedule: it runs when started by hand, and
  at the release commit before the MVP and before each minor or major
  release (`docs/releasing.md`, *Before a release*), each task three
  times. Its misses are filed as the smoke test's are, and the release
  waits for the breaks. **Narrowed by:** D-2026-12-24.5.

## 2026-12-15: CodeRabbit stays on its free plan, and reviews only the big changes

CodeRabbit's paid trial ended, leaving the free open-source plan: at
0 stars, a review starts only on request, one an hour. Nick said:

> "we're now rate limited on coderabbit bc we're officially off the
> advanced trial and on the OSS rate llimited option. So with that we
> need priorities on coderabbit reviews. Let's prio the big changes and
> less so the bug fixes."

Shown the paid plans, he answered:

> "note I would absolutely not use usage based pricing and instead the
> per seat pricing"

then, shown what a seat would take to run:

> "ok idk this sounds like too much effort and I cna see them rug
> pulling us to usage based so id rather look for an alternative or
> otherwise rm coderabbit altogehter."

Shown a Claude review in CI on his subscription, he chose none, then
took it back:

> "nah lets just go w/o a review agent then"

> "well there is one more consideration is that OSS is free"

Shown that the free plan's one review an hour covers about 25 reviews
a week, the count of PRs that add an ADR, he said:

> "ok, w a strict rule."

Shown that the rule picked this rule's own PR, which adds an ADR but no
code, he said:

> "so then, tighten the criteria"

**Rules:**

- **CodeRabbit stays, on its free plan.** `D-2026-12-15.1` (process, money) The trial is over (3585):
  it is kept, not removed and not paid for.
- **It reviews only the big changes, on request.** `D-2026-12-15.2` (process) A PR that adds an
  ADR and changes code gets one review, asked for once after its last
  push; no other PR gets one, a bug fix included (ADR-0233 holds the
  rule).
- **No usage-based pricing.** `D-2026-12-15.3` (money) A tool or service the project pays for
  is priced flat, per seat or per month; one that sells only by usage
  is not bought.

## 2026-12-16: no person reads or reviews the code, 0.1.0 ships soon and drops its process blockers, and genre coverage waits for Shuyi Crew and Shuyi Studio

Source: Nick, in a Claude Code session on 2026-12-16, answering an
outside review of the engine (a code read with no build), which found
the process outgrowing the product and advised "freeze the process
tickets, ship 0.1 with the grid kit it has, and put a person on
reviewing the ~30k-line core". Five agents checked it and filed
tickets in #1012.

On a person reading the core or reviewing code:

> "so some things I personally don't care about are humans reading
> shuyi core, or humans reviewing engine code"

On the process and the release:

> "I do agree our processes have outgrown our actual deliverable, which
> is not good... in theory the processes we've been working toward
> should enable more efficiency down the line but we need to figure out
> what that line is"

> "imo, we should get to a 0.1.0 mvp release asap and start building
> genre coverage. But this would probably happen once Shuyi Crew is more
> usable and maybe after Shuyi Studio..."

Asked when 0.1.0 ships against Shuyi Crew and Shuyi Studio:

> "yes 0.1.0 should come soon... before crew/studio being fully
> ready... genre coverage comes once crew/studio more usable"

> "but 0.1.0 can come out sooner than Shuyi Crew / Studio being fully
> ready"

> "genre coverage can come when they are fully ready"

Shown 2005's 15 open blockers that add nothing a game can do, and asked
whether the release drops them:

> "use your best judgment, which actually matter, or do none truly
> matter for a 0.1.0 release"

Asked whether only his word adds to the release from now on, and
whether sessions stop starting process tickets until it ships:

> "Neither"

The agent's judgment, which he asked for: none of the 15 matters to a
game at 0.1.0. A 0.x release may break (D-2026-12-01.1), and the rest
is this repository's machinery. The cookbook (2786, effort high) goes
too: the book, the tutorial and the skill pack already teach each task,
and it would hold the release for docs a game can do without.

**Rules:**

- **No person reads or reviews the code.** `D-2026-12-16.1` (process)
  No ticket plans a person's review or read of any crate, paid or
  volunteer; the gates stay the review (`AGENTS.md`, rule 6). 4216,
  filed to ask, is dropped unmerged.
- **0.1.0 ships soon, before Shuyi Crew and Shuyi Studio are ready.**
  `D-2026-12-16.2` (releases, scope) The first release waits for no
  Shuyi Crew or Shuyi Studio milestone.
- **Genre coverage waits for Shuyi Crew and Shuyi Studio.**
  `D-2026-12-16.3` (scope, features) New genre and direction work (the
  guides' planned directions, the genre packs, tier 2's kinds of game)
  starts once Shuyi Crew and Shuyi Studio are fully ready. Process
  investment is meant to pay off there: the line where it does is the
  point where they are ready. **Narrowed by:** D-2026-12-21.3,
  D-2026-12-21.4, D-2026-12-31.3, D-2026-12-31.7, D-2026-12-31.8.
- **The release drops 15 process blockers and the cookbook.**
  `D-2026-12-16.4` (releases) 2035, 2786, 3560, 3563, 3580, 3583, 3904,
  3907, 3916, 3934, 3935, 3936, 3937, 3938 and 3960 leave 2005's
  `blocked_by` and become `After MVP`, tier 2. They stay open. 2005
  waits for 2359, 2843, 2847, 3044, 3284, 3289, 3511, 3512, 3529, 3591
  and 3761, and for the done tickets it names.
- **Follow-ups still join on their own, and sessions pick as before.**
  `D-2026-12-16.5` (releases, process) D-2026-12-14.3 stands, and no
  pause on process work: 4215, filed to ask, is dropped unmerged, and
  3913 goes on as written for the tickets still open.

## 2026-12-16: the sprint's free movement, action kit and 3D slice pause

Source: Nick, in the same session, asked whether the sprint of
2026-12-15's free-movement and 3D tickets stop until Shuyi Crew and
Shuyi Studio are ready, under D-2026-12-16.3:

> "Yes, pause them"

**Rule:**

- **The sprint's genre lanes are parked.** `D-2026-12-16.6` (parking, scope)
  1119, 1120, 1122, 2124 and 3610 (free movement, the camera, collision
  and the top-down stage), 2185, 2186 and 2187 (hits, projectiles and
  waves, built on that movement), and 3101, 3102, 3103 and 4101 (the 3D
  slice) are parked until Nick unparks them once Shuyi Crew and Shuyi
  Studio are fully ready. The tickets that wait on 1119 (2104, 2123,
  1121) wait with it. The sprint's other lanes (the look, the game kit,
  the assets, the agent's loop and the release) go on. **Revised by:** D-2026-12-21.3, D-2026-12-21.4.

## 2026-12-16: Windows sound takes a buffer of about 32 ms, so the audio engine's early pulls never cut it

Source: ticket 3999. Its calibrations (CI runs 49726412012 and 49738004272)
found the in-house Windows output's rare 8 ms hole to be the audio engine
taking periods from the stream's buffer early, on one or two runners in
seventeen, while the thread and the mix were on time; only a buffer of about
32 ms, from 22, rides out three periods at once, and it makes every Windows
sound about 10 ms later, past the in-house latency limits the ticket kept.
Shown that, he asked:

> "which is least humanly perceptible? a sound 10ms delayed or the 8ms
> dropout?"

Told that a gap of a few milliseconds in held sound is heard as a tick, and a
steady delay of 10 ms is well under what is noticed, he asked:

> "and one more question before I make my determination - for rhythm games,
> which matters more? consider... Sound Voltex on 20 difficulty 10 lane speed,
> does latency matter more than dropouts in this special case?"

Told that a rhythm game's offset setting calibrates a steady latency away,
while the dropout leaves the music 8 ms late for the rest of the song, he chose
the 32 ms buffer.

**Rule:** `D-2026-12-16.7` (sound) The in-house Windows output asks for a
buffer of about 32 ms, enough for the audio engine to take three periods of
10 ms at once, rather than the system's least (about 22 ms). Every Windows
sound is that much later, still about a third of quad-snd's; the in-house
latency limits rise by what the change measures, and no further.

## 2026-12-19: the legal stance: the EU's Cyber Resilience Act, agent-written code, the starter code's license, the community files, the name and outside code

Source: Nick, in a Claude Code session on 2026-12-19, answering decision
ticket 3529's six questions. None of it is legal advice, and none of the
answers asks for a lawyer.

**1. The EU's Cyber Resilience Act (CRA).** Asked how the engine
describes itself under it (a non-commercial open-source project, a
"steward" once sponsors exist, or a lawyer first):

> "the engine will only ever be FOSS and maybe eventually have sponsors
> but otherwise it's not gonna charge money......"

Asked whether Visions of Shuyi gets a ticket for its own duties as a
paid game sold in the EU, he asked:

> "are u sure this is applicable to single player offline enabled
> games.... this seems like a huge pressure for indie devs sounds
> fucking annoying"

Told that it isn't settled: a Steam game with updates, cloud saves or
achievements very likely counts as a "product with digital elements"
even when it plays offline, and that the game ticket 0906's lawyer could
look at it. He answered:

> "im not getting a lawyer for this.......... so any assumptions about
> a lawyer are moot......... look if it's minimal we can add this stuff
> otherwise fuck it skip EU what the fuck? I need a lawyer and a SOC
> cyber team the hell? for an indie one man offline game? seriously?"

Told that for a one-person game it is minimal (self-assessment in the
default category, no outside body, no security team): a parts list the
engine's export writes, a contact for reports, fixes of known holes in
updates for a support period, a short self-declaration, and a report
only if a hole is actively exploited. The agent recorded the game
ticket below, and that the game skips EU sales if it proves more than
that.

**2. Agent-written code.** Asked whether he wants a written policy, he
answered:

> "explain what im deciding here more clearly....... bc like I said I
> want Shuyi Engine to be loose on purpose, very permissive license,
> FOSS, etc."

Told that the copyright question barely matters to a permissive engine
(code with no human author is at worst public domain, looser still),
that the real risk is an agent copying code under a stricter license
into the engine, and that the choice is a one-page policy with a check
against pasted license text, or the check alone:

> "very likely wont be any need for outside contributors"

That chose no option, so the agent recorded the default (the page and
the check), with the copyright line as it is.

**3. The starter code a new game gets.** Asked whether it is licensed
so a game owes nothing for it:

> "the notice is unnecessary, but probably can be included as an option
> in shuyi new or something "Do you want to include the engine notice
> (optional)?" and default to yes
>
> and I also want the engine splash screen to be optional too default
> to yes"

**4. The community files.** Asked whether a security policy, a code of
conduct and issue forms go up before the first release:

> "how much of this is really needed.....????? bruh we are in a post AI
> vibeslop world I just wanna release man stop overcomplicating this is
> FOSS!"

Asked who receives code-of-conduct reports, he chose GitHub's private
reporting; asked about the repository's topics:

> "all four but can we add later if we do 3d......"

The agent recorded that nothing more is needed than what he decided on
2026-11-01.

**5. The name.** Asked, with no lawyer and no fees, whether anything
more than the README's paragraph is wanted, he chose "A few lines on
outside modules".

**6. Outside code.** Asked what applies if pull requests ever open, he
chose "Decide then".

**Rules:**

- **The engine is a non-commercial open-source project under the CRA.**
  `D-2026-12-19.1` (security, licenses, money) It is free and open
  source, and never charges money; sponsors, if they come, don't change
  that. It takes on no duties of its own under the CRA, and still gives
  a game's maker what they need: 2846's parts list (SBOM), and its page
  `docs/cyber-resilience.md`, whose *The engine's own position* says
  this.
- **Visions of Shuyi does the CRA's minimal steps, with no lawyer.**
  `D-2026-12-19.2` (game, security, money) A game ticket (`game#0938`)
  lists them for 2027-12-11: the parts list from `shuyi export`, a
  contact for security reports, fixes of known holes for a support
  period, a self-assessed declaration, and a report only of a hole being
  exploited. If working it finds more than that (an outside assessment,
  paid help), it comes back to Nick, with not selling in the EU as an
  option.
- **No lawyer for any of this.** `D-2026-12-19.3` (money, licenses) No
  ticket plans or waits for a lawyer's opinion on the CRA, agent-written
  code or the name.
- **Agent-written code gets a one-page policy and a check.**
  `D-2026-12-19.4` (licenses, process) 2847 writes it as an ADR: Nick's
  decisions and plans are the human part, agent code is accepted when
  the gates pass, the license is MIT OR Apache-2.0, and code copied
  under another license is refused; CI fails license text pasted into a
  PR. `LICENSE-MIT`'s line stays `Copyright (c) 2026 Nick Wentz`.
- **The starter code owes nothing.** `D-2026-12-19.5` (licenses, tools)
  The templates and the skills a new game gets are `MIT-0 OR MIT OR
  Apache-2.0`; the engine's own crates keep MIT OR Apache-2.0 and their
  notices in `NOTICES.txt`. `shuyi new` asks "Do you want to include the
  engine notice? (optional)", default yes: yes writes the starter
  code's license file and names Shuyi Engine in the game's README; no
  writes neither. 2848 does it.
- **`shuyi new` asks whether a game shows the made-with card.**
  `D-2026-12-19.6` (features, tools) Default yes; no writes the call
  that turns the card off (3279). 2848 asks it.
- **The community files stay as decided on 2026-11-01.**
  `D-2026-12-19.7` (contributions, security, releases) Only a short
  `SECURITY.md`, with the first release (2005). No code of conduct and
  no issue forms before it; they stay with parked 1132.
- **The repository's topics are `rust`, `game-engine`, `gamedev` and
  `2d`.** `D-2026-12-19.8` (names) Nick's click on the main page; `3d`
  joins them once the engine does 3D.
- **The name stays unregistered, and the README says what outside
  modules may imply.** `D-2026-12-19.9` (names) A few lines in the
  README's *The name*: a `shuyi-*` module or crate by someone else says
  it is unofficial, and "made with" or "for Shuyi Engine" is welcome.
  No `TRADEMARKS.md`. 2887 writes it.
- **Who may send code is decided when outside pull requests are
  wanted.** `D-2026-12-19.10` (contributions) No DCO, CLA or relicensing
  promise is recorded now, and *Still open* (2026-10-14) keeps the
  question; 1132 asks it when it is unparked.

## 2026-12-20: Shuyi Crew and Shuyi Studio are a sidecar install the engine recommends, never one it hands on

Source: Nick, in a Claude Code session on 2026-12-20:

> "I think I said at some point I want Shuyi Crew / studio redistributed
> thru Shuyi Engine but I think this is the wrong approach, probably, it
> should be we just recommend it as a sidecar install, they shouldn't be
> tied together though, but on shuyi new or cargo install shuyi engine
> it should tell them to use Shuyi Crew / studio for best results"

What he meant by redistributed is the decision of 2026-12-12 (`D-2026-12-12.4`)
and `docs/crew-pins.md`'s promise that a project pinning the engine runs
the Shuyi Crew of the engine's `Cargo.lock`.

Asked how a game gets Shuyi Crew once the engine stops handing its pin
on (developing the engine still requires it, at the engine's own pin),
he chose "Sidecar, own pin": each project installs Shuyi Crew itself
and pins its own release, and Visions of Shuyi gets a ticket to pin its
own.

Told that `cargo install` can't print a message (Cargo has no
post-install step for a package) and asked where the recommendation
shows, he chose "Also shuyi doctor": `shuyi new`'s closing lines, the
install docs, and a line in `shuyi doctor` when Shuyi Crew isn't found,
a suggestion only, never a failure.

**Rules:**

- **Shuyi Crew and Shuyi Studio are a sidecar install.** `D-2026-12-20.1`
  (crew, scope) The engine never hands them on: no project reads its
  Shuyi Crew from the engine's pin or lock, and where the engine's pin
  is and its form stop being a promise to anyone. A project that wants
  Shuyi Crew installs it itself (`cargo install shuyi-crew`) and pins
  its own release. Developing the engine still requires Shuyi Crew at
  the engine's pin (`D-2026-12-12.1`, `D-2026-12-12.3`, `D-2026-12-12.6`
  and `D-2026-12-12.7` stand).
- **Visions of Shuyi pins its own Shuyi Crew.** `D-2026-12-20.2` (crew,
  game) A release of its own choosing, moved by its own PRs, not the one
  its engine pin brings (`game#1483` is re-scoped to say so).
- **The engine recommends them where a developer starts.**
  `D-2026-12-20.3` (crew, tools) `shuyi new`'s closing lines, an
  optional check of `shuyi doctor` (shown, never a failure), the last
  lines of the install script (`install.sh`, `install.ps1`), and the
  install sections of the README, the `shuyi` crate's page and the
  website say to use Shuyi Crew and Shuyi Studio for best results, and
  how to install them. Nothing a game gets needs them: a game without
  them works as before. 4062 does it.

## 2026-12-21: open tickets name Opus 5.6 or Sonnet 5.6

Source: Nick, in a Claude Code session on 2026-12-21, while it audited
the engine and its backlog:

> "a simple cleanup - every suggested model on open tickets old and new
> should read Opus 5.6 or Sonnet 5.6 from now on, no 5.5 anymore since
> there's new 5.6 models for these families."

**Rules:**

- **An open ticket names Opus 5.6 or Sonnet 5.6.** `D-2026-12-21.1`
  (process) The pairs are `opus-5.6 / gpt-6.2-sol` and
  `sonnet-5.6 / gpt-6.1-terra`; the OpenAI halves stay as they were. The
  few tickets that named Haiku move to Sonnet, and those that named Fable
  move to Opus. Done tickets keep theirs as history (`D-2026-12-13.3`).

## 2026-12-21: quad-snd goes before 0.1.0, real time starts after it, and one blind round is allowed

Source: Nick, in the same session, answering the questions of the audit
and retro of PRs #949 to #1109.

Asked whether the new sound is proven, so that the old sound library can
go before 0.1.0:

> "p much we can discard quad-snd imo tbh fr fr"

Asked what ends the pause on real-time games and 3D:

> "for real time we can start post 0.1.0 launch I think. For 3D it's
> still a ways out."

Asked whether nine comparison runs may use Nick's Claude plan, at up to an
hour each:

> "now? sure. As long as it's a one time thing. But when should it
> happen"

Asked whether Visions of Shuyi drops Intel Macs, as the engine did:

> "absolutely"

**Rules:**

- **quad-snd goes before 0.1.0.** `D-2026-12-21.2` (sound, releases, game)
  The new sound counts as proven. 3079 is unparked and joins 2005's
  `blocked_by`, and its own checks still decide whether the removal is
  safe to merge.
- **Real-time work starts once 0.1.0 is out.** `D-2026-12-21.3` (parking,
  scope) 1119, 1120, 1121, 1122, 2104, 2123, 2124, 2185, 2186, 2187, 3610
  and 4164 are unparked and wait for 2005, not for Shuyi Crew or Shuyi
  Studio. The genre packs still wait under D-2026-12-16.3.
- **3D stays parked.** `D-2026-12-21.4` (parking, scope) 3101, 3102, 3103
  and 4101 wait until Nick unparks them, with no date. **Narrowed by:**
  D-2026-12-31.6.
- **One blind round, once.** `D-2026-12-21.5` (benchmarks, money) 2935's
  nine runs may use Nick's Claude plan. They run right after 0.1.0 is out,
  so the one round measures what a stranger gets. Another round asks again.
  **Narrowed by:** D-2026-12-31.4.
- **Visions of Shuyi has no Intel Mac build.** `D-2026-12-21.6` (targets,
  game) It follows D-2026-11-29.4: Macs from the M1 on. game#0936 does it.

## 2026-12-21: delve waits for trails online, and the ECS waits for 0.2.0

Source: Nick, in the same session. Asked whether delve pauses until
trails, the small online game, is on a real server:

> "agree"

Asked whether the ECS stops after one small step, 2108:

> "defer ECS to a 0.2.0 release probably"

**Rules:**

- **Delve waits for trails online.** `D-2026-12-21.7` (examples,
  networking) 3601 to 3609 and the pieces made for delve (2631 to 2638,
  2741 to 2752, 2797 and 3272) start once trails runs on a real server
  (2618) and is played from its title screen (2790).
- **The ECS is for 0.2.0.** `D-2026-12-21.8` (features, releases) No work
  on `shuyi-ecs` starts before 0.1.0 is out: 2108, 2153 to 2156, 2168,
  2181, 2192, 2194, 2221, 2294 and 4256 wait for 2005. What is built
  already ships in 0.1.0 as it is, behind `shuyi`'s `ecs` feature, which
  is off by default.

## 2026-12-22: the sound speed checks stay on every pull request that changes sound

Source: Nick, in the session of 2026-12-22 that landed 3079, on 4222's Q5:
whether the sound gate's speed checks (delay, processor and memory use) may
run once a week on `main` instead of on every change, since they vary with
the machine and often fail a change that did nothing:

> "if we already filter to truly sound affecting changes I am ok with
> localized flakiness and would pref they run on every truly sound affecting
> PR"

**Rules:**

- **Speed is checked on every change to sound.** `D-2026-12-22.1` (sound,
  process) No check of the sound gate moves from pull requests to a weekly
  run. A speed check that now and then fails a change to sound that did
  nothing is accepted.
- **Only a change that can affect sound runs the gate.** `D-2026-12-22.2`
  (sound, process) The first rule rests on this: 3908 narrows what starts
  the gate, and 4222 waits for it.

## 2026-12-23: four bugs of the audit join 0.1.0, and online play ships with its server's bug named

Source: Nick, in the session of the audit of 2026-12-22 (#1125). Asked
"Should 3390, 4322, 2654, 4514 and 3857 join the 0.1.0 release list?":

> "sure"

On 2654, described to him as "a player who keeps leaving and rejoining can
make a server resend the whole round every step":

> "not 0.1.0"

`D-2026-11-28.50` then left `shuyi-net` unpublished, and `shuyi`'s `net`
feature needs it. Asked whether 0.1.0 ships it with a warning, or leaves
online play out, which means taking the feature out of `shuyi` before the
release and putting it back after:

> "would prefer this route only if it can be done in a non messy way... if
> its overly messy, we can note the bug and ship w 0.1.0"

"This route" was leaving online play out.

**Rules:**

- **Four bugs join the first release.** `D-2026-12-23.1` (releases) 3390 (a
  short-path game's web release waits for its files), 4322 (every script
  run ends), 4514 (`shuyi changes` works on a released engine) and 3857 (a
  key written twice is an error) join 2005's `blocked_by`.
- **2654 isn't for 0.1.0.** `D-2026-12-23.2` (releases, networking) 2005
  doesn't wait for it.
- **`shuyi-net` ships in 0.1.0 with that bug named.** `D-2026-12-23.3`
  (releases, networking) Leaving online play out is the messy way, so his
  second choice holds. The front door depends on the crate, so its `net`
  feature, its module and its test would go. Two examples reach online play
  through it, the publish check lets no engine crate stay behind, and the
  skill pack and the module catalog offer it. All of it would come back
  after the release. Until 2654 is done, the docs of `shuyi-net` and
  `shuyi-server` say what a client can do, and that a server isn't for the
  open internet.

## 2026-12-23: finished tickets run their CI side by side

Source: Nick, on a course of several tickets:

> "make this a standing rule idc about landing one at a time that part is
> fine-ish but the checks should at least be able to run in parallel"

**Rule:** `D-2026-12-23.4` (process, crew) Finished tickets of a course run
their CI side by side, one pull request each. Only the merge may go one at a
time. `shuyi-crew.ron` lands with `host_checks` (ticket 4740), and `cargo
xtask crew-pin --check` fails without it.

## 2026-12-24: a new game's lock file and the release's own text join 0.1.0

Source: Nick. Asked "Add 4055 and 4704 before the release?":

> "Yes, add both"

4055 makes a new game's first push carry its `Cargo.lock`, so its first CI
run is green. 4704 makes a GitHub Release open with what it is and how to
install it, lists no ticket titles in the first one, and keeps the monthly
News posts' addresses.

**Rule:** `D-2026-12-24.1` (releases) 4055 and 4704 join the first release:
both are in 2005's `blocked_by`.

## 2026-12-24: the heap counter's fix joins 0.1.0

Source: Nick, of ticket 4592, asked for by the game Tarrowby Idle:

> "We can add 4592's fix to 0.1.0 since our idle game needs it for a cpu fix"

**Rule:** `D-2026-12-24.2` (releases) 4592 joins the first release: it is in
2005's `blocked_by`.

## 2026-12-24: no page names the game until it is out, and 0.1 runs in real time too

Source: Nick, reading a draft of the introduction to 0.1.0:

> "dont mention my game at all bc we wanna keep it low profile til it
> releases..... so probably update readme and stuff real quick"

And on its sentence "0.1 is for turn-based and grid games drawn as pixel
art":

> "no..? we have multiple real time game demos already running"

**Rules:**

- **No page a reader of the engine sees names the game until it is out.**
  `D-2026-12-24.3` (game, docs) That is the README, the website with its
  changelog and change feed, a Release's text, the guides, the examples, the
  roadmap and what a published crate carries. `cargo xtask check-docs` and
  `cargo xtask changelog` fail one that does (4725). The engine's own
  process and history (tickets, ADRs, this file) keep their words.
- **0.1 is for pixel-art games on a grid, turn-based or in real time.**
  `D-2026-12-24.4` (releases, scope) Snake and Trails run in real time.
  Free movement off the grid, scrolling and cameras, and smooth, non-pixel
  2D come later, and the pages say so.

## 2026-12-24: 0.1.0 goes out on the eval already run, without the smoke test

Source: Nick, told which AI tests were left for release day: the release
smoke test, then the agent eval with each of three games three times, over
3 hours on Nick's Claude plan:

> "feels like overkill lets just use the runs we just did?"

On keeping the smoke test:

> "what AI runs did we just do? I thought they were already fresh tries"

Asked "Skip the newcomer test, and I check the install steps myself?" (the
newcomer test is the release smoke test, and "I" is the session):

> "Yes, skip it"

Both rules are for 0.1.0 only. Later releases keep steps 3 and 4 of
[`releasing.md`](releasing.md), *Before a release*, as written.

**Rules:**

- **The eval isn't run again at 0.1.0's release commit.** `D-2026-12-24.5`
  (releases, benchmarks, money) [Run
  51707737266](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51707737266)
  on `main` at `851831563` stands in for it: box-pushing, snake and
  tic-tac-toe, one run each, all passed.
- **0.1.0 skips the release smoke test.** `D-2026-12-24.6` (releases, tools)
  Instead, a session follows the website's install steps on Windows before
  the publish.

## 2026-12-24: two faults a game met go in 0.1.1

Source: Nick, in a session of a game on the engine that had moved its pin.
Asked of the two faults it met "Do you want me to file those two as engine
tickets before 0.1.0?":

> "0.1.1"

**Rule:** `D-2026-12-24.7` (releases) 4593 (`check` and `verify` fail on
every data file the engine refuses) and 3052 (the web page shows how far
the program has come) are for 0.1.1, the first release after 0.1.0. They
come after 2005 and are not in its `blocked_by`.

## 2026-12-25: 0.1.0 is out, and what a later release's number says

Source: Nick, at the sign-off of the first release (2005). Told that fixes
go to the latest release only, and asked "Push the v0.1.0 tag now?":

> "Yes, push it"

On how often the engine releases, and what each release's number means:

> "we're doing semver... pre-1.0, a minor bump is breaking or new feature,
> and patch is a collection of bugfixes"

> "so it will be when we have a reason"

And, on who picks that moment:

> "I didn't say we pull the trigger as soon as we add a feature to make a
> release. It's really down to me to pick a good time to make a release."

ADR-0254 §2 lets a new feature go out in a patch. 4726 changes it, the
release's runbook and the tools to this rule.

**Rules:**

- **0.1.0 is published, on his go.** `D-2026-12-25.1` (releases) Fixes go
  to the latest release only.
- **Nick picks when the engine releases.** `D-2026-12-25.2` (releases)
  There is no fixed rhythm, and nothing that lands on `main`, a new
  feature included, starts a release or makes one due.
- **Before 1.0, a breaking change or a new feature makes a minor release.**
  `D-2026-12-25.3` (releases) A patch holds bug fixes alone. The rule picks
  the number once Nick has decided to release, never the moment.
  **Narrowed by:** D-2026-12-26.2.

## 2026-12-26: 3052 counts as a fix, so the next release is 0.1.1

Source: Nick, at the start of the work on 0.1.1. 3052 (the web page shows
how far the program has come) is a `type: feature` ticket that Nick had put
in 0.1.1 (`D-2026-12-24.7`), and by `D-2026-12-25.3` a new feature makes a
minor release. Asked "Should 3052 count as a fix, so the release stays
0.1.1?":

> "chill out these are general rules........ I will count it as a fix,
> 0.1.1, as long as it doesn't break backward compatibility"

**Rules:**

- **The next release is 0.1.1, with 3052 counted as a fix.**
  `D-2026-12-26.1` (releases) The condition: it doesn't break backward
  compatibility. The ticket that cuts 0.1.1 checks that before the tag.
- **What a release's number says is a general rule.** `D-2026-12-26.2`
  (releases) Nick can set it aside for a release, as here for a new feature
  in a patch.

What follows for the tools is the session's reading, not Nick's words: the
check at the tag warns about a new feature in a patch and names its ticket,
and it still refuses a patch that holds a break. 4726 builds it so.

## 2026-12-27: the online play fix joins 0.1.1

Source: Nick, told that 0.1.1's introduction still warns of the online play
bug (2654):

> "wait why, fix it"

`D-2026-12-23.2` kept 2654 out of 0.1.0, and 0.1.0 shipped with the bug
named.

**Rule:** `D-2026-12-27.1` (releases, networking) 2654 is in 0.1.1, and the
release (4727) waits for it. `D-2026-12-26.1`'s condition holds for it: a
game made on 0.1.0 still works with no edit.

## 2026-12-28: every pull request is watched by Shuyi Crew

Source: Nick, on the watch of pull requests, beside the rule of 2026-12-23
that finished tickets run their CI side by side:

> "Update your project settings to enforce the crew watcher and in crew
> 0.4.0 it will be default on."

**Rule:** `D-2026-12-28.1` (process, crew) Every pull request of the engine's
is watched by Shuyi Crew's watcher: `shuyi-crew.ron` names `pr_state` and
`pr_wait`, by which it hears each change, and `pr_ready`, whose answer alone
calls one ready (ticket 4740). `cargo xtask crew-pin --check` fails without
any of them. Shuyi Crew turning its watcher on by default is planned for its
0.4.0, which isn't released; the engine's profile doesn't wait for it.
**Revised by:** D-2027-01-01.1.

## 2026-12-30: the Playdate ships after the releases lined up so far

Source: Nick, in a session that was working several tickets, some of them
for the Playdate:

> "deprioritize playdate work."

> "unless requested by a game, I want playdate to ship later than the
> releases we have lined up so far. and even requested by a game, I want
> that to be questioned."

**Rules:**

- **The Playdate ships later than the releases lined up so far, unless a
  game requests it.** `D-2026-12-30.4` (targets, releases)
- **A game's request for Playdate work is questioned too.**
  `D-2026-12-30.5` (targets, game)

What follows is the session's reading, not Nick's words. The releases lined
up on this day are 0.2.0 (the ECS, `D-2026-12-21.8`, and translation) and
0.3.0 (phones), as the next part says; the roadmap named no other. The open
Playdate and one-bit tickets that no game asked for moved to the milestone
`Engine: Playdate`. Those a game asked for stay where they were until Nick
has looked at each.

## 2026-12-30: translation is in 0.2.0, and phones are in 0.3.0

Source: Nick, asking whether PR #1186 (translation: 4598, 4599 and 4641) and
PR #1196 (phones: 4817 to 4823) were ready:

> "Are … and … ok to merge I want to add translation to 0.2.0 release and
> phone to 0.3.0"

**Rules:**

- **Translation is in 0.2.0.** `D-2026-12-30.6` (features, releases)
- **Phones are in 0.3.0.** `D-2026-12-30.7` (targets, releases)

Both pull requests hold tickets only, and both are merged. The phone tickets
titled `Parked:` keep that title until Nick unparks them.

## 2026-12-30: the new renderer is in 0.3.0

Source: Nick, asking about a Vulkan and/or DX12 backend instead of OpenGL:

> "I don't want u to do this just yet but I wondered how many tickets / how
> much time..."

The session's answer: the nine written tickets of
[ADR-0136](adr/0136-replacing-macroquad-winit-wgpu-and-wasm-bindgen.md)
(3325 to 3333: `shuyi-gpu` over wgpu, winit, the web build on
`wasm-bindgen`, macroquad removed), after 0.2.0 as the main piece of a later
release. Nick:

> "agree, we can make it a part of 0.3.0 or 0.4.0 depending on which gets
> the phone support"

The session said that phones (0.3.0, `D-2026-12-30.7`) wrap the web build,
which the renderer replaces: either phones first and tested again later, or
the renderer first and phones tested once. Nick:

> "I guess I only want to test phones once so we can do renderer in 0.3.0."

**Rule:**

- **The new renderer, Vulkan and DX12 through wgpu, is in 0.3.0.**
  `D-2026-12-30.8` (platform, releases) Phones stay in 0.3.0.
  **Revised by:** D-2027-01-02.1.

What follows is the session's reading of Nick's reason, not their words: the
renderer comes before the phone work, so that phones are tested once. 4817
waits for 3332, after which the new web build is the default one. The tickets
titled `Parked:` keep that title until Nick unparks them.

## 2026-12-31: black and white art is finished in 0.2.0, and the games' other Playdate requests wait

Source: Nick, asked under `D-2026-12-30.5` whether to finish 2245 (black and
white art baked from color pictures), and move the six other open Playdate
requests of the games to after 0.3.0. Nick first asked:

> "how nearly done is it? how many tickets?"

and, once told:

> "fine finish the one ticket"

**Rules:**

- **2245 is finished, in 0.2.0.** `D-2026-12-31.1` (targets, releases)
- **The games' six other open Playdate requests ship after 0.3.0.**
  `D-2026-12-31.2` (targets, game, releases) They are 3078, 3091, 3290, 4646,
  4807 and 4816.

Nick's answer names only the one ticket. That the six others wait is the
session's reading of it, from the question it answered.

## 2026-12-31: the large number for idle games is unparked, for 0.2.0

Source: Nick, asked whether to unpark 2798 (a large-number type and an idle
example) for 0.2.0, which the session recommended because 3614, the idle
template a game asked for, needs it:

> "yes"

**Rule:** `D-2026-12-31.3` (parking, releases) 2798 is unparked and is in
0.2.0. The other genre work still waits, as `D-2026-12-16.3` says.

## 2026-12-31: what an outside review found goes in 0.3.0 and 0.4.0

Source: Nick, with an outside review of the engine they had asked for:

> "I asked Claude in an incognito session for constructive criticism of Shuyi Engine and it came up with the following, which I want made into new or amended tickets, and added to 0.3.0 or 0.4.0 near the back of the priority list"

and on what to act on:

> "focus the action on things in our control"

> "I think the main actionable points of feedback are expanding into more genres and adding 3D which we're adding a couple genres per release but probably need to be more aggressive"

The session proposed a split. At the back of 0.3.0: free movement, collision
and the camera; turned sprites and Aseprite, Tiled and LDtk files; the blind
test against Bevy; then a smaller set of agent tools, getting agents to use
them, a faster first check and an updated comparison. In 0.4.0: particles,
2D lights, custom shaders, full physics, rollback and matchmaking. Nick:

> "im fine with this too"

**Rules:**

- **The review's points that are in our control are tickets, at the back of
  0.3.0 and in 0.4.0.** `D-2026-12-31.4` (scope, releases, tools,
  benchmarks) They follow the split above, after what 0.3.0 already holds.
  The one blind round (2935) runs after 0.3.0's engine work.
- **More kinds of game in each release, and 3D sooner.** `D-2026-12-31.5`
  (scope, features, releases)

What follows is the session's reading, not Nick's words. 0.3.0 gets the
brick-breaker (2738), the platformer (1127), the match-3 (2736) and the card
battle (2737); 0.4.0 gets 3D first, then the roguelike (2735), the racer
(2795) and the tower defense (2796). Placing them doesn't start them: but for
those the next parts name, `D-2026-12-16.3` still holds them until Nick says
yes.

## 2026-12-31: a first 3D demo by 0.4.0, and a side-view game as 0.3.0's demo

Source: Nick, on what the next two releases show:

> "but basically by 0.4.0 we should have a first demo 3D game on our examples page, for 0.3.0 need to think what we wanna demo, some advanced 2D game I guess, more advanced than even Delve"

> "visual novel need not wait til 0.4.0"

The session described a small, original side-view exploration game: one cave
of about 12 rooms, three abilities that open new paths, a few kinds of foe
and a boss, a map and saves, 20 to 30 minutes long, a sample and not a
product, with touch controls on phones. It asked: "Should the 0.3.0 demo be
the side-view exploration game, with 2D lights and particles moved up from
0.4.0 for it?" Nick:

> "Yes, side-view game"

**Rules:**

- **By 0.4.0 a first 3D demo game is on the website's Examples page.**
  `D-2026-12-31.6` (examples, features, parking, releases)
- **The visual novel is in 0.3.0.** `D-2026-12-31.7` (features, parking,
  releases) **Revised by:** D-2027-01-02.1.
- **0.3.0's demo is a small side-view exploration game, and 2D lights and
  particles are in 0.3.0 for it.** `D-2026-12-31.8` (examples, features,
  parking, releases)

What follows is the session's reading, not Nick's words. The first rule
unparks the 3D tickets that one game needs, and no others: 3101, 3102 and
3103, with 3104, 3105, 3106 and 3108 and the game itself, 3169. 4101 and the
rest of 3D stay as they were. The second lifts `D-2026-12-16.3` for the
visual novel alone (2721 to 2726, 3874 and 4335). The third lifts it for the
side-view direction (3618 and 1127), and unparks touch controls (2407), whose
question on phones' browsers Nick still has to answer; the demo is 3619 to
3627.

## 2027-01-01: Shuyi Crew's own reading watches every pull request

Source: Nick, as ticket 4746 records it, not in his words: on 2026-12-31, to
keep the profile's two commands that watched the pull requests until Shuyi
Crew 0.4.1 was out; on 2027-01-01, that it is.

**Rule:** `D-2027-01-01.1` (process, crew) Every pull request of the engine's
stays watched, by Shuyi Crew's own reading of GitHub, which needs no command
of the engine's. `cargo xtask crew-pin --check` fails a `shuyi-crew.ron` that
doesn't land by pull request, or that puts a command in place of that reading.

What follows is the session's reading, not Nick's words. Whether a pull
request can be merged is still the engine's `land.pr_ready` to say: Shuyi
Crew 0.4.1's own verdict reads no review thread, needs no `ci-result`, and
waits without end where GitHub keeps a test merge on an older `main`.

## 2027-01-01: 0.3.0 gives an agent an environment that helps it build a game

Source: Nick, in chat, after watching a one-prompt three.js game being made
([`research/first-hour.md`](research/first-hour.md)): "3D and massive online
can wait to 0.4.0 as planned the main thing I want to capture is what I said
at start, to ensure we're providing an environment actually conducive to
building games and not slowing down".

**Rule:** `D-2027-01-01.2` (releases, scope, tools) 0.3.0 makes the engine an
environment that helps an agent build a game and doesn't slow it down against
one prompt for a bare web page. 3D and online play for crowds stay in 0.4.0.

What follows is the session's reading, not Nick's words. The tickets, their
order and their numbers to reach are in [`ROADMAP.md`](ROADMAP.md), *What
0.3.0 and 0.4.0 hold*, and 2935 measures whether it worked. Five of them ask
Nick something first, each in its own *Nick input* or in its first section.

## 2027-01-02: what 0.3.0 holds, feature by feature

Source: Nick, in chat, going through a list of 33 features with a proposed
release for each: of the renderer, "I really want renderer to be a 0.3.0
thing"; of the phone apps, the visual novel, three held kinds of game, most
tool tickets and three small ones, "all ok" to 0.4.0. Nick agreed to the rows
not named.

**Rule:** `D-2027-01-02.1` (releases, scope) 0.3.0 holds the first hour of a
game made with an agent, the renderer, moving games with the mouse, online
rooms for up to eight in a new game, touch controls in phones' browsers and
the side-view demo. Phone apps, the visual novel, 3D, rooms for more than
eight and most tool tickets come in 0.4.0. Physics, rollback, lobbies,
leaderboards and matchmaking come after 0.4.0.

What follows is the session's reading, not Nick's words. This revises
D-2026-12-30.8 for the phone apps and D-2026-12-31.7 for the visual novel. Publishing and links run on the developer's own computer and accounts,
so they cost Nick nothing. The order is in [`ROADMAP.md`](ROADMAP.md).

## 2027-01-02: Steam in 0.3.0, and phones' browsers

Source: Nick, in chat, on the same list: "steam probably joins 0.3.0"; and no
objection to touch controls in phones' browsers in 0.3.0.

**Rule:** `D-2027-01-02.2` (releases, platforms) Steam's achievements, stats
and cloud saves (3036, 3037) and a release that publishes to Steam (3321) are
planned for 0.3.0. A phone's browser is a way to play a web build (2407).

What follows is the session's reading, not Nick's words. These answer
questions 2 and 3 of 3527. Nick said "probably": if 0.3.0 grows too long,
Steam is the first part to ask about again.
