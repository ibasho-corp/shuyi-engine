# Roadmap

Plan B, as Nick chose it on 2026-10-14 ([`decisions.md`](decisions.md)):

1. carve the engine out of the game;
2. bring it to parity with the game (the MVP) and publish it with its AI
   tooling;
3. build the rest when the game, or a clear audience, needs it.

Nothing here is ever put in front of the game's Chapter 1 work.

## Phase 0: this repository (done 2026-10-14)

Plans, tickets, skills, licenses and the README (ticket 2001). No code.

## Phase 1: the carve, in the game repository

The game's tickets, worked in its own repository after
Nick's Chapter 1 playtest (game ticket 0804):

- **1102**: the `engine/` folder and a gate that keeps game code out of
  it. This one can run before 0804, because it conflicts with no open
  work.
- **1103–1117**: generic parts of the game move into `shuyi-*` crates, one
  layer at a time, with no change in behavior:
  - asset types;
  - input actions as an open set;
  - the frame;
  - screens and `Ctx<G>`;
  - the platform shell;
  - the test harness;
  - generic screens;
  - cinematics;
  - the tactics kit;
  - the tools.
- **1118**: a small example game made from engine crates alone.
- **1131**: the `engine/` folder moves here with its history. The game
  then depends on this repository by a pinned revision. Done 2026-10-19,
  with this repository's code gates in CI and Pages for the examples
  ([`carve.md`](carve.md)).

## Phase 2: the MVP, parity with the game

The engine does everything the game needs today, from this repository,
and agents can drive it. On 2026-10-20 Nick added protections for the
code to the MVP, before the first release (the second comparison, in
phase 3 below): 2010–2013, 2015–2017, 2509, 2511, 2513, 2808, 3039
(with 3066, split from it) and 3040. On 2026-10-26 he dropped 2014 (the game built against each
engine PR): the game's pin moves find its breaks
([`decisions.md`](decisions.md)).
On 2026-10-21 he asked for the docs to start early, so that our own
sessions search less: the docs map (2810) comes first, and the MCP
server (1133), the skill pack (1134), the book (2802) and the guides
(2004) write into it. On 2026-10-24 he put perf traces agents can read
in the MVP (3063, 2553, 3064, 3065, 2554 and 2555), and the live link
(2521) with them, so an agent reads a running build's trace too
([`decisions.md`](decisions.md)). On 2026-11-01 he parked governance
(2016) and the community files (1132), and 2005 keeps `main`'s required
checks, private vulnerability reporting and a short `SECURITY.md`
([`decisions.md`](decisions.md)). On 2026-11-03 he folded the tutorial
into the book, read at the reader's level, and put all of it but the
version view before going public, with the playground's chain (3069,
2814, 2820) and the exercises ([`decisions.md`](decisions.md)). On
2026-11-05 he made the first release (2005) the public launch: it comes
after every other ticket of this phase but the blog (2805) and sponsors
(2806), and after the breaks already planned (2544, 2391, 2388 and
2389), which joined the phase ([`decisions.md`](decisions.md)). On
2026-11-14 he asked for no run of breaking versions after the MVP: an
audit of every open ticket put the types that can grow (2082–2086), pad
events with their pad (2412), outside crates' types (2087), the
contract's version (2088), the assets' lifetimes (2906, 2919, 2262) and the breaks
no attribute softens (2347, 2348, 3218, 2405, 2409, 2133, 2136, 2239, 3041,
3044) in the phase, before the release ([`decisions.md`](decisions.md)).
On 2026-11-17 a retro of PRs #379–#484 added the rest of that decision's
work, which the audit missed. It also added two more tickets. The
rest of that decision's work:
- the types that grow but were missed (2095);
- a check that classifies every new public type (2096);
- constructors that can't take their arguments swapped (3503, and 3537
  and 3539 for the ones it left);
- public API with no second user, hidden before it freezes (2098).

The two more:
- 3406 and 3407, because a public game's release must not publish its
  private files;
- 2090 joined 2005's `blocked_by` as an MVP ticket.

On 2026-11-25 Nick put 3510 in the phase (the publish list from the
workspace, exact pins between the crates, and a runbook for a publish
that stops part way), which the release's workflow runs on
([`decisions.md`](decisions.md)).

On 2026-11-28 Nick put the release's guards in the phase (3528's
answers: 3442, 3459, 3511, 3512, 3518, 3520, 2020, 2035, 2847, 2842,
2843, 2786 and 3551), and dropped `main`'s required checks: a release
checks its own commit's CI instead (3551). The same day a retro of PRs
#489–#680 added five tickets: the growable types still exhaustive and
the constructors the check can't read (3556), the level solver's
dedupe and the template's check (2161), the files CI's path filter
misses (3560), the list of what is left, written from the tickets
(2099, moved up from phase 3), and decision 3529, which 2847 waits for
([`decisions.md`](decisions.md)).

These tickets, in order:

| Ticket | What |
| ------ | ---- |
| 2810 (done) | The docs map: one home for each kind of fact, by who reads it, a `document` skill, and `check-docs` |
| 2002 (done) | This repository's gates: the ticket lint, typos and links, in the CI 1131 started with the code gates |
| 2007 (done) | Coverage and SonarCloud in CI, and the Sonar debt queue as batched GitHub issues, copied from the game |
| 2017 (done) | The backlog and the docs kept true as tickets land: a lint warning on clauses about done tickets, `contract.md` tested |
| 2022 (done) | The Markdown a test reads counts as code in CI, and `run-gates` runs the templates job |
| 2023 (done) | The ticket lint reads every way a ticket waits on another, and the docs too; a done ticket has no unchecked box |
| 2027 (done) | No handoff on one side only: the backlog audited, the rule in `write-ticket` and `work-ticket`, and a ticket-lint error on a one-way clause |
| 2011 (done) | Dependabot for the crates and the pinned actions, a weekly security workflow, a Dependabot PR as its own ticket |
| 2012 (done) | The pinned Rust in step: `cargo xtask check-toolchain`, a reminder of a new stable, a `bump-rust` skill |
| 2010 (done) | Every PR shows its public API change: `cargo-semver-checks` against the base, and a `Breaking:` line when it breaks |
| 2040 (done) | Close the API gate's crate-coverage gap: every shipped engine crate, including the Playdate backend and heap counter |
| 2041 (done) | The API listing sees what the semver check sees, in every crate: one feature choice per crate |
| 2042 (done) | The sound gate's browser latency limit calibrated against more runs, so a noisy machine doesn't fail a pull request |
| 2043 (done) | Mutation-test `shuyi-sound`'s adapters, which a run on one package doesn't build |
| 2013 (done) | Public types that can grow without breaking a game: `#[non_exhaustive]` and constructors |
| 2015 (done) | `check-layers` over cargo metadata, a float ban in `shuyi-core`, and a new game's rules crate kept pure |
| 2201 (done) | Formats are plugins: the registry (ADR-0007) |
| 1129 (done) | The tool contract: `shuyi new`, `check`, `run`, `scene`, `replay`, `bots`, `import`, `doctor` |
| 2509 (done) | Problem codes: a code and a help line on every error the contract gives, `shuyi explain`, an exit code for "fix the setup" |
| 2530 (done) | Problem codes for the validators: unknown names, duplicates and values out of range in the keymap, the language packs and the maps |
| 2576 (done) | A misspelled action in a language file fails `shuyi check`, rather than showing its braces to the player |
| 3040 (done) | One log for the engine and the game, kept by `App` and carried in the contract's answers |
| 2513 (done) | Zero setup on Linux: `shuyi doctor` checks the system libraries, a setup script, a dev container |
| 2511 (done) | The short path: engine defaults for every `GameData` part, a prelude, `run_game`, and a minimal template |
| 1133 (done) | An MCP server over the contract |
| 2531 (done) | The dev containers register the MCP server after the setup script |
| 2535 (done) | The MCP server is built before an agent connects, and says when the engine moved under it |
| 2545 (done) | A running MCP server never blocks the next build: it moves its own program aside on Windows, and a cold build has time to finish |
| 2546 (done) | The MCP server follows the session's checkout: it reads the client's roots and hands each project to that project's own server |
| 2561 (done) | Moving a running server's program aside never leaves its path empty, so the CLI's tests don't flake in parallel |
| 2564 (done) | The move-aside tests fail on Windows under load: find whether the program's path is ever empty, and make them hold |
| 2574 (done) | A replaced name can read as missing on Windows: settle the move-aside promise and its test, which still fails under load |
| 1134 (done) | The engine's skill pack (Agent Skills) |
| 3063 (done) | Frame times and spans as data: the platform's clock, spans a game marks, and `App`'s record of each frame, in debug builds |
| 2553 (done) | Perf traces agents read: `shuyi run --perf`, an MCP `perf` tool read from a number, and a running build's trace file, as JSON lines |
| 3064 (done) | The heap counter: a counting allocator in every debug build of a game and its tool program, and heap counts in each frame's record |
| 3065 (done) | Memory tags: live bytes by the frame's phase, the game's spans and each asset kind's decode |
| 2554 (done) | Heap snapshots agents read: live bytes by tag at a frame, and a diff between two, in the trace |
| 2563 (done) | Worked examples call the MCP session tools: an `Mcp` step in the script runner, and `shuyi-perf`'s example takes a heap snapshot and a diff |
| 2521 (done) | The live link: `shuyi attach` and MCP reading a running windowed build |
| 2560 (done) | MCP's session attached to a running build over the live link |
| 2555 (done) | Perf over the live link: a running build's frames read from a number, and `shuyi attach --perf-follow` streaming them to a file |
| 3039 (done) | Web builds carry the notices they owe: a `NOTICES.txt` with the crates, the vendored scripts and the fonts |
| 3080 (done) | Web export uses clean staging and rejects stale files before packaging a public build |
| 3085 (done) | Exports refuse the live link through resolved defaults, aliases and dependency features, before a build |
| 3066 (done) | The web build's vendored scripts point at their notices: a header line in `dist`, and a `rel="license"` link on the page |
| 2398 (done) | Stop music with a fade chosen per request, preserving the default stop (game#1087 adopts it afterward) |
| 2801 (done) | The website: a Zola site on Pages with Home, Learn, News, Examples, Community and Sponsor |
| 2802 (done) | The book: a quick start, a chapter per concept whose code CI compiles, and the API docs |
| 2777 (done) | New games build for the web as they are: a `web` part, a `build.rs` and the wasm target in the templates, so the quick start ends in the browser |
| 2803 (done) | The tutorial: a box-pushing puzzle built in ten steps, each tested and playable |
| 2818 (done) | The tutorial taught from nothing: for a reader new to programming, with before-and-after pictures of real edits |
| 2817 (done) | Finish the tutorial's browser-play acceptance: exercise all ten steps from their page links, with per-step evidence |
| 2819 (done) | The book taught from nothing: each chapter for the tutorial's reader, with its words explained and its pictures |
| 2822 (done) | `tutorial-tries` on Windows can draw a try with another step's program |
| 2821 (done) | Code on the site that stands out: inline code with its own color and background, and code blocks with syntax colors of our own |
| 2823 (done) | One book, the design: its parts, the tutorial as its first project, marks for who a passage is for, and the reader's filter, in an ADR |
| 2824 (done) | One book: the tutorial's steps fold into the chapters, each after the chapter it uses, with one glossary and the old addresses sending readers on |
| 2825 (done) | Every passage says who it is for: new to programming, to making games, to Rust or to Shuyi, checked in CI |
| 2826 (done) | The reader's filter: a popup with three questions and a skip on a first visit, a bar on every page, and skipping ahead |
| 2827 (done) | Quick checks in the book: a question, its answers and why, at the end of each step and chapter |
| 3069 (done) | Files from the page: a web build lays the files its page holds over its own |
| 2814 (done) | The playground: Hello, Grid in a Learn page beside its data files, edited and run again (after 3069) |
| 2820 (done) | The project's steps in the playground: each page edits its step's data files, and tries its before-and-afters there |
| 2828 (done) | Exercises in the book: a task done in a step's playground and checked by the game |
| 2836 (done) | `cargo xtask exercises` can check a step with the step before it's build, when their newest files share a timestamp |
| 2808 (done) | Docs agents can read: `llms.txt`, a Markdown twin of every Learn page, the contract's schemas |
| 2812 (done) | New games point their agent at the engine's docs: `{{engine.docs}}` in a new game's `AGENTS.md`, from the engine it builds with |
| 2804 (done) | News with an automatic changelog from the tickets done, and a post per release |
| 2805 (done) | The blog: Nick's posts in News, by hand or drafted by Claude |
| 2806 | Sponsors: GitHub Sponsors and Ko-fi, a sponsor page and a strip on the home page |
| 2577 (done) | The bake's fastest-run test holds on a busy machine |
| 2250 (done) | A voice cast a voice tool can use |
| 2251 (done) | Plan a language's voice clips (after 2250) |
| 2544 (done) | One operation plays a game's bots: `bots` folded into `playtest`, before the release |
| 2391 (done) | One RGBA picture type: the raster, glyph tiles and font atlas use `shuyi_assets::image::Image` |
| 2388 (done) | One-bit roles learn what the inks do: a Dots pattern, glyphs edged in white, rectangles that invert |
| 2389 (done) | The inks removed: one-bit screens draw only by roles' patterns (after 2388 and the game's 1253) |
| 2082 (done) | The frame's and the widgets' types that open tickets grow move under ADR-0039, and the ADR says every such type moves before a release |
| 2083 (done) | The input and controller types that open tickets grow move under ADR-0039, and `PadKind::ALL` becomes a slice |
| 2084 (done) | The sound, music and cinematic types that open tickets grow move under ADR-0039, and `shuyi-app`'s sound features keep their names for good |
| 2091 (done) | Giving up the sound replacement keeps the `in-house-sound` feature, doing nothing, so a game that names it still builds |
| 2085 (done) | The target profiles, packs, language packs, credits and bot settings that open tickets grow move under ADR-0039 |
| 2086 (done) | `shuyi-cli`'s contract types that open tickets grow move under ADR-0039, `Op::ALL` becomes a slice, and `check` takes what it reads in its input |
| 2412 (done) | Every pad event carries its pad: `PadDown` and `PadUp` with the pad's id, `PadRemoved`, split out of parked 2406 |
| 2087 (done) | No outside crate's type in a game's way in: `run_app`, an engine macro that embeds files, and an ADR on the outside crates the API names |
| 2088 (done) | What the contract's version promises, and how it follows the crates' semver |
| 2089 (done) | `cargo xtask api` fails a public item that names an outside crate ADR-0119 doesn't list |
| 2090 (done) | `cargo xtask api`'s outside-crate check reads the crates an outside dependency's types come from (`miniquad` through `macroquad`) |
| 2094 (done) | `setup-linux.sh` retries a failed package fetch, so a new Codespace's setup doesn't stop at its first boot (found by 2916) |
| 2906 (done) | Asset memory measured: what stays resident in each way a game holds its pack, and what arrives before the first frame |
| 2919 (done) | Asset memory: lifetimes, groups and loading in steps decided before the bundle's API is published, from 2906's numbers (ADR-0128) |
| 2262 (done) | The bundle's reads hand out their bytes as a `Cow`, not `&'static`: ADR-0128's one break, before the release |
| 2347 (done) | Styled text: key names that stand out in every hint, and colour roles inside a line |
| 2348 (done) | Messages that choose their words: ICU's plural, ordinal and select, and CLDR's plural rules |
| 3218 (done) | Typed label arguments: screen text and tips choose their words by a number, a value, the device and the target |
| 2405 (done) | Mouse and touch for menus and grid maps |
| 2409 (done) | Mouse and touch on the engine's other widgets and screens, and wheel scrolling (after 2405) |
| 2418 (done) | Mouse and touch on the key bindings table, the profiles screen and the grid stages (after 2409) |
| 2133 (done) | The bots' data made alike: the settings refuse unknown fields |
| 2136 (done) | The motions written by hand moved onto `shuyi_core::ease` |
| 2239 (done) | Translated dialogue lines get the text box's page check |
| 3041 (done) | Log sinks in shipped builds |
| 3044 (done) | The window opens as it was left |
| 2095 (done) | The font atlas's description, the `Sound` kind and `DoctorInput` move under ADR-0039 |
| 2096 (done) | `cargo xtask api` fails a new public struct or enum that is neither `#[non_exhaustive]` nor listed as a plain value or a closed set |
| 3503 (done) | A public constructor takes no two neighbouring arguments of the same type, checked by `cargo xtask api` |
| 3537 (done) | The bots' settings, the perf rows and five other constructors take no two neighbouring numbers |
| 3539 (done) | The perf rows take no two neighbouring numbers |
| 2098 (done) | Public API with no second user is hidden or moved out of the engine crates |
| 3406 (done) | A public game's tag release publishes what Nick decided, and never a debug file |
| 3504 (done) | A game with private files exports for Linux: the sniper image gets the ssh its private files' checkout needs |
| 3407 (done) | Every template workflow job that checks out a game's private files caches no build and uploads none, checked over every workflow |
| 3510 (done) | The publish list comes from the workspace, internal pins are exact, and a half-finished publish has a runbook |
| 3442 (done) | One spelling of identifiers: the US names beside deprecated UK ones, and a spelling check in api-text (3556 removed the aliases before the release) |
| 3459 (done) | Before every release, a fresh agent makes the box pusher from llms.txt and the MCP server alone, and each miss it hits becomes a ticket |
| 3511 (done) | The published minimum Rust trails the pinned toolchain, and CI's msrv job builds on it |
| 3512 (done) | Security releases, advisories and yanks follow a written runbook |
| 3518 (done) | A throwaway module built outside the workspace uses the extension API before it freezes, and an ADR decides how the extension traits are versioned |
| 3520 (done) | The grid kit, dialogue, cinematics and bots sit behind default-on features |
| 2020 (done) | Fuzzing in CI: cargo-fuzz over every registered format, the pack and the script sandbox, crash inputs kept as regression tests, and a threat model for untrusted files |
| 2035 | Cargo xtask golden --breaks: a changed or removed golden value fails CI's tickets job without a Breaking: line naming its table |
| 3529 (done) | Nick decides the project's legal stance: the EU Cyber Resilience Act, agent-written code, the starter code's license, the community files now, a trademark and the DCO |
| 2847 (done) | Agent-written code has a provenance policy, and a PR that adds license text outside a notice file fails |
| 3079 (done) | quad-snd is gone: the engine plays through its own sound output alone, so every crate builds from crates.io |
| 2842 (done) | Every entry-point type has a tested example, and docs.rs shows every public feature |
| 2843 (done) | The README is a front door, and the site has how-to pages and search |
| 2786 | A cookbook of about 25 small tested examples, one task each, and shuyi-audio and shuyi-save skills in the pack |
| 3551 (done) | A release can't be tagged until the game that holds it, pinned to that exact commit, has reported green and this repository's own CI passed on it: cargo xtask game-green reads both |
| 3556 (done) | Before the first release, the constructor check reads `Result<Self>`, `Option<Self>` and private-field types, no item ships deprecated, and the errors and the contract's answers are under ADR-0039 (the other `open` types: 3901–3904) |
| 3933 (done) | `cargo xtask api` fails an argued exhaustive type with no `//` reason, and the ones argued before ADR-0195 are marked in a group that only shrinks |
| 3934 | Public types likely to grow can do so without breaking a game, and every other exhaustive type says why it can't |
| 2161 (done) | The level solver dedupes on a key the game gives, and the template's check warns instead of failing when a search hits its limit |
| 3560 | Each local gate and its CI job run the same commands, and the last embedded file CI calls website-only counts as code |
| 2099 (done) | The ticket lint fails an open MVP ticket the first release doesn't wait for, and the roadmap lists what is left before the release |
| 3282 (done) | Draw order in the frame: sprites and overlays carry a sort key (z, y, order), and every painter draws each layer by it |
| 2139 (done) | A game gets deterministic fixed-point numbers, vectors, rects, angles, square roots and an arena from shuyi-core |
| 2231 (done) | Animation clips for any game: AnimationClip, frame_at and a RON file of clips |
| 2173 (done) | One pixel rectangle and one clock for a clip, and noise as `Fixed<16>`, before animated tiles build on them |
| 2359 (done) | Animated tiles and unit frames as data in the grid kit |
| 2172 (done) | `Fx` products that round toward zero, so a speed slowed by friction stops both ways; directions that mirror; `F` at most 30 |
| 2176 (done) | An angle's sine and cosine are `Fixed<16>`, the fraction type of ADR-0198 |
| 3907 | The first release ships no `#[deprecated]` item: a test fails one while the release is open |
| 3761 (done) | A file an MCP tool writes stays inside the project, and a tool that replaces a file is marked destructive |
| 2877 (done) | The skill pack, the preludes, the module list, the MCP tools and the glossary teach what 1.0 ships; an API change asks for a `Skills:` line |
| 3905 (done) | Every push to `main` gets a CI verdict: runs on `main` are never cancelled |
| 3906 (done) | The bot on `main` writes the roadmap's done marks and its list *Left before the release*, and a PR only warns about them |
| 3580 | A red `main` opens an issue, and the next session fixes `main` before its own ticket |
| 3960 | `cargo xtask api` fails a removed listing line no ticket names, and a `Breaking:` line names each item it covers |
| 2005 (done) | The first release on crates.io, and the game on versions |

## Phase 3: after the MVP

### The sprint of 2026-12-15

Nick, 2026-12-14 ([`decisions.md`](decisions.md), *a one-week sprint
toward agent-made games that look finished*): a Reddit post showed
OpenAI's Codex, left alone for 12 hours, making a third-person 3D
shooter by scripting Unreal Engine and Blender. It had a title with
Continue and settings, a HUD, several levels, a boss and voices. Ten
agents compared that bar with Shuyi. Shuyi's agent loop (`start`,
`step`, `scene`, `frame_png`, `verify`, `playtest`, replays) already
works. Its games are far behind: an unattended agent can make a grid
game or snake with shapes for art, nothing with a camera, combat, a
HUD, a menu shell, music or voices. Most of the Reddit game's polish
came from the engine and the outside tools, not the agent, so the
sprint puts that polish in the engine.

**How it ended.** The aim was that by 2026-12-21 an agent given a
one-line brief makes a complete 2D action game on its own, measured by
two overnight runs.
- **Done, 9 of 58 tickets:** 2184, 2337, 2338, 2339, 2340, 3761, 4002,
  4006 and 4007.
- **Paused on 2026-12-16** ([`decisions.md`](decisions.md),
  D-2026-12-16.6): free movement and the action kit (1119, 1122, 2124,
  2185, 2186, 2187), 1120 and 3610, and the 3D slice (3101, 3102, 3103,
  4101). Since 2026-12-21 the first two start once 0.1.0 is out, and 3D
  stays parked (D-2026-12-21.3 and D-2026-12-21.4).
- **Not measured:** no baseline and no overnight run. The first scores
  are now 4005, on games Shuyi can make today, and the look's judge is
  4257.
- The rest of its tickets stay open in their own sections.

**Nick's choices:**
- the release goes on in parallel, with 2005 unchanged;
- a 3D slice is in;
- runs use Claude Code only, and stay private unless good;
- voices come from Qwen3-TTS;
- there are no image or music models, so 2922 is parked;
- Blender is the outside modelling tool;
- sprites are made by deterministic methods.

### Parity with the other engines, and the tiers (Nick, 2026-11-28)

A comparison with the agentic game engines (Arcane, Wanaka, Vitric,
ForgeAX, VibeGame and others) and the agent tools of the mainstream ones
([`research/2924-agentic-engines.md`](research/2924-agentic-engines.md))
found Shuyi behind the field in many places: no physics, cameras, lights,
particles or 3D; no generated art, music or voices; no one-command
install; MCP answers that resend everything; no goal search or property
tests for real-time games; no link to share a game by. Nick's rule: assume
nothing about Shuyi being ahead, and ticket every gap
([`decisions.md`](decisions.md)).

He set four tiers for the work (`tickets/README.md`, *Tiers*; a ticket's
`tier:` line):

| Tier | What |
| ---- | ---- |
| 0 | Affects the game |
| 1 | The MVP |
| 2 | Parity with the other engines, 3D and the genre packs included |
| 3 | Past parity: Shuyi Studio (below) and the consoles |

He unparked 181 tickets to tier 2 (*Parked*, below, says what still
waits), and the comparison wrote 79 more, listed in 2924's completion
notes. Three join the MVP: the one-command install (3562, with `shuyi
setup` split off as 3582), and the MCP session's cost (3467, 3471).

**What 1.0 is for (Nick, 2026-12-01,** [`decisions.md`](decisions.md)**).**
The first release is for pixel-art games on a grid, turn-based or in
real time (Snake and Trails run in real time), and says so (2843). Free
movement off the grid, scrolling and cameras, and smooth, non-pixel 2D
come later. Four tier-2 tickets join the MVP: draw order (3282,
split out of 1120), the one number type (2139), and animation clips and
animated tiles (2231, 2359). Cameras and scrolling (1120), free movement
(1119, 1122, 2124), the importers (1123, 1124, 2274), particles (2103),
effects (3237), smooth 2D's research (3236), positional sound (2363),
script-written rules (2146) and the match-3 and brick-breaker examples
(2736, 2738) stay tier 2, after the release. Cameras will break the
frame's API when they come.

### The AI game makers of December 2026 (2934)

A second comparison, on 2026-12-21, covered Talos Engine and the newer AI
game makers not in 2924: Astrocade, Google's Playground and Pillowfort,
Nilo, Gambo, GDevelop's agent, and open-source agent kits and harnesses
([`research/2934-ai-engines-december-2026.md`](research/2934-ai-engines-december-2026.md)).
Its largest gaps are parked or ruled out by a decision (real-time games,
the editor, 3D, generated art, hosting); the report asks Nick about each.
The gaps with no ticket got these:

| Ticket | What |
| ------ | ---- |
| 4066 | Notes pinned on a paused frame, handed to the agent |
| 4067 | `compare --reference`: a frame against a reference picture |
| 4069 | `perf --against`: what a change made slower |
| 4314 | `replay` names the parts of the state that differ |
| 3388 | `verify --complete` boots the native export |
| 3854 | `art-pick --find`: agents search the CC0 list |
| 4154 | Knob sliders in the debug view |

### The north star: a studio for games in one pane

Nick, 2026-11-28 ([`decisions.md`](decisions.md)): something "similar to
Claude projects / Cursor but for games. One chat pane, never need to
start a new session per ticket or manually care about context windows,
auto compact, orchestrate multiple tickets in a DAG, even when tickets
are wrong about blockers / concurrency". It is for every game made with
Shuyi, and Nick tries it first on the game's work. Its layers
serve the engine's own tickets too, where they fit (2026-12-02): the
planner, the live state, landing, the conductor, the validator, and the
messages between sessions that say which files each is starting on, so
an overlap the plan missed is found while both can still change course.

**Where it is built: Shuyi Crew, not the engine** (decision of
2026-12-03, [ADR-0210](adr/0210-shuyi-crew-lives-outside-the-engine.md)).
The orchestrator is **Shuyi Crew** and the harness mod **Shuyi Studio**,
both in `ibasho-corp/shuyi-crew`; ADR-0187's design is built there, and
the engine plans no `crates/work` and no `shuyi work` subcommand.
Since 2026-12-12 developing the engine requires Shuyi Crew, while
nothing a game gets from the engine needs it (since 2026-12-20 the
engine recommends it as a sidecar install, [ADR-0248](adr/0248-the-engine-recommends-its-sidecar-install.md))
([decision](decisions.md#2026-12-12-shuyi-crew-is-required-to-develop-the-engine-and-the-game-and-optional-to-use-the-engine),
[ADR-0214](adr/0214-crew-develops-the-engine.md)): the engine's gates, CI,
hooks and `.claude/skills/` may run it, an engine ticket may wait on a
`crew#` one, and `cargo xtask check-siblings` holds the shipped side. The
engine pins a Shuyi Crew release, a version in `tools/crew/Cargo.toml`
(3772, 3775). What stays engine work is the engine's own ticket tools
(below), the commands Shuyi Crew reads (`cargo xtask tickets
footprint|conflicts|doubt`, `cargo xtask next-id`), and any change Shuyi
Crew asks for with a ticket here.

**What it is.** A person makes a whole game in one chat, in the pane they
already use. They never start a new session per task and never manage a
context window. Behind the chat, the game keeps its state as files: the
work items, the design, the decisions and the open questions. A
deterministic program, Shuyi Crew's planner, says what may run now and why.
Fresh workers do one item each, in their own worktree, and each item
lands through a queue that tests it. The chat holds nothing that is not
also on disk, so losing it loses nothing.

**Two stages.**

1. **Harnesses first, tier 2.** The studio rides on Claude Code, Codex
   and Cursor: skills, MCP, and plugins and mods that change the
   harness's own UI and behaviour (crew#3721), not skills and MCP alone.
   Its research was 2923 (the architecture) and 2925, here. Its tickets
   moved to [Shuyi Crew's `tickets/`](https://github.com/ibasho-corp/shuyi-crew/tree/main/tickets) on 2026-12-12 (3758),
   keeping their numbers (`tools/moved-tickets.ron`): crew#3701 to
   crew#3752, crew#3766 (the free tools beside it) and crew#3768
   (watching the harnesses' release notes for a feature that makes a part
   redundant). The engine keeps its own halves: 3707 (restorable
   answers), 3711 (`shuyi footprint --json`), 3716 (the long-horizon
   brief), 3733 (the `agents:` key), 3735, 3738, 3740, 3741, 3760 (a
   session that waits on another), 3769 (a question prepared before it is
   asked), 3770 (versioned JSON for the ticket
   commands Shuyi Crew reads), 3771 (Shuyi Crew required to develop the
   engine, never to use it), 3772 (the engine pins Shuyi Crew), 3775
   (the pin becomes a version once Shuyi Crew ships one) and 3777–3780
   (the halves 3758 cut, restored: hard rule 1 per worker, the `work-ticket` skill on the journal, tracked hooks that
   deliver messages, and a `reference-transaction` hook).
2. **Shuyi Studio, tier 3:** an app of our own (a working name), with
   the game as the main surface. Its research, crew#3718, is parked.

**Four control levels.** The user picks one, and may override it per
area ("I own the save format").

| Level | What they are asked |
| ----- | ------------------- |
| `engineer` | the plan, the trade-offs, and every edge the scheduler adds or doubts |
| `director` | the vision, at milestones, not each feel choice |
| `designer` | how the game plays, looks and sounds, in player words, with clips of one seed played two ways; never code |
| `one-shot` | nothing after the brief, then a list of what was assumed |

Questions never stop work unless every answer leads to large, different
work: the agent takes its recommendation, marks what it built on it, and
goes on; a different answer reopens only that work. **The floor**, at
every level: money, accounts, publishing, licenses, and anything that
leaves the machine.

**The work graph.** `blocked_by` stays a hard edge, and Shuyi Crew
doubts it: a blocker that shares nothing with what it blocks is
reported, and the blocked item may run stacked on its blocker's branch
(crew#3720). It adds the edges items miss: two items that write the same
registry, image atlas, rules or golden set never run together, and
neither do two that share a word with a high measured conflict rate, so
two items that mention sprites are held apart even when neither names a
file. Unsure, it runs them one after the other and says why in one line.

**No manual context care.** Shuyi builds no compactor; it makes
compaction harmless. Shuyi Crew's `status` (crew#3705) rebuilds the chat's
working memory in one small call. Standing decisions carry a digest, and
a call that changes state without the current one is refused, so a
constraint a compaction dropped becomes a refusal before it becomes a
change. Each worker starts from a context pack with a byte budget
(crew#3706); an item too big for its pack is split.

**The engine's own tickets** get the cheap half of this now, as
repository work, not the studio: reserved ids (3564), the ADR index
written by a bot on `main` (3565), footprints and a conflict check that holds the sprite case
(3567, 3568), in the MVP; a cycle check, a parallel ready list, doubts,
a weekly conflict report, and a progress note (3566, 3570, 3571, 3573),
tier 2.

**What Shuyi lacks today: all of it,** and some trade-offs nothing here
removes: a code change means a Rust rebuild (the Rhai template, 3498, is
measured against it); there is no editor (3526 decides its path); the
harnesses will likely ship generic task graphs first, so Shuyi's part is
what needs game knowledge (the asset graph, deterministic checks and
replays, design-level questions, clips); parallel workers bound their
own speed-up; no check verifies fun; and the conflict evidence comes from
one repository.

**How we know we got there.** Read from the weekly conflict report
(3571), the long-horizon eval (3716, and crew#3717 in Shuyi Crew) and the blind benchmark
(3432, 3433):

| Measure | Target |
| ------- | ------ |
| Renumber commits (tickets, ADRs) | 0 a week |
| Concurrent pairs that conflict textually | under 3% |
| Real conflicts held apart before work starts, on the history backtest | 90%, holding back at most 25% of pairs |
| Pairs that share a high-lift word ("sprite") run together | 0 |
| Landed items that need a redo because of another item | under 2% |
| Wall-clock time for the long brief at three workers, against one | at most 0.5 |
| Standing decisions broken after a forced compaction | 0 |
| Chats the user opens for a 30-item game | 1 |
| Times the user compacts, clears or opens a chat to save context | 0 |
| Questions outside the user's level | 0 |
| Follow-up prompts and minutes to the full design, Shuyi arm | the lowest of all arms on every brief |
| The blind judge's one-shot score | the highest of all arms |

Until the long-horizon eval runs, every line here is a plan, not a
result.

### Guardrails from the retro of the last 60 PRs

A retro of engine PRs #254–#313 and game PRs #513–#580 (2026-11-08)
looked at how the sessions worked. What held:
- precise tickets finished without questions;
- deviations and evidence in the completion notes;
- follow-ups written as tickets with both sides of the handoff;
- `Breaking:` lines the game's pin review read;
- CI's mutants and API gates catching real gaps.

What slipped was mostly at the seams, where nothing checked:
- a branch name the checks couldn't read (4 PRs closed and redone);
- ticket and ADR numbers two parallel sessions both took (13 renumber
  commits);
- PRs over the size rule;
- gates claimed but not run;
- Dependabot PRs left red;
- behaviour changes the game found at pin time.

These tickets make the checks deterministic where they can be. None
holds up the first release (2005), so they are not in the MVP. They come
**ahead of** the MVP's remaining tickets all the same: each one saves
redone PRs on the rest. 2051, 2052, 2053 and 2054 are done. Whether they go into
the release's `blocked_by` is Nick's call.

| Ticket | What |
| ------ | ---- |
| 2051 (done) | The ticket a PR is for comes from its title, and a branch the checks can't read fails; the ticket-only PR convention |
| 2052 (done) | Ticket, ADR and contract numbers no open PR has taken: `cargo xtask next-id`, duplicate ADRs fail |
| 2054 (done) | `cargo xtask gates` runs the gates a diff needs, and a pre-push hook runs the fast ones |
| 2053 (done) | An engine PR measures its size (the game's `pr-size`), and a ticket says what to split off |
| 2055 | Mutants looked at before the push (listed, never run locally), and a plain verdict after |
| 2059 (done) | Ticket lint: a blocked ticket nothing blocks, a follow-up left in prose, a game adopter left unnamed |
| 2066 (done) | A `Behaviour:` line for a change a game sees without a break, read by the game's pin review |
| 2584 (done) | The ticket skills check a ticket against the code before trusting it |
| 2057 (done) | Dependabot PRs don't sit red: the give-up footprint reads keys, and a daily list of the waiting ones |
| 2064 (done) | Flaky gates have a ledger, and a calibration run is one reusable workflow |
| 2058 (done) | A migration block's `since` is the workspace's version |
| 2065 (done) | A merge commit brings no file of its own; `.codex/config.toml` tracked on purpose or not at all |
| 2060 | Nick decides whether a green ticket PR merges itself |

Bugs and follow-ups the retro found left in prose, now tickets:

| Ticket | What |
| ------ | ---- |
| 2056 (done) | Two workspace examples named `tools` collide on Windows and fail the link (LNK1104 in #272, #283, #307; done 2026-11-11) |
| 2061 (done) | `cargo xtask api` runs from a Windows worktree (done 2026-11-13) |
| 2062 (done) | The tutorial steps' lockfiles match what `cargo test` writes (done 2026-11-11) |
| 2063 (done) | The MCP server's forwarding tests pass under load (done 2026-11-14: no forwarding test failed in 860 runs under load, on Windows and Linux) |
| 2067 (done) | The templates' manifests stay out of cargo's scan of the engine as a git dependency (done 2026-11-14: they are `Cargo.toml.tmpl`) |
| 2256 (done) | A dialogue line whose text starts with a bracket prints and parses back unchanged (game#0759; done 2026-11-14) |
| 2257 (done) | The text checks say cells where they count cells (done 2026-11-14) |
| 2583 | The debug step plays over the live link and in a capture plan |
| 3097 (done) | A game's load runs over several update callbacks on the Playdate (game#1170) |

The retro also set 2397, 3032 and 3082 to `todo` (every blocker done),
added 2049 and 2050 to 3084's `blocked_by`, and noted on 2343 that
game#0865 now waits on it. The game's own tickets from the retro are its
0143–0151, 0911 and 1254–1258.

### From the retro of PRs #379–#484

A retro of PRs #379–#484 (2026-11-17) found these, besides the MVP
tickets above, 2267 under *Asset memory* and 3220 under *After the
releases lined up so far*:
- the local gates and CI spend most of their time on builds the change
  can't affect;
- the engine's own bench didn't catch a slowdown the game measured;
- a steady frame allocates in a few places it needn't.

| Ticket | What |
| ------ | ---- |
| 3501 (done) | Local gates run the slow game-building gates only when the diff touches what they build, and a website-only change runs only the site's gates |
| 3502 (done) | The tutorial's web builds boot in parallel, built from one folder |
| 3319 | The bench job compares each frame's instructions with `main`'s and fails a rise past a margin unless the PR says why |
| 2266 (done) | A language's texts are parsed once, when they load, and a fill reuses what the load learned |
| 2268 (done) | A message's walk borrows its values: a select and a fill copy no value into a String |
| 3221 | A steady frame of Hello, Grid with key caps on allocates no more than a count its test pins |
| 3222 (done) | On Windows the backend finds miniquad's window once, not by listing the thread's windows every frame |
| 3320 (done) | The in-house sound counts each track's underruns, and its music feeder keeps ahead on a busy machine (before 3084) |
| 2097 | The engine's own matches on its non-exhaustive enums name every variant, checked on nightly |

The game's half is its 0171: its workflows cache no build that embeds
its private content.

The method itself is now a skill, `/retro` (3408, done 2026-11-18). The
next retro starts from it.

### From the retro of PRs #489–#680

A retro of PRs #489–#680 (2026-11-28) found these, besides the MVP
tickets above and the amendments to open tickets its PR lists:
- a room resends a whole round for any resync, and its tests' bad
  network only delays;
- CI's weekly mutation run never finished, and slow jobs grew;
- done tickets claim the work their splits moved out, and the docs
  rules miss most format files;
- the codecs and the engine's written text have small holes.

| Ticket | What |
| ------ | ---- |
| 2623 (done) | A room bounds its catch-ups per peer, and a client that keeps diverging or falls far behind says so and resyncs |
| 2639 (done) | The fault network stalls and cuts links, the reliable channel included, and the room tests say what network they run on (split from 2623) |
| 3553 | CI's weekly full mutation run is off, `eval` runs only when its inputs change, the gates' summary is pasted as printed, and `crash --symbols` is off by default |
| 3555 | `mend-merges` writes clean split commits, keeps their trailers, and leaves a branch whose upstream is gone alone |
| 3554 (done) | A split keeps its finished work, and a done ticket's title says only what shipped, along with three skill fixes |
| 3557 | The docs rules fire on every format's source, a waiver names its rule and its reason, and a change to the template's base reaches the book's project |
| 2297 (done) | The codecs and the sound rules hold up: the JPEG XL workaround is tracked and its pixels pinned, the codec property test is reproducible, the engine writes no CRLF, and the voice limit counts every copy |
| 3462 (done) | A real MCP client checks the server in CI, and the `new` tool's description is generated from the templates and the input |
| 3463 (done) | The eval's checks exercise each task's rules, not only its first frame |

2623 and 2639 (done) are on the networking track and come before 2616.

### From the retro of PRs #720–#830

A retro of PRs #720–#830 (2026-12-04) found these, besides the MVP
tickets above and the amendments to open tickets its PR lists:
- CI's critical path grew: the sound matrix ran on a third of PRs, and
  coverage waits on the longest job;
- a flake went untracked, and the sound gate's limits rise with each
  new worst;
- the ticket tools read ids, titles and sections in copies that
  disagree, and their worth was never measured;
- fixes guarded one instance of a class, and the release's list grew by
  agents' choices;
- small holes in the engine: a walker's wildcard, a plate cut off the
  screen, a warning read as an error, a save written over.

| Ticket | What |
| ------ | ---- |
| 3908 (done) | The sound matrix runs only when sound can change |
| 4222 (done) | After quad-snd, the sound gate checks the in-house sound alone, and finishes in under 10 minutes, its speed checks still on every pull request that changes sound |
| 4258 | The sound gate records a scenario again when the test machine itself played its steps late, instead of calling the sound wrong |
| 3909 | Coverage runs beside web-render again: the SonarCloud scan is a short job of its own |
| 3910 | A corrupt `.profraw` or a SonarCloud outage no longer fails coverage |
| 3915 | The ECS research harness leaves the repository, and the pages that cite it link the last commit that has it |
| 3363 (done) | The macOS in-house sound's unowned gap is found, fixed and guarded |
| 4228 (done) | The macOS recording job ends in bounded time on a runner whose machine keeps stopping, and is recorded again elsewhere |
| 4234 (done) | A CI job that gives up its own runner is re-run on a fresh one without a ledger entry |
| 3385 (done) | The in-house sound's Linux latency drift is explained, and its old-new cell holds at its rule |
| 3364 (done) | A sound gate limit rises only with two sightings and a ticket, checked on every PR |
| 3376 (done) | The in-house sound on Windows costs at most twice quad-snd's CPU |
| 3370 (done) | The in-house sound's output opens without holding the game's thread while its device wakes |
| 3371 (done) | The in-house sound keeps a stop its full command queue refused, and sends it once there is room |
| 3911 | One reader of ticket ids, PR titles, branches and ticket sections in xtask |
| 3912 | A fix of what an earlier change broke names its guard, whatever its type: a `fixes:` field the ticket lint reads |
| 3913 | Only Nick's decision or a follow-up of a listed ticket adds to 2005's `blocked_by`: each open blocker carries a `release:` reason |
| 3914 | Research: the coordination tools show their worth over the 50 PRs after #830, and each that doesn't pay becomes advisory or is cut |
| 3918 (done) | A PR's title is checked when `gh pr create` or `gh pr edit` sets it, not first in CI |
| 3919 | An advisory CI finds before the weekly check gets its issue first, and the dependency-upkeep skill says how |
| 3920 | A preflight at a ticket's start finds advisories and red jobs on main before the first push |
| 3921 (done) | Every kept `Cargo.lock` moves together with `cargo xtask update-locks`, and CI checks the tutorial locks' advisories |
| 3922 | Every kept `Cargo.lock` is audited for advisories, on every PR and daily, from one list |
| 3763 | A smoke run that never reaches the docs is a break; the grade skips what the host can't run; two runs |
| 3814 | Every walk over a `.dlg` scene's steps names every kind of step |
| 3815 | A warning from a game's check is a warning everywhere: printed as one, decided through one helper |
| 3293 | Every engine box drawn with a title plate keeps the plate on the screen, guarded here for each panel kind |
| 3294 | The screen that holds a stage is an engine type, and the perspectives job runs only on code |
| 3295 | Pause on focus loss names its screens by type, not a string |
| 3762 | Turn games hand replay, playtest and checks to `BasicTools`; no `impl GameTools` in the grid template or the book |
| 2174 (done) | A loaded story is reconciled with its declarations |
| 2175 (done) | An `Arena<T>` goes in a scene's data: every shuyi-core type with serde describes its shape |
| 2642 | An idle native WebSocket link costs no periodic wakeups |
| 2878 | The level select keeps which levels were won, never writes over a save it can't use, and can show an ending |

### CI's long jobs on PR #860 (2026-12-11)

A look at CI run 48717782882 (about 50 minutes) found every job building
cold, because pull requests' caches had evicted all of `main`'s; the
`eval` and `test` jobs running their parts one after another; `bench`
waiting for exports it doesn't read; and the retitle's re-run holding a
runner while CI runs. 3502, 3508, 3553, 3908 and 3909 were amended with
the new measurements.

| Ticket | What |
| ------ | ---- |
| 3923 (done) | A pull request's jobs build from `main`'s warm caches: every cache is saved from the default branch only |
| 3924 (done) | The eval grades its references in parallel legs, and a plain template only on the checks that prove it fails |
| 3925 (done) | CI's `test` job runs its test binaries in parallel with nextest |
| 3926 (done) | `bench` starts when the web and Linux packages it reads are made |
| 3927 (done) | A retitle re-runs CI's ticket checks without holding a runner while CI runs |

### A runner image's apt source (2026-12-13)

GitHub's Ubuntu 26.04 runners carry `packages.microsoft.com`, which
answers 403, and `scripts/setup-linux.sh` failed on it in every try
(PR #912's `coverage` job).

| Ticket | What |
| ------ | ---- |
| 3952 (done) | A third-party apt source that fails no longer stops Linux setup or any CI step that installs packages |

### From the retro of PRs #838–#941

A retro of PRs #838–#941 (2026-12-14) found these, besides 3960 above
and the amendments to open tickets its PR lists:
- the command guard can be walked past with a quoting form it misreads,
  and costs a `cargo run` on every shell call;
- the in-house sound drops what its full queues refuse, a class fixed
  one member at a time, and its device cells were never shown red;
- `main` gets a verdict on one push in five, `crew-status` never ran to
  its end, and flakes are re-run by hand with an empty ledger;
- the coordination and Crew tooling grew before its worth was measured,
  and a guard enforced a product rule Nick hadn't given;
- the docs, the module catalog and the roadmap's Parked rows drifted;
- the window's new kits (the ECS, grid paths, text menus, quests) are
  under no performance budget, and the ECS world fits none of the
  turn tools.

| Ticket | What |
| ------ | ---- |
| 3956 | The command hooks pass the ordinary commands they refuse today |
| 3962 | The command guard's hook answers from a prebuilt binary, with no `cargo run` per shell call |
| 3971 | Every `cargo xtask` call in workflows, hooks and scripts passes its usage check, and the PR hooks (`pr-title`, `pr-size`) read commands with the guard's reader |
| 3373 (done) | No hand-off the in-house sound's audio thread refuses is dropped or turned into an error, held by a test of behaviour |
| 3374 | The headphone-unplug cell is shown red on the output from before 3365's fix, and a real-device sound check runs before each game pin bump |
| 3957 | A PR never ticks a criterion that only a run on `main` can check |
| 3961 | The `crew` CI job runs on a PR only when the ticket commands, the Crew profile or pin, or the job change, and `tickets ready`'s text answer is a promised one |
| 3970 | `check-siblings` reads everything the `shuyi` binary and the shipped crates embed, from `build.rs`'s own list |
| 3958 (done) | A failure that passes on a plain re-run is in the flaky ledger with its fix ticket, and CI's nextest is pinned at the version the ledger's parser reads |
| 3965 | `main`'s caches fit in 8 GB, so the jobs that run on every push start warm and the weekly ones' caches survive |
| 3968 | `compile-times` fails only past its own noise, and a weekly job that missed its week is noticed |
| 3990 (done) | CodeQL analyses each piece of the engine's Rust once, and the Windows tests run in two legs |
| 3959 | No tracked file is binary to git unless `.gitattributes` says so |
| 3963 (done) | xtask's process commands build without the engine's crates, and the hooks, the ticket commands, the adr-index bot and CI's `tickets` job run that light build |
| 4213 | xtask has one git runner and one list of the files a branch changed |
| 4214 | A new worktree's first builds start warm, whoever made it |
| 4218 (done) | The macOS Ogg decode's injected-slowdown cell is caught on every run |
| 3964 (done) | The sound give-up footprint quotes no line of a shared file (only if 3079 meets a hurdle; closed unbuilt once 3079 is done) |
| 3966 | Bookkeeping costs no commits: CI measures the size and the `Size:` line says only why, and `Coordinated:` agreements live in the PR body |
| 3967 | A guard that enforces a product rule waits for Nick's answer when the rule goes past his words |
| 3969 | A ticket its own session works next is filed in the PR that works it, and a failure the notes leave unexplained becomes a ticket |
| 3972 | A worker's required reading fits: a short ADR list, and a work-ticket skill of at most 32,000 bytes |
| 3973 | Ids are reserved in one place: `cargo xtask next-id` runs Shuyi Crew's `id`, taking the old ref too while old branches still reserve, and the engine's own allocator goes |
| 3797 | A module answer's status agrees with its tickets: the adr-index bot writes it from `tickets/`, and a PR never sets it by hand |
| 3798 | A game that names the engine's default features by hand learns when they change |
| 2181 | An ECS world works with lockstep, the dead-end solver and history, and its hash streams |
| 3375 | The bench gate plays an ECS step, a partial A* path, a text-run menu and a quest update under heap and instruction budgets |
| 2182 | Grid A* runs on dense arrays with a limit, the text menu lays each label out once a frame, quest updates allocate only for a new quest, and the dead-end store keeps nothing for a refused state |
| 3824 | One address for a value in a data file: `compare` takes a JSON Pointer, and `ron_text`'s edits go through `apply` |
| 3825 | Every public serde type a game's state can hold has a schema, `shuyi-ecs` included |
| 3826 | Event sequences are given to the runner as a slice, as quests are |
| 2881 | The book's project keeps the play guide a new game has, and CI runs `verify` on every step |
| 2882 | `docs/platform-backends.md` says how a backend sends the other mouse buttons and the modifiers, and MCP clients are told `verify --guide`, `patch` and playtest's `time` |
| 2883 | Stale homes after the Crew move and the networking work are fixed, and the roadmap's Parked rows and moved ids outside tickets are checked |

### Lauren Tan's four prompts (2026-12-16)

Nick ran a sweep of the engine through Lauren Tan's four "delusional" prompts. Thirty agents found leads, verified them against the code and wrote one ticket for each lead that held.

**100x faster.** Make it 100x faster: the developer loop, CI, the tools and the hot paths, each with a measured factor.

| Ticket | What |
| ------ | ---- |
| 2196 | The level solver buckets states with a fast word-mixing hash, and a keyed search keeps keys, not every state |
| 2197 (done) | TileSet works word by word: union by OR, iterate by trailing_zeros, strike rows as bit spans |
| 2198 | The grid Dijkstra runs on a bucket queue, and flow fields keep no predecessor grid |
| 2199 | A small reach costs little on a big map, with no new API |
| 3842 (done) | A pack read whole opens by its index and checks each file on its first read |
| 3845 | A packed start reads no picture and no sound: the pack's index holds each picture's size, and the audio manifest is baked |
| 4015 | The MCP server answers one-off game calls from a warm host instead of a `cargo run` per call |
| 4016 | clip and compare encode their GIF in time proportional to what changed: no SipHash per pixel, changed-rectangle frames, and half the pictures held |
| 4017 | A session decodes each image its pictures draw once, and tool-time PNG files encode at a fast level |
| 4018 | A session's step costs what is new, not the session's history; a scene builds its schema only when asked |
| 4118 (done) | fill_rect cuts sprites in place: no new item list per fill and no Vec per edge sprite |
| 4119 (done) | A debug or bench frame stops deep-cloning the whole frame: GlyphBuffer::clone_from reuses memory |
| 4120 (done) | Out-of-order keyed sprites are sorted once per frame, not inserted with a memmove each |
| 4121 (done) | An outlined text run looks each glyph up once, not once a pass |
| 4128 (done) | An outlined text run on a font with an outline page draws 3 sprites a glyph, not 10 |
| 4122 | Shrink Item from 160 bytes by moving rare fields out of line |
| 4201 | A pull request that changes only xtask's code and its data files skips the CI jobs that can't see it |
| 4236 (done) | A docs-only push runs again the tests that read the docs it changed, instead of reusing their result |
| 4239 (done) | A reused CI job runs no `cargo xtask` command whose result a docs push can change |
| 4240 (done) | SonarCloud measures xtask's coverage again, from the job that runs its tests |
| 4202 (done) | At most one macOS job per PR run: the macOS queue is the tail of slow PR runs |
| 4203 | No fast gate needs the engine: the lint and rust_lines move to a light crate, and four gates run in the light xtask |
| 4204 | `cargo xtask api` lists and semver-checks only the API crates a diff can change, and reads the base's side from a cache |
| 4205 | The golden-table helper moves to a leaf crate, and sound-out drops an unused dev-dependency on shuyi-assets |
| 4206 | bench stops waiting for the exports before it builds, and ci-jobs holds the run's critical path |
| 4207 | CI builds the examples' web releases once, and the site's demos are optimized as an exported game is |
| 4208 | worktrees and expect move to a std-only crate so seed-target, trim-targets and the gates' trim need no engine |
| 4209 | `gates --fast` runs its read-only gates concurrently and the sibling ticket listings in parallel |
| 4210 | compile-times records cargo's --timings and budgets a clean build's critical path |
| 4211 | Count and cut the engine crates' feature variants built in the engine workspace |

**Delete half the codebase: the fluff.** The same behaviour in far fewer lines: boilerplate, abstractions with one user, logic written twice, dead code and copy-paste tests.

| Ticket | What |
| ------ | ---- |
| 2426 | shuyi-app's KeyCode-to-Key map and its test inverse come from one key_table! macro |
| 2652 | ServerConfig, DirectorConfig and Proxy derive Deserialize, and the server's three RON mirror structs go |
| 3830 | The trivial with_<field> setters of shuyi-assets, core, net, server, app and platform come from with_fields! |
| 3832 | shuyi-assets' format ceremony comes from macros: binary formats through one macro (PNG into codec_formats!), one-line TextFormats, shared impls for phantom-typed formats |
| 3834 | One decoder conformance matrix in shuyi-sound: every Source contract check runs on WAV, Ogg, FLAC and MP3 |
| 3835 | The sound-out probe counters are one OutputReport snapshot, not three layers of forwarding getters |
| 3840 | shuyi-assets writes each named enum's variant list once: one named_enum! for onebit's Base and Spelled, plural::Category, GraphicsTier, CreditGroup, Key and Button |
| 4010 (done) | One contract dispatcher: the CLI parses flags into the op's input and calls the same function the MCP host calls |
| 4011 | Each problem code is declared once: a codes! row gives the const, its doc, its class from the digit, and its page |
| 4012 | One workflow leak checker: the template test calls check_leaks, and shuyi check-leaks gains the test copy's stricter rules |
| 4013 | shuyi-cli's hand-written SHA-256 goes: its sha256 module wraps sha2, which the same crate already depends on |
| 4014 | One op table in shuyi-cli: a row per contract op instead of a dozen parallel per-Op matches |
| 4021 | xtask reads every command's flags once, from usage.txt: main passes parsed Args, and the commands A to F lose their hand-written Options::parse |
| 4023 | xtask's remaining commands (gates to update_locks, eval, ids, llms, site_data) read usage::Args, and xtask has no hand-written flag loop |
| 4025 | No test of shuyi-cli or xtask leaves a folder behind, passing or failing: one self-removing Scratch and a tree writer replace about 776 hand-written teardowns |
| 4027 | xtask's rule-check tests become one table per check: about 1,550 near-twin test lines become about 650 |
| 4030 | xtask's CLI tests start the binary only for what a unit test can't show |
| 4032 | xtask reads Markdown fences one CommonMark way: one line iterator replaces about 10 naive ``` toggles that skip real ticket lines |
| 4034 | No hand-written recursive file walker comes back after 3450: a guard, and the copy_tree helpers 3450 missed |
| 4035 | The command guard's bash and PowerShell lexers share one Cursor: the fuel, peek and spent logic written once |
| 4113 | The trivial with_<field> setters come from one with_fields! macro: the macro, its ADR-0039 amendment, and shuyi-ui's 65 setters |
| 4114 | Every screen is found on the stack through trait upcasting, and every as_any and as_any_mut copy goes |
| 4115 | shuyi-ui's tests share their probes: PointerInput hovering, resting and clicking constructors and AudioQueue::take_cues replace the hand-written cue readers and pointer helpers |
| 4116 | The engine's boxes in shuyi-ui take their look from two presets, and the palette-only painters and the hand-built PanelLook copies go |

**Every fixed bug a property test.** Each class of bug fixed so far gets a property over generated inputs, with the bug's own input kept as a fixed case.

| Ticket | What |
| ------ | ---- |
| 2195 | Every shuyi-core serde type whose JSON shape is hand-written or set by attributes conforms to its own schema |
| 2423 | A pad button let go while the game isn't listening no longer sticks: every held-input store, the pads' among them, model-tested across suspend, resume, focus loss and a keymap change |
| 2424 (done) | A skipped web frame never turns a press cut short by a focus loss into a click: a property over Held::take_input and every order of skipped and run polls |
| 2425 | A model-based property of Ctx's keyboard layout across profiles, settings changes, keymap reloads and a relaunch, and a saved layout the keymap lacks no longer erased |
| 3378 | Property and state-machine tests for shuyi-sound-out's stream rules: Quiet's pacing, the Lead of silence, the Stall watch, TellOnce, Retry and buffer_size |
| 3379 | A model test of the in-house sound's hand-offs: nothing kept is lost or overtaken with at most VOICES voices waiting, and no bank or stream place is lost while callbacks are withheld |
| 3380 | Model properties for shuyi-sound: the command ring's hold and publish, a frame's commands reaching the mix together, and stream stalls losing nothing |
| 3381 | Model-check the sound player's clocks against an output that reaches each play late |
| 3382 | Every string the web shims hand to wasm is sized in UTF-8 bytes: a scan over the JS files, the glGetString fix, and a property over dropped files' names |
| 3828 | Cap the nesting of a .dlg file so a deeply nested one is refused instead of aborting the CLI and the MCP server, guarded by a small-stack depth property |
| 3829 | lines_at_longest is a true upper bound, so a line the dialogue check passes fits the box with any player's name, held with oracle properties over the check and the player |
| 4019 | check-keys flags a key name after a press verb in any wrapping or chord, held by a generated-sentence property, fixing four live ways round rule 8 |
| 4020 | Two ticket-lint checks that two good PRs can break together warn on a PR and fail only on `main` |
| 4022 | Prove the shared Rust scanner against proc_macro2 with a differential property, fix its misreads, and read workspace_builds and outline through it |
| 4024 | title_ids never reads a bare year as a ticket |
| 4026 | A skill pack that passes check-skills passes on every no-examples copy shuyi new makes: a metamorphic property, fixing two latent broken links |
| 4029 | Model-check the MCP session's expect, frames and unframed refusal over generated sequences of operations |
| 4031 | Script::try_play never panics on any generated script, and fails at step k after exactly the frames of the steps before it |
| 4033 | check-pins refuses a matrix include that brings back an excluded value by only some of its keys, and one string masker goes |
| 4038 | The engine lint refuses a message string that tells the reader to run a command the guard forbids, fixing mend-merges' git reset --hard hint |
| 4039 | The worktrees tests read a real cargo build's target folder, so the next change of cargo's layout fails the bump-rust PR |
| 4107 | A storage read that fails never lets the next write shrink the save: a model property over the player profiles, settings, key bindings, seen tips, the debug view and the offered-crash marker, with the losses it finds fixed |
| 4108 | Every ready-made screen's layout holds as a property over console sizes and row counts, and Profiles and the layout picker no longer run off a small console |
| 4109 | The options skin paints every label whole with its arrows inside the panel, held by a property over generated views, fixing the overflow at labels of 38 cells or more |
| 4110 | The power-cut suite cuts inside recover() and inside the sweep after a restart, and runs every pair of operations on two keys |
| 4111 | A framed panel anywhere draws exactly the unbounded panel cut at the buffer's edge: an oracle property for panel_border, title_plate and nine_slice |
| 4112 (done) | A glyph-buffer fill that misses every item leaves the item list untouched: a property for cut_items |

**Implicit invariants, proved or broken.** Invariants the code relies on but never states, stated as properties, proved where they can be, and fixed where a counterexample was found.

| Ticket | What |
| ------ | ---- |
| 2188 | state_hash marks a skipped field, so SeatInput's pressed, held and released stop sharing one hash, and it takes a word a step in the same break |
| 2189 | Bound every recursion a script can drive: refuse deep returned values and cap call_depth and expression_depth |
| 2190 | Make Pos arithmetic total, lint core's unguarded arithmetic, and test atan2_turn16's bound off one radius |
| 2191 | Check core's stated invariants when saved types load: SimRng's odd increment, Run and Move steps, merged TickRecord runs, SeatInput lists |
| 2192 | State and check the ECS's tick and schedule invariants: a load refuses future ticks, a self-loop gets its own error, a model proptest covers is_new and clamp |
| 2193 | Make the script boundary exact: refuse view integers Rhai truncates, and make Value's Display re-parse as Rhai |
| 2194 | Two equal maps have one state hash, whatever order they iterate in, in an ECS world and in every other state |
| 2427 | Make a keymap consistent and complete: fixed keys leave other actions' lists, and check --target names each layout that leaves a required action with no key |
| 2646 | Quick play never locks players out: rooms with players stay open, room ids don't run out, a long build stamp is welcomed, and a config that admits nobody is refused |
| 2647 | Make room ids never run out: after 65,536 rooms in a director's life, Play answers Busy forever |
| 2648 | Fuzz the internet-facing room wire and director, with a canonical-bytes property and a MAX_SEATS const assert |
| 2649 | Prove room and client agreement against hostile inputs: every Step decodes to what the room stepped with, and every client's hash matches |
| 2650 | Turn lockstep's one-message fuzz into a scripted fuzz of the Exchange, assert its invariants after every event, and let a seat's next hello replace what it claimed to have |
| 2651 | Stop the room wire's 255-byte stamp cut from making the server refuse clients of its own build |
| 3831 | Baked bytes are checked as they are read: an invalid value, one nested too deep and a pack path like ../x are errors, never a panic or an abort |
| 3833 | Fix the atlas padding overflow panic, prove the packer's invariants with a proptest, and give the formats fuzzer a dictionary |
| 3836 | Make Bakeable mean it bakes: five engine kinds fail their bake, 7 are unpinned, a sparse fixture hides a change, and same_in misreports NaN |
| 3837 | Make the fuzz drivers check ADR-0007's 'derived equals source' on every input, not only on fixtures |
| 3841 | Refuse embedded paths that are one file, or no file, on another OS: NFC/NFD twins, Windows reserved names, trailing dots and reserved characters; and a reserved name for the save folder |
| 4028 | Close the float ban's holes: give each floats:false engine crate the disallowed-types the template's rules crate already has |
| 4117 | Make UI text fit its width: cut overflows by one cell when the ellipsis is wide, wrap makes an empty first line on leading spaces, and a line break and a no-break space mean the same in every text path |

### A blind review (2026-12-16)

An outside reviewer read the repository without building it and judged it "well built at the function level and very narrow in what it can do", with "a process that's eating the roadmap". Five agents checked each claim against the code. Most held. Two did not: the 240k lines of tooling include `shuyi-cli`, which ships to game makers (code for this repository alone is about 106k), and the README, not the code, calls free movement, 3D and online play parked, after Nick unparked them on 2026-11-28.

Nick answered the review's advice the same day ([`decisions.md`](decisions.md), 2026-12-16): no person reads or reviews the code; 0.1.0 ships soon, before Shuyi Crew and Shuyi Studio are ready, without its 15 process blockers and the cookbook; and genre coverage waits until Crew and Studio are fully ready. On 2026-12-21 Nick took real time out of that wait: it starts once 0.1.0 is out (D-2026-12-21.3).

**What it makes, said plainly.**

| Ticket | What |
| ------ | ---- |
| 2887 | The README is true: what works today, a row for every crate, how the code is made and checked, and what outside modules may be called; and the home page gets a card for each kind of game |
| 2888 | The book's contents, each guide's top line and its description (and so `llms.txt`) mark a planned guide, so what works today shows at a glance |

**Few lines.** Lines a game writes that every game writes the same.

| Ticket | What |
| ------ | ---- |
| 4041 | eval-grade counts a game's code, test, data and setup lines over its base, file by file, beside `lines_added` |
| 4042 | A tick game's playtest from parts: Snake writes no `TickEntrant` or `TickMeasure` |
| 4043 | `PlaytestPlan::turns`, `BotEntrant` and the solver's `LineBot` in the engine: no hand-built playtest try in the box pusher, the grid template or tic-tac-toe |
| 4123 (done) | A ready-made level select that keeps the furthest level reached: the box pusher's `levels.rs` and `progress.rs` go |
| 4124 (done) | `shuyi::action_set!` and `KeyBindingsScreen::all`: one more action costs a few lines, not 80 |

**First contact.**

| Ticket | What |
| ------ | ---- |
| 2890 (done) | Quick start ends on the engine's one idea at about half its length, and a word budget keeps the book's pages from growing back |
| 2891 | Chapter 2 keeps the view, the frame and the skin, and pictures, text and motion get chapter 11 |
| 4217 | A new game asks for the engine's minimum Rust, not its pin, and CI builds one on it |

### The change feed stopped (2026-12-14)

The game found the change feed nine days old. `pages.yml` had failed on
every push to `main` since #841: `llms.txt` linked an API text file for
`shuyi-guard` that `api-text` never writes. `cargo shuyi changes` then
listed changes the game already had, because it read a pin past the
feed's end as older than the feed.

| Ticket | What |
| ------ | ---- |
| 3955 (done) | The site publishes again: llms.txt links the API text of the crates api-text writes, from one list, and a PR's CI fails when the two disagree |
| 3796 (done) | `shuyi changes` says the feed ends before the game's pin, naming the feed's newest commit, instead of listing old changes as new |

### Where a release publishes (Nick, 2026-11-18)

A tag's release publishes nowhere until the developer picks where (3406,
ADR-0133); each store is an option they turn on.

| Ticket | What |
| ------ | ---- |
| 3321 | A game's tag release can publish to Steam, when the developer turns it on |
| 3322 | A game's tag release can publish to GOG, when the developer turns it on |
| 3323 | A game's tag release can publish to the Epic Games Store, when the developer turns it on |
| 3410 | `shuyi repos` asks where a game's releases publish, nowhere by default, and sets the repository's variables |

### Bevy's homepage

Nick, 2026-10-20 ([`decisions.md`](decisions.md)): "every feature outlined
on Bevy's homepage should be available in Shuyi engine at some point in
the not so distant future", with an ECS that may be optional. The new
tickets come after the MVP and are not parked. Bevy features that were
already parked stay parked until he unparks them. The website he asked
for at the same time is in the MVP above (2801–2806, and 2807 parked).

Each feature on bevy.org (read 2026-10-20), and where it lives:

| Bevy's homepage | Here | State |
| --------------- | ---- | ----- |
| Data driven: an ECS, components as structs, systems as functions, queries, resources, change detection, a parallel scheduler | 2904 (researched: an ECS of our own, ADR-0189), 2107 (`shuyi-ecs`), 2108 (in a game, with an example), 4256 (parallel, with the same hashes). Opt-in; the arena stays the default (ADR-0003 §4) | 0.2.0 (D-2026-12-21.8) |
| 2D renderer: sprite sheets, dynamic texture atlases, cameras, textures, materials | 1123 and 2231 (sprite sheets and clips), 2222 (atlases), 2335–2338 (rotation, shapes, tints and blends, nine-slice), 3282 (draw order), 1120 (cameras), 2327 (materials and a game's shaders) | 2231 and 3282 in the MVP (2026-12-01); 2222 and 2335–2338 after MVP; the rest tier 2 |
| 3D renderer: lights, shadows, cameras, meshes, materials, glTF | 3101–3109 | parked |
| Render graph | 3325 (`shuyi-gpu` over wgpu, not tied to one API; 3034's research done), 2331 (the graph) | parked |
| Animation: skeletal rigs, blending, morph targets, glTF | 1123 and 2231 (clips), 2104 (state machines), 2105 (2D skeletons), 3102 (glTF), 3110 (3D blending and morph targets) | 2231 in the MVP (2026-12-01); the rest tier 2 |
| Cross platform: Windows, macOS, Linux, the web, iOS, Android | 3004 (desktop and the web), 3071 (Linux on Arm), 3015 (mobile) | partial: Windows, Linux, macOS and the web done (3004); 3071 after MVP; 3015 parked |
| UI: layout in the style of flexbox, declared in code or a file | 2329 (layout), 2355 (focus between widgets), 2330 (`.ui.ron`), 2224, 3804 and 2334 (fonts and text off the cell grid) | after MVP |
| Scenes: save and load worlds keeping ids, instances, live reload | 2221; 2169 for the arena | after MVP; 2169 parked |
| Sound | The player every backend shares (cues, variants, fades, streamed music; ADR-0063), on desktop, the web and the Playdate; 2341–2345, 2394 and 2225 (crossfades, groups and ducking, handles and pauses, cue rules, made sounds); 2363 (positional) and 2365 (a beat clock) | partial: the rest after MVP, 2363 and 2365 parked |
| Hot reload of assets | 2220 (every asset kind), 2242 (pictures a backend uploaded), 1124's maps through it | partial: values of every kind (2220) and pictures (2242) done; the rest after MVP |
| Hot reload of code (not on Bevy's homepage; Bevy has it experimentally) | 2905 (researched: a rebuild that replays to the same moment, ADR-0177), 3724 (the desktop), 3725 (the web), 3726 (MCP), 3281 (a data reload that keeps the place), 2145 (scripts) | after MVP |
| Fast compiles | 2009 (measured, gated, a fast setup in the templates; README.md, *Fast compiles*) | done |
| Free and open source, MIT or Apache 2.0 | `LICENSE-MIT`, `LICENSE-APACHE` | done |

The order, after the MVP: 2329 and 2222, then 2355, then 2107, 2108
and 2221 (2904 is done), then 2330, 3724 and 3725.

These are not parked, but they come after the MVP:

- **2202**: dialogue in Yarn Spinner and Ink, beside our `.dlg`.
- **2203**: more image and audio formats as plugins.
- **2204**: an optimized pack format for shipping.
- **2901** (done): research on better images with machine learning.
  It failed, so no separate repository
  ([its result](research/2901-better-images.md)).

### Bevy's game coverage

On 2026-11-28 an audit read Bevy's main branch (0.20.0-dev) that day
and asked which kinds of game Bevy makes that Shuyi can't yet. In
functional Rust lines (no blanks, comments or test folders), Bevy has
about 322,000 across 67 crates and Shuyi about 140,000 across 16, of
which about 63,000 are the CLI and `xtask` tooling. Most of Bevy's
lead is its 3D renderer, its reflection and its ECS; Shuyi has no
reflection by design (ADR-0084). The audit wrote the tickets below for
what no ticket covered. They follow the rules above: real time waits
for the game's launch, 3D stays parked, the rest comes after the MVP.
Research 3236 gained a question on anti-aliasing in the smooth tier.

| Kind of game Bevy makes | Shuyi today | Tickets | State |
| ----------------------- | ----------- | ------- | ----- |
| Board, card and turn tactics games, by mouse and touch | Made today: the grid kit, turn rules, the primary button and touch as a mouse | 2415 (other buttons, shift-click), 2416 (gestures), 2417 (shaped hits) | after MVP |
| Grid arcade in real time (snake) | Made today on `TickSim` (2137, 2739) | 2776 | done; the maze chase open |
| Cellular simulations (falling sand, Life) | Possible today: `TickSim` and painted pictures (2399) | none needed | possible |
| Arcade physics-lite: brick breakers, shooters, bullet hell, pool | No fixed-point numbers or collision yet | 2139, 1122, 2124, 2738, 2158 (round and convex bodies) | 2139 in the MVP (2026-12-01); the rest tier 2 |
| Platformers, top-down adventures, twin-stick and action RPGs | No | 1119–1125, 1127, 3618, 2756–2764, 2157 (poses and parents) | platformers in 0.3.0; the rest after 0.1.0 |
| Fighting games | No | 2756, 2123, 2406, 1147, 2793 (moves, motion inputs) | parked |
| Racing | No | 2795 (a top-down racer), on 1119, 1122, 2335, 2122, 2124, 2158 | parked |
| Tower defense | No | 2796 (on the grid), on 2776's flow fields | parked |
| Idle and incremental games | No | 2794 (time away, done), 2798 (big numbers, an example) | 2798 in 0.2.0 (D-2026-12-31.3) |
| ECS simulations, colony games, rules that react | No ECS yet (chosen: ADR-0189) | 2107, 2108, 2221, 2153 (relations), 2154 (observers), 2155 (states), 2294 (prefabs); 2166 (an event queue) and 2167 (states with enter and exit hooks), for any stage; 2168 (transforms) | 0.2.0 (D-2026-12-21.8) |
| Moddable, data-driven games | Scripts (2101) | 2145, 2156 (script systems), 2146 | after MVP; 2146 parked |
| Skeletal 2D characters that blend, layer and deform | No | 2105, 2134, 2159 (layers, blend spaces), 2160 (mesh deform), 3262 (textured triangles) | parked; 3262 after MVP |
| Vector-looking 2D: shapes, gradients, SVG art | Pixel tier: sprites, rectangles | 2336, 3263 (arcs, gradients, panels), 2293 (more formats, SVG), 3236 | after MVP; smooth tier parked |
| Live minimaps, monitors, portals | No | 3264 (a frame drawn into a picture) | after MVP |
| Text-heavy games: RPG and card text, notebooks, forms | Cell text with colour roles | 2224, 3804, 2334, 3267 (styled spans), 3268 (text areas, tab order), 3265 (tree list), 3266 (grids), 3269 (colour picker), 3270 (eased widgets) | after MVP |
| Sound toys and rhythm practice | Cues, streamed music, made sounds | 2295 (generated sound), 2296 (seek and rate), 2365 | after MVP; 2365 parked |
| Desktop toys and games across windows | No | 3355 | parked: in-house platform |
| Split screen and mobile touch games | No | 2385, 2386, 2406, 3015, 2407 | parked |
| 3D in first and third person, HD-2D | No 3D code | 3101–3112 | 0.4.0: a first small 3D game; HD-2D parked |
| Realistic 3D, open worlds, 3D strategy and shooters | No 3D code | 3115–3123 (levels, materials, lights, baked light, large places, views, output, picking) | parked: 3D |

Tools every game gets from it: 3271 (screenshots the player takes),
3453 (a state browser and an input viewer) and 3454 (more gizmos, hit
outlines, a game's own measurements), after the MVP.

### The second comparison: Unity, Unreal and the 2D engines

Nick, 2026-10-20 ([`decisions.md`](decisions.md)): a comparison with
Bevy 0.20, Godot 4.7, Unity 6, Unreal Engine 5.8, GameMaker, Defold and
Construct 3 looked at features, and at how the engine is built. Its
protections for the code are in the MVP (phase 2). What most 2D games
expect is below, after the MVP and not parked. The rest is parked
(*Parked*, below), and so is the real-time work, until the game
launches.

Some of these close the engine part of a game ticket, so they come when
the game reaches it, whatever their place below: 2339 and 4105 (game#0813,
screen transitions), 2347 and 3215–3217 (game#0250, key names that stand out), 2228
(game#1013, mod tables merged by id; done), 2226, 2253 and 2349
(game#0825, the language option; 2349 done), and 2278 (game#0831, a
language's own pictures; done). 2342 (game#0826, the voices' volume)
is done.

**Seeing what players see:**

| Ticket | What |
| ------ | ---- |
| 2018 (done) | The real window checked in CI under Xvfb, against the raster |
| 2392 (done) | The render card: every frame item and paint, window against raster |
| 2019 (done) | The web build checked in CI in headless Chromium, against the raster |
| 2514 (done) | Frames over time from `frame-png`: a sheet, an APNG or a GIF, and the same from MCP |

**Drawing:**

| Ticket | What |
| ------ | ---- |
| 2333 (done) | Scale modes: integer or fit, one placement for the window and `check --target`, fit drawn sharp |
| 3240 (done) | The player's pick of the picture: sharp pixels or fill the screen, and a short-path game chooses its first scale (after 2333) |
| 3241 | The capture mode compares a filled frame with the raster, in the render jobs (after 2333) |
| 3242 (done) | `check --target` compares each target's scale with the game's `DEFAULT_SCALE` (after 2333) |
| 2336 | Drawn shapes for every game: lines, circles and polygons |
| 2337 (done) | Tints and blend modes on sprites and overlays |
| 2338 (done) | Nine-slice and tiled pictures, and a picture frame for the engine's panels and text boxes |
| 2224 (done) | Proportional fonts: an ADR for text off the cell grid, a font kind of its own, and BMFont read directly |
| 3804 (done) | TTF and OTF baked by the font tools: `font-atlas --px` for cells, and `text-font` for proportional fonts (after 2224) |
| 2334 (done) | Text runs: proportional text placed in pixels with an outline and a shadow, and fonts by id |
| 3296 (done) | Text runs on screen: a text label, a run on the render card, reference pictures, and the book (after 2334) |
| 3297 (done) | The menu's text look: a menu drawn in text runs, off the cell grid (after 2334) |
| 2339 (done) | Screen transition looks: cut and fade, on a veil every painter draws |
| 4105 (done) | Wipe and dissolve transition looks, in a Bayer order (after 2339) |
| 2340 (done) | Frame shake and flash, and the player's settings for reduced motion and flashing |

**Sound:**

| Ticket | What |
| ------ | ---- |
| 2342 (done) | Sound groups as data: a master volume and a volume per group on a loudness curve |
| 2258 (done) | A game's own sound groups in the audio manifest, and a group on a cue |
| 2343 (done) | Ducking: a group lowered while a voice plays |
| 2344 (done) | Looped sounds with handles, owned by the screen that started them |
| 2394 (done) | Sounds paused under a pause menu, and the audio held while the system suspends the game |
| 2345 (done) | Cue rules as data: variants without repeats, random volume, copy caps, minimum gaps and priority |
| 2341 (done) | Music crossfades and fade-ins, with today's fade-out-then-start as the default |
| 2393 | The headless `Speaker` plays two tracks: a crossfade seen in the Harness with its gains and a load delay |
| 2225 (done) | Sound effects from a few numbers (`.sfx.ron`), and menu sounds for new games |
| 2277 (done) | `shuyi sfx`, and Hello, Grid's sounds as `.sfx.ron` files |
| 2853 (done) | The book's box pusher plays a sound on a push and on a win, and chapter 08 says how |
| 2279 (done) | A sound effect's text has LF line ends on every platform: `shuyi sfx --out` writes no CRLF on Windows |

**Text and languages:**

| Ticket | What |
| ------ | ---- |
| 2350 (done) | The font atlas keeps the characters the text uses, and `shuyi check` fails on text it can't draw |
| 2351 | Built-in English for the engine's own text keys, which a game's text overrides |
| 2226 (done) | Language tags in BCP 47, a fallback chain per key, and a source language the game declares |
| 2348 (done) | Messages that choose their words: plural, ordinal and select in a subset of ICU MessageFormat |
| 3218 (done) | Typed text arguments: screen text and tips choose their words |
| 2261 (done) | Messages checked when the languages load, and missing forms in `lang-status` |
| 2253 (done) | Picking the game's language that fits the system's languages |
| 2349 (done) | The player's language: a setting per profile, an options row, the system's languages at first start |
| 2278 (done) | A language's own copies of files: a pack's `files/`, `localized_path` and `Ctx::localized` (game#0831, after 2349) |
| 2346 (done) | Typing names in any language: letters the font draws, accented pages, the IME in the name box |
| 2353 | A generated pseudo-language and a Harness walk over every screen for cut text |
| 2347 (done) | Styled text: key names that stand out, and colour roles inside a line |
| 2785 (done) | Key names stand out in the template's and Hello, Grid's hints, with a key colour in their palettes (after 2347) |
| 3215 (done) | Key caps: a key's name in text drawn as a key, boxed, bold and with room around it |
| 3216 (done) | A bold face in the font atlas, which key caps draw from (after 3215) |
| 3217 (done) | The cursor's four direction keys as one picture, with key caps on (after 3215) |
| 2354 (done) | A grid cursor: `ListCursor` in two dimensions |
| 2355 | `FocusMap`: the d-pad moves between the widgets of a laid-out screen (after 2329, before 2330) |

**The core:**

| Ticket | What |
| ------ | ---- |
| 2109 (done) | Ease curves in integers, and tweens drawn from the time alone |
| 2114 (done) | RNG helpers: ranges, chances, picks, shuffles, bags, named streams and forks |
| 2115 (done) | Timers in steps or turns |
| 2117 (done) | Eight-way moves with a corner rule, and point-to-point A* in the grid kit |
| 2112 (done) | A level solver: breadth-first search over any `TurnRules` game |
| 2150 (done) | The level solver in the tutorial, the book and the test skill (after 2112) |
| 2113 | Search bots: minimax and MCTS over any `TurnRules` game, sliced by work units (after 2125, 2112 and 3009) |

**Data, saves and versions:**

| Ticket | What |
| ------ | ---- |
| 3045 (done) | Saves that survive a power cut: flushed writes and the last good copy kept |
| 2110 (done) | Save migrations: an opt-in chain of typed steps from older versions (after 4316) |
| 4344 | The engine's own records read their older versions, and one it can't read is kept aside (after 2110) |
| 2111 (done) | Stamped records: the engine, the game and the content that made a record or a save |
| 2228 (done) | `Bundle::versions`: every layer's copy of a file, for loaders that merge layers |
| 2229 (done) | Import settings beside any file and per folder |
| 2571 | `shuyi check` checks the game's import settings files (after 2229) |
| 2230 (done) | JSON tables as a format of a game's own data kinds |
| 3805 (done) | CSV tables as a format of a game's own data kinds (split from 2230) |
| 2515 | `shuyi kinds`: every kind a game registers, with a JSON schema of each format |
| 2516 | References between assets checked, and unused shipped files reported |
| 2517 | Format upgrades: old names warned about, and `shuyi upgrade` rewriting a game's files |
| 2523 | The `shuyi-upgrade` skill: a game moved to a newer engine |
| 2906 (done) | Research: asset memory, what stays resident (`docs/research/2906-asset-memory.md`) |
| 2919 (done) | Research: asset memory, part two: the ADR and the build tickets (ADR-0128) |
| 2907 (done) | Research: one description of a game's types for scripts, scenes, schemas and agents (before 2101 and 2221) |
| 2581 (done) | Scene data derived from the game's state, and one value or its shape read by pointer through the contract (after 2907) |

**Debugging, and agents:**

| Ticket | What |
| ------ | ---- |
| 2116 (done) | Determinism fixtures, the same on x64, ARM64 and wasm32 in CI |
| 2020 (done) | Fuzzing in CI over every registered format: the harness, the formats target and kept inputs replayed on stable |
| 3552 (done) | Fuzzing the pack and the script sandbox, a weekly run that keeps the corpus, and a threat model (after 2020) |
| 2518 (done) | Session records at the platform boundary, played back exactly on the headless backend |
| 2575 (done) | The Harness starts a game from its real `Start`, records it, and plays a session record to any frame |
| 2519 (done) | Session records from real builds, played back by `shuyi run`, `scene` and MCP |
| 3086 | A new game's luck differs on every launch, on the desktop and the web, and a record still replays it |
| 3041 (done) | Log sinks in shipped builds: a log file, and the browser console on the web |
| 3324 (done) | `SHUYI_LOG`: a filter for the log's sinks, by level, category and library |
| 3046 (done) | Crash reports: a panic hook writes a report with the game's record, and the game hears of it at the next start |
| 3094 (done) | The grid template's stage record in its crash reports, given through `BasicGame` (after 3046) |
| 3095 (done) | A panic the game survives is reported, but not offered to the game as a crash (after 3046) |
| 2520 (done) | `shuyi crash` and `replay --crash`: a crash report read, and its record replayed to the panic |
| 3441 (done) | `shuyi crash --symbols`: a crash report's frames named from the debug file kept for its release (after 2520) |
| 2356 | Debug commands, a console to type them, and a command step in the contract and MCP |
| 2357 | Rewind: seek a session to any frame by replaying it headless |
| 2522 (done) | The live link for the web build and for a Steam Deck on the LAN (2521, the link itself, moved into the MVP on 2026-10-24) |
| 2510 (done) | Compiler messages on the traits a game implements |
| 2024 (done) | The other config and views a game builds moved onto constructors (ADR-0039): `shuyi-ui`, `shuyi-platform`, `shuyi-assets`, `shuyi-core` |
| 2025 (done) | The contract's inputs and the game tools' types moved onto constructors (ADR-0039) |
| 2534 (done) | `shuyi lint`: `check-keys`, `check-text` and the rules crate's fence in one answer, with file and line |
| 2543 | The rules crate's fence proved once in CI, `lint` takes `check-keys`' and `check-text`'s findings as data, and it never calls a missing fence clean |
| 2512 (done) | The lines a game's author owns, counted, with a CI cap on the minimal template |
| 2524 (done) | An agent eval of the end goal: tasks as data, a grader through the contract, reference solutions in CI |
| 3421 (done) | The eval's references graded on fresh games: `cargo xtask eval-reference` and an `eval` job in CI |
| 3422 (done) | The eval's tic-tac-toe reference, graded in CI |
| 2525 (done) | Scheduled agent runs of the eval, within a budget Nick sets |
| 2527 | `shuyi soak`: random legal commands, save and reload at every step, and a failure shrunk to a short record |

**The platform, and shipping:**

| Ticket | What |
| ------ | ---- |
| 3042 (done) | Focus on the desktop and the web: held input let go on focus loss, and pads ignored without focus |
| 3093 (done) | A background policy the game sets: paused or muted while its window has no focus (after 3042) |
| 3043 (done) | The web lifecycle: a hidden tab suspends and saves, and a closing page saves |
| 4645 | The player's Mute in background: a row in Options (split from 3043) |
| 3044 (done) | The window opens as it was left: its size and mode kept per computer, and a start size in whole multiples |
| 3314 (done) | The cursor hides when the mouse is still and in fullscreen (split from 3044) |
| 2405 (done) | Mouse and touch for menus and grid maps, split out of parked 1121, never required |
| 2413 (done) | `shuyi-app` reads the mouse and touches: the window's pointer in console pixels (split from 2405) |
| 3053 (done) | Platform facts at run time: the target, quitting, full screen, keyboard, pointer and touch |
| 2778 (done) | The template's title quits only where the game can (after 3053) |
| 3048 (done) | A game's identity in `shuyi.ron`: name, id, version and publisher |
| 3072 (done) | The game's icon in `shuyi.ron`, and the window's icon from it |
| 3049 (done) | The identity in every desktop package: icons, version resources, `Info.plist`, `.desktop` files |
| 3354 | The identity on the web: the page's icons, and its title from `app.name` (split from 3049) |
| 2223 | Credits are the game's: every third-party file covered, and the credits in every build's notices |
| 3050 (done) | Release a game from a tag: every target's package built in CI, a GitHub Release, and itch.io |
| 3052 (done) | The web shell: a download progress bar, and readable errors in place of a black page |
| 4810 | The web page tells a device with touch and no keyboard that the game wants a keyboard or a controller |

**The ecosystem:**

| Ticket | What |
| ------ | ---- |
| 2358 (done) | Modules join a running game: an ADR and a `Module` trait (before 2003) |
| 2372 (done) | A module's debug menu entries, after 2358 |
| 2526 | Outside modules: `shuyi add` of a crate at a version or revision, read with no code run |
| 2809 | An Assets page on the website, with other people's work if Nick says yes |

The order, after the MVP, beside the Bevy tickets above (2220
stays first):

1. What lets the rest be checked: 2514, 2116, 2020, 2524, 2111
   and 2518 (which waits for 2111).
2. What keeps players' data safe, before the game ships on Steam
   (game#0903): 3045, 3042, 3093, 3043, 3041, 3046, 2110
   and 4344.
3. The rest, a group at a time, each in the order of its table. The
   shipping group goes with 3004 (done), and 2112 (done) came before 3009.

### The end goal

Nick, 2026-10-19 ([`decisions.md`](decisions.md)): "it should take less
than an hour to make a wide port range game with basic functionality,
like snake or mario". On 2026-10-20 he put the game first: the
real-time work both of those games need waits until the game launches.
So the end goal has two chains, and each waits for the launch at its
real-time step:

| Game | The chain |
| ---- | --------- |
| Snake | 2511 and 2115 (done), 2114, then 2137 (1119's tick part), then 2739 (the arcade template and a snake example). Unparked on 2026-10-30. The web build works today; the Playdate build needs 3010 |
| A platformer | 2137, then 1119, 1120, 1122, 1123 and 2231, 1124 and 2360 (after 0.1.0, but for 2137, which is done), then 3618 (the controller and its template) and 1127 (the platformer) |

Until then, the agent eval (2524, 2525) measures the end goal on
turn-based games, and 2511 and 2512 keep the lines a game's author owns
few.

On 2026-10-30 Nick unparked the demo chain alone ("we need better
demos", [`decisions.md`](decisions.md)): the game's needs from the
engine were met, and hello-grid is too small to show what the engine
does. The order, after the game's own requests:

1. 2115 (timers, done), with 2114 (random helpers) beside it;
2. 2137, 1119's tick part split out of it: `TickSim`, records that
   replay, and `TickDriver` with its input latch;
3. 2739: the arcade template part and snake, on Pages;
4. 2776: the maze chase, on Pages;
5. 2572, the maze chase's eval task, once the eval (2524, 3421) is done;
6. 2562, the A/B against Bevy, after 2572 and 2525, and after Nick says
   what it may spend;
7. 3432, the blind benchmark: fresh agents in empty folders get one line
   and an engine's link, Shuyi against Bevy, Godot and no engine named
   (2026-11-25, [`decisions.md`](decisions.md)), then 3433, the
   follow-up prompts to the full design.

On 2026-11-03 Nick added Bad Apple and DOOM after the maze chase, open
([`decisions.md`](decisions.md)): "anything that can display graphics
must run Bad Apple and anything that can run video game logic must be
able to run DOOM". The order:

1. 2399 (pictures a skin paints at run time), 2248 (one-bit
   flipbooks), 2249 (sounds made at run time) and 3092 (files dropped on
   the window), in any order;
2. 2779: the flipbook player, the Bad Apple test, on Pages and the
   Playdate;
3. 2780: DOOM on the desktop, in its own GPL repository,
   `ibasho-corp/shuyi-doom`, after 2137;
4. 2781 (DOOM's demos replayed through the engine), 2782 (DOOM in the
   browser) and 2783 (DOOM on the Playdate). DOOM's music, 2784, is
   parked with MIDI.

The rest of real time starts once 0.1.0 is out, 1119 among it (now
fixed-point numbers and the entity arena, after 2137; D-2026-12-21.3). The small games of the gallery (2736–2738) and the roguelike
(2735) are the eval's reference answers once they are unparked.

### From the audit and retro of 2026-12-21

A hundred agents audited the engine, its tools, its docs, its backlog and
PRs #949–#1109. What they found:
- the product works, and about half of the coded work since December went
  to the repository's own tools and checks;
- several checks say OK when a player would not;
- a stranger's first hour has dead ends, from the install line to the
  book's second step;
- some jobs went on after they had done their work: the sound gate, the
  conflict predictor, the reader of CI's shell commands;
- nothing yet compares an agent's game made with Shuyi against one made
  without it.

Of these, the release waits for 4247 to 4250, split out of 2005, and
3747. It also waits for 3079, quad-snd's removal (D-2026-12-21.2).

**What a player or a maker meets:**

| Ticket | What |
| ------ | ---- |
| 2435 | Going full screen no longer also chooses a menu row, a controller player sees no mouse arrow, and the quote, slash and backquote keys work in a browser |
| 4156 | A correct Dutch, Czech or Swedish translation loads, a player's own language wins over a close one, and a French apostrophe that hides a value is named |
| 4157 | A maker puts a PNG in the game's files and draws it with one import and one call, as a short tested book section shows |
| 4158 | A menu opened over a stage always covers it, and a game never has to seal a buffer by hand |
| 4159 | A game puts Options in its pause menu with one line, and the pause and the end of a run stand out from the screen under them |
| 4160 (done) | A player who closes the window, quits from the menu or runs low on battery keeps their progress, because the screen that holds it is told to save |
| 4161 (done) | A game that adds one setting saves only that one, and never forgets a player's volume, language or other engine setting |
| 4162 (done) | A small game adds a setting, a font or a color theme without rewriting how it starts (after 4161) |
| 4163 (done) | A game made with `shuyi new` gets a second language by adding a folder of text, with no Rust changed |
| 4083 | A new game opens on a menu that the mouse and the keys both work, with pause, options, key bindings, credits and the end of a run already wired; Snake, Trails and the box pusher too |
| 4080 | A player of a new game can rebind its six default moves: the Key bindings screen lists them, where today it opens empty |
| 4317 | Real-time games move evenly on a 60 Hz screen: each steady frame runs exactly one step |
| 4318 | A grid game gets engine calls for editing and saving a tile set, walking a map's cells, turning, and stepping toward a goal over ground with costs |
| 4319 (done) | Three core helpers answer unusual values sensibly: a state hash that fails says so, odds above 100% always succeed, and a timer of 0 fires on the next step |
| 4320 | Maps made from noise share no fixed dots between seeds, and more octaves no longer flatten a short period |
| 4315 | An engine update can't quietly stop a player's save from loading: the saved text of the random generator, timers, quests, story and records is pinned by tests |
| 4316 (done) | A game reads and writes a typed save with one call each, never writes over a save it couldn't read, and has a test that catches a changed form |
| 3855 | A damaged or missing file is an error that names it, never an empty file, and animations, fonts and atlases read every picture format the game turned on |
| 3856 | A game's own rules for its data tables run whenever the file is read, so a bad value is shown at its line and a reload keeps the last good one |
| 2653 | An online game joins a server's room with one type from shuyi-net, which handles the hello, the wait when rooms are full, the resync and the leaving |
| 4164 | In any real-time game, a press made a little too early or too late still counts (split off 2434; after 0.1.0, with the action kit) |
| 4256 | An ECS game's systems that share nothing run on several threads, with the same result as one by one (split off 2108) |
| 3389 | In the browser, music keeps playing while a slow frame or a loading level holds the page (a recording first shows whether it cuts today) |

**Tools that tell the truth:**

| Ticket | What |
| ------ | ---- |
| 4070 | When a game crashes while an agent plays it with a tool, the tool says what broke, where and on which frame, instead of printing nothing |
| 4071 (done) | Asking `shuyi docs` in plain words (a health bar, gravity, an inventory) finds the right guide, module or skill, or says the engine can't do it yet |
| 4072 (done) | `shuyi docs --read` opens the page, the section or the example's code that a search found, so nobody digs in the engine's source |
| 4413 (done) | An agent starts from a docs index of about 2,500 tokens and fetches one topic at a time, and a topic that grows too big is split |
| 4414 | A new game's agent searches the docs first and is never sent to one file of 100,000 tokens, and the eval counts what it read before its first edit |
| 4073 (done) | `check` draws every screen a game lists and names all its missing words at once, before a player opens the screen and it crashes |
| 4074 | An agent's tool call can't start a program from a downloaded folder the person never opened |
| 4075 | A failed tool call names the wrong field, or the broken file and its line, instead of blaming another format or the folder's permissions |
| 4076 (done) | A release web export works on a Windows PC whose `PATH` leads `wasm-opt` to the wrong library, and one that fails says why before it compiles the game, as `doctor` does |
| 4809 | A debug package is named `-debug`, in a folder of its own, so nobody ships one by mistake |
| 4077 (done) | `shuyi bake --audio` can no longer delete a maker's own files: it empties only a folder an earlier bake made, and only once its arguments are right |
| 4078 | When a game's rules crash or never end a turn, `playtest`, `autobalance` and `replay` name the seed and the place, in place of dying or hanging |
| 4079 | A playtest no longer says a game passed when most tries never got there, or when no try was played |
| 4081 | `verify --complete` passes a game only when a play really paused it, opened its settings and credits, and heard its music and sounds |
| 4082 | A misspelt sound or music cue is found by `shuyi lint` with the name that was meant, and no longer crashes a debug game or goes silent without a word |
| 4084 | A game's weekly engine-changes issue shows every break, migration and behaviour change first and in whole sentences, however long the week's API list is |
| 4085 | A new game's own tests and CI keep passing, and keep telling the truth, when its author adds the first picture, title screen and text |
| 4086 | `shuyi export` and `shuyi bench` never delete a folder of yours that happens to have the name they write under |

**The first hour, the release and the proof:**

| Ticket | What |
| ------ | ---- |
| 4247 (done) | Each crate on crates.io compiles from what was uploaded, so the first `cargo install shuyi-cli` works, and CI builds the packages before release day |
| 4248 (done) | A game maker can read what a 0.1 release may break and what it keeps, and anyone can see how to report a security problem |
| 4249 (done) | A new game uses the released engine version, and `shuyi modules` and `shuyi add` still work on it |
| 4250 (done) | The release is tried from start to end without publishing, so the first real tag isn't its first run |
| 3747 (done) | A new agent's first hour has none of the small failures the first smoke test hit |
| 2897 | A visitor sees a game first, a shared link has a picture, no card claims a feature that isn't built, and the search finds half-typed words |
| 2898 | A newcomer who types the book's box pusher from its pages gets a game that compiles at every step, and every hint in it works |
| 4255 | The pages a maker reads before picking the engine give today's rebuild times, linker and Macs, and a check tells when they go stale |
| 3615 | The first example people see has sprites, animation, music, sounds and a screen effect, made only with engine calls |
| 4257 | A game an agent made gets a score for how it looks, from one picture of all its screens, by a judge that doesn't know who made it |

**The repository's own work, made smaller:**

| Ticket | What |
| ------ | ---- |
| 4251 | CI stops compiling the engine a second time by accident: one test that takes 5 to 7 minutes on each system takes seconds, and the second bench starts at once |
| 4252 | A CI job that failed only because a server didn't answer runs again by itself, once, and about 1,800 lines that checked every download command go |
| 4253 | The check for clashing tickets names only what two tickets really share, and about 3,300 lines of a guess that was right one time in six are gone |
| 4254 | Changing a word in the new-game template no longer changes a file of hashes, so fewer pull requests clash there |

### From the audit of 2026-12-22

Several hundred agents read the whole engine, its tests, its ADRs and its
open tickets for one question: what makes making a game with an agent,
and developing the engine, much faster, and what is written twice. Each
finding was checked by a second agent, and again when its ticket was
written. The same audit corrected about 500 tickets that were open
already. In each table the tickets the audit valued most come first.

**An agent making a game: the MCP server, the CLI, skills, templates and the first hour:**

| Ticket | What |
| ------ | ---- |
| 4501 (done) | playtest and autobalance give each try to the next free thread, so a slow bot is no longer held to a fixed share of the cores |
| 4502 | shuyi check-leaks looks for the game's private English text (private/files/en.ron) and for table text that spans lines |
| 4503 | A game that prints to stdout never hangs or loses an MCP call: no lock on stdout is held while the game runs, and a reply starts its own line |
| 4504 | The MCP server reads a cancel while any call waits on a game: every such call leaves its loop, and a reply wakes it at once |
| 4505 | Codex sees the picture frame_png paints: a tool result with an image carries its answer as text, not as structured content |
| 4506 | replay answers the steps that matter once: a long record's answer is a window of steps, not every step of two equal runs |
| 4507 | playtest and autobalance answer their verdicts and a few tries an entrant, not every try with its record |
| 4508 | MCP's step and start answer the picture of the frame they end on, and start plays a first line of keys: a look at a screen is one call |
| 4509 | The dialogue skill is back under the reading budget, and the docs search finds a section that moved into a skill's references |
| 4510 | A new game and its private repository check text out with LF, so a Windows build has the same content stamp as the others |
| 4511 | The README's and llms.txt's install lines work in one terminal on a bare machine, and CI runs those lines through to a game that runs |
| 4512 | MCP `start` keeps the running game until the new one answers, so a compile error or a wrong argument loses no session |
| 4513 | Research: can a prebuilt program play a folder of Rhai rules and data files, so a script game needs no Rust and no first build |
| 4514 (done) | `shuyi changes` works for a game on a released engine: the change feed learns a release's tag after the fact, and refuses a build older than its newest entry |
| 4516 | A grid game's `check` fails a walled-off goal at once, and its level proof searches on a key without the map |
| 4517 | `shuyi solve --dead-ends` finds a level's soft lock, and `verify --complete` fails a level the solver proves can't be won |
| 4518 | The balance skill's example bots draw their own luck and keep a record of each try, and its autobalance code compiles |
| 4519 | `shuyi playtest --vary` plays the same seeds with several values of one number in a data file, in one call, and writes nothing |
| 4520 | A Blender script that never ends no longer hangs the MCP server: blender has a time limit, answers as a task and can be cancelled |
| 4521 | frame-png --count and --preview start and play the game once, not once per picture |
| 4522 | clip and compare write an APNG when a GIF can't hold the colours, and their refusals name only what they take |
| 4523 | A session or a clip shows a game's fades, shakes and flashes, or its answer says which it dropped |
| 4524 | shuyi repos writes to no private repository that has commits, a failed key change repairs itself, and its report says what isn't there |
| 4525 | shuyi reveal commit prints no digest whose salt it didn't keep, and the salts file and the recipients' ledger are replaced whole |
| 4526 | shuyi reveal prepare reads every source before it empties the old kit, and a failed prepare can be run again |
| 4527 | shuyi private-assets works offline when the pin is already here, and --pin checks the credits of the commit's files, not of what lies in the folder |
| 4528 | A frame with more than 64 spans keeps its outer spans, and every perf answer says when spans were left out |
| 4529 | shuyi crash with no file reads the game's newest crash report, and lists its other reports, logs and sessions with the command that reads each |
| 4530 | An MCP call on a game that stopped making progress ends at a limit, with a problem code and the last frame it reached |
| 4531 | An MCP task is polled soon at first and less often as it runs, so a two-second verify isn't read ten seconds later |
| 4532 | A failed playtest, check or half-played step reaches the agent whole: only an answer with no result is an MCP error, and its text is compact JSON |
| 4533 | A session's events stay whole when the game starts a new run or round: the session keeps the log, not the screen |
| 4534 | A game's host ends when its MCP server dies in the middle of a call, so a killed server leaves no game running |
| 4535 | shuyi mcp install never replaces a file it couldn't read, keeps every backup, and changes only its own lines |
| 4536 | The MCP doctor checks the folder it is asked about, and answers without building the server it is checking |
| 4537 | In an engine worktree the running MCP server answers docs and explain at once, and every call while the worktree would build the same server |
| 4538 | The session's game shows inside the chat: the MCP server ships a page that draws the frame and plays the game's actions, in clients that show MCP Apps |
| 4539 | replay takes a bot's try by its entrant and seed, with no record to copy into a file first |
| 4540 | An answer's frame text leaves out the color layer and the padding unless asked, and a failed scenario shows the frame once |
| 4541 | A session's scene_patch says a shifted list in two changes, and is never much longer than the scene it replaces |
| 4542 | A perf summary names its slowest frames, with each one's parts and longest spans |
| 4543 | run and step name each action the test Harness held back because the top screen doesn't declare it |
| 4544 | An attached step, scene and picture each describe one frame of the build, and a long script or load no longer ends the session |
| 4545 | patch and import read only the files a data file names, so a big folder no longer switches off their check and a patch of play.ron no longer reads target/ |
| 4546 | One patch edits and creates several data files, checked together and written all or none, and an op can test the value it changes |
| 4547 | An error that refuses a name says the right one: every SH2008 lists what it takes, the nearest first, and Is("…") says when to drop the quotes |
| 4548 | One command adds an action or a screen to a game in every file that must name it, or changes nothing |
| 4549 | Each hit of shuyi docs shows the word it was found by, and building the website changes no answer |
| 4550 | shuyi docs answers in one call: the best match carries its section's text, and every hit and link names an address the agent can read |
| 4551 | Every shipped skill has its own size cap, and the skills a first game reads keep their rare parts in files read on demand |
| 4552 | The shuyi-screen skill shows a working menu in code, and docs and the glossary lead to it |
| 4553 | A skill's Worked example section says what its example does: the balance-bots skill stops naming a removed command, and check-skills finds the next one |
| 4554 | `shuyi setup` installs the one Rust a game pins, never runs rustup's installer over a rustup that is there, and `shuyi doctor` downloads nothing |
| 4555 | On Windows' MSVC toolchain, `shuyi doctor` finds a missing linker and lists what `export windows` still needs |
| 4556 | The install scripts say "no release yet" only when there is none, and name the network otherwise |
| 4557 | A new grid game's tests play a map of their own, so its author's first new map fails one test, which says what to write |
| 4558 | The checks every game must pass are one line from `shuyi-cli`, not about 400 copied test lines in the template, the examples and the book |
| 4559 | A new game names its files in one line: the embed, the private layer, the pack, the build stamp and the build script are the engine's |
| 4560 | `verify --complete` checks one part on request, runs `check` as a part, builds the export only when the cheap parts hold, and says what it never looked at |
| 4561 | A passing verify proves something: a scenario fails when the game logged an error, and says so when its expectations held before it played |
| 4562 | The ship bar fails a HUD that is never drawn and a restart that keeps the last run's values |
| 4563 | `verify --rates 30,144` plays each scenario at other frame rates and names the ones whose verdict changes |
| 4564 | Every contract operation's answer is checked against the output schema the MCP server lists, by one checker |
| 4565 | An agent eval's grade always ends: a game that hangs fails the check it hangs in, and the run's record is kept |
| 4566 | An eval run's cargo minutes include the builds the MCP server starts, and its log keeps failed and killed calls |
| 4567 | The eval plays a graded game's own scenarios with `cargo shuyi verify`, and the tic-tac-toe reference's play guide is about tic-tac-toe |
| 4568 | The agent eval can run one task on two engine commits in turn and say whether an agent got faster |
| 4569 | Three short eval tasks start from a finished game and ask for one change: a bigger board, an undo, a planted bug |
| 4570 | The book's last two games, a new grid game and Hello, Grid offer every tool a short-path game has: `compare`, `run --session`, `bake` and the font check |
| 4571 | `shuyi changes` lists the API lines the game's code names, with where, and counts the rest |
| 4572 | `cargo shuyi changes --issue` keeps a game's engine-changes issue, not 100 lines of shell each game copies |
| 4573 (done) | The reusable playtest workflow plays a game's stages in several jobs at once and judges them as one run |
| 4574 | `shuyi changes` sets apart the lines that can't reach this game, searches the strings a line gives, and lists the workarounds a move ends |
| 4575 | A game made by shuyi new takes the template's later fixes with one command, which merges them into the files the game changed |
| 4576 | Codex finds a new game's skills by itself: shuyi new, add and skills write a loader for each in .agents/skills |
| 4577 | frame-png --gallery draws a game's named states in one run and answers one picture of only those that changed |
| 4578 | An agent that reads a chapter through `docs` or as an MCP resource sees the edit the page asks for |
| 4579 | Measure what the debug heap counter costs a parallel playtest, and leave the pool's threads uncounted if it is over a tenth |
| 4581 | A new worktree of a game takes its private files from the main checkout instead of downloading them again |
| 4582 | Cancelling a playtest in a worktree stops that call, not the worktree's MCP server with its running game |
| 4583 | shuyi help <command> prints that command's usage for every command, and the help branches nothing reaches are gone |
| 4584 | The grid stage's own tests and scenarios pass beside another stage, in either order, and CI builds both orders |
| 4585 | `shuyi new` refuses a full folder and a name cargo can't build before it asks anything, and takes the crate's name for a game called 2048 |
| 4586 | Try it and measure: the MCP server builds the game while the agent writes, so `start` waits only for the rest of the build |
| 4587 | `shuyi lint` skips the whole of a generic test helper, and the line count keeps a file named `notice.rs` |
| 4588 | Hello, Grid ends its stage on the engine's `RunOver` and centres its text with the engine's helpers |
| 4589 | A game's tools fail with a typed ToolError: a broken file keeps its code and line, and "not offered" is no text prefix |
| 4590 (done) | A playtest plan adds lines of its own to the report: notes on the stage, and a table worked out from an entrant's tries |
| 4591 | Two agents in one checkout: a second export waits for the first instead of deleting its files, and start says when it waits for another build |
| 4592 (done) | Investigate the debug heap counter's cost when threads allocate at once, and choose a way that keeps a game's tests fast |
| 4593 (done) | `check` and `verify` fail on every data file the engine refuses, also one a game reads itself, and name the file, the key and the line |

**Developing the engine: CI, build, tests, gates and what a session reads:**

| Ticket | What |
| ------ | ---- |
| 4260 | A docs-only push to `main`, the index bot's commit first of all, takes the code jobs' results of the run before it |
| 4261 (done) | The sound gate's Linux and browser recordings start with the others, and a small job judges all four |
| 4262 | A worktree inside the main checkout builds with the same linker flags as the main checkout, so the seed's units match |
| 4263 | Property tests draw the same cases on every pull request, and a weekly job searches new ones |
| 4264 | A push that only merges `main` into a pull request, with no conflict, reuses its last green CI run instead of starting every job again |
| 4265 | A game's tool program leaves out 28 crates it rarely uses: the wizard's prompts, the TTF outlines and the web bridge are shuyi-cli features a new game turns off |
| 4267 | A pull request's mutation shards hold about 10 mutants each and build the dependencies once: about 10 minutes, not 18 |
| 4268 | `cargo xtask ci-jobs --yield` says what each CI job caught that no other did, and CodeQL's Rust analysis is judged by it first |
| 4269 | The flaky ledger sees a job that hung and a test that fails alone on `main`, and no longer counts `reuse` as a flake |
| 4270 | CI jobs that need no engine stop building or formatting it, and check-workflows holds them to it |
| 4271 | CI runs xtask's sound tests and the sound budget's check once, against the branch's own base, and the reuse rule reads the workflows a job calls |
| 4272 | The background trim runs once a day, passes a trimmed worktree without reading its build, and holds cargo's locks while it deletes |
| 4273 | The light xtask is built once per version of its sources, and every worktree's hooks run that copy |
| 4274 | An engine edit no longer recompiles xtask: the commands that need the engine move to a crate above it |
| 4275 | An edit to a Learn page, a skill, the template or an example no longer recompiles shuyi-cli in the engine's checkout |
| 4276 | Each build script watches what its crate embeds and nothing else: an added file is never missed, and a test edit recompiles no library |
| 4277 | The engine's own dev profile is set by measurement: no line tables the linker throws away, and optimized test code in CI where it is faster |
| 4278 | A new worktree's first clippy and first tests compile no third-party crate another worktree has built |
| 4279 | Find out whether all cargo builds on one machine can share one limit on compilers, so parallel worktrees stop running it out of memory |
| 4280 | A failed gate is run again on `origin/main`'s own files, so `the base fails too` is never said of a failure the branch caused |
| 4281 | The command guard's hook ends at its own limit and refuses when its shell fails, and its tests hold both |
| 4282 | The command guard follows `cd -`, `--work-tree` and a wrapper's options, and reads every tool that runs a shell command |
| 4283 | `cargo xtask fix key` gives a CI log the same key as the same failure seen locally |
| 4284 | `cargo xtask gates --only <gate>` runs one gate, and the skill's no-std and modules blocks go |
| 4285 | `cargo xtask golden --bless` names every file it rewrote, and can bless one crate |
| 4286 | `tickets ready --limit 10` prints a short list that says what each ticket opens and whether it needs Nick, and a waiting ticket says when a parked one holds it |
| 4287 | A ticket that one of Nick's decisions holds is never offered as ready: the holds are data, and the ticket lint fails an open ticket that slips past one |
| 4288 | `tickets doubt NNNN` reads the footprints of the tickets it needs, not of all 971, and a footprint finds a path without scanning every tracked file |
| 4289 | Nothing of a ticket is dropped without a word: nested acceptance cases reach the worker, and the ticket lint fails a blank field, an unknown field and a `completed:` that is no date |
| 4290 | `cargo xtask rules <topic>` prints Nick's rules in force from decisions.md, and a rule whose lead is only a label shows its sentence |
| 4291 | The charter every worker gets names its rules one by one, each can be followed as printed, and a rule that is over can't stay in it |
| 4292 | The docs map's *Where to start* has a row for every ticket block and names a section, not a 2,700-line file, and `outline` reads workflows |
| 4293 | The book's CI checks build each game once: `tutorial-tries` step by step, and the exercises in the tutorial's job |
| 4294 | The indexes bot's commit starts no website build, no game watcher and no Scorecard run |
| 4295 | The website's build compiles the engine for the web once for the book's ten steps, through the script CI uses |
| 4296 | The book's steps lock from the root's `Cargo.lock`: 13 kept copies go, and the steps are tested on the versions the engine is tested on |
| 4297 | The changelog groups tickets by today's number blocks, and counts only pull requests as pull requests |
| 4298 | `cargo xtask contract` finds an answer that can now be another type, compares what stands beside a union, and counts from where the branch left main |
| 4299 | shuyi-cli's public API is what a game's tools name: its internal modules leave it, and a new public module needs a reason |
| 4701 (done) | Two PRs that change the tool contract no longer always conflict: only a raise of its version adds a line to `schemas/versions.json` |
| 4702 | The sound gate stops comparing one build with itself, and what served quad-snd alone leaves it |
| 4703 (done) | `cargo xtask set-version 0.1.1` raises the engine's version everywhere at once, and docs/releasing.md says when to run it |
| 4704 (done) | A GitHub Release opens with what it is and how to install it, the first one lists no ticket titles, and the monthly News posts keep their addresses |
| 4705 | CI reuses an earlier run job by job: a merge whose tree its pull request tested, and a push that changes only tests |
| 4706 | One fuzz job builds the fuzz crate once and runs its targets side by side, instead of a job and a build for each target |
| 4707 | One tested script keeps a workflow's GitHub issue: the five copies of find, edit, comment and close call it, and the five planned ones will |
| 4708 | The sound gate's marker search leaves an offset as soon as it can't win, and a test signal is made alone |
| 4709 | One small workflow checks a pull request's title and body on each edit, and the machinery that re-runs CI after a retitle goes |
| 4710 | Measure what dlltool costs a new game's first build on Windows GNU, and use a faster one if it is worth a package |
| 4711 | Five groups of tests stop waiting for, starting and building what they don't check |
| 4712 | The guards that scan test sources read the repository once and miss no test module |
| 4713 | xtask's tests make their git repositories with one fixture, whatever the developer's own git settings |
| 4714 | A golden picture is compared by its pixels, and a failure says how many moved, where, and shows them |
| 4715 | The engine's unsafe code is checked: the Playdate release arm is compiled and linted, each block says why it holds, and Miri runs what it can |
| 4716 | net, sound, guard, xtask and the front door link one integration-test program each, if a trial on net shows it pays |
| 4717 | A `fix claim` the remote refuses says why, and old claims are deleted, so a push's renewal stays as cheap as today |
| 4718 | `check-platform-facts`, `check-links` and `check-bpy` read the tree once |
| 4719 | An ADR's header can't mislead: every crate is governed by an ADR, and no Status line says its tickets are parked |
| 4720 | A weekly job fails when frames or a game's rebuild have grown past a margin since the last release |
| 4721 | An engine crate's checked features are written once, in its manifest: a new feature is two edits in one file |
| 4722 | A sound recording that ended early fails its timing, and one nobody reads repeats nothing |
| 4726 (done) | Before 1.0 a release with a new feature is a minor one, and a patch holds bug fixes alone: the policy, the runbook and the tools say so |
| 4727 (done) | Release 0.1.1: the fixes since 0.1.0 on crates.io, with nothing that breaks a game made on 0.1.0 |
| 4730 (done) | A release can't be planned or tagged while a bug that an earlier release named is still open, unless Nick said so |
| 4740 (done) | Finished tickets run their CI side by side: `shuyi-crew land` pushes each at once, and says when its pull request is ready and when it merged |

**Rules, simulation, bots, replays, saves and scripts:**

| Ticket | What |
| ------ | ---- |
| 4322 (done) | Every script run ends: what a closure does counts against the operation limit, and a script can't sleep |
| 4323 | The level solver takes a bound on the moves left, so a puzzle's far win is found in fewer states and a lost position is dropped |
| 4324 | A pilot that keeps an action held presses it once, so a playtest never plays input no player could give |
| 4325 | The turn planner's beam holds each position once, not once for every order of the same commands |
| 4326 | A playtest check that names a measure no try has, or a band nothing can meet, is said to the reader instead of being judged as if it were right |
| 4327 | A script's own sort and dedup report the closure's error, and no text a script makes depends on the build |
| 4328 | A read-only ECS query is a plain iterator: `for`, `find`, `any` and `single` work, a search stops at its match, and entities are read while it iterates |
| 4329 | A move of the saves to My Games that is cut off part way is finished at the next start, and never hides the old saves |
| 4330 | One copied or damaged file in the save folder no longer stops an export, an import or the deletion of a profile |
| 4331 | A desktop file another program holds for a moment costs the player no save and the run no log, and a failed export leaves no broken file |
| 4332 | A forgotten second copy of a running game never writes its old state over newer saves, on the desktop or in another browser tab |
| 4333 | A debug build's session is on the disk as it is played, so a killed, hung or crashed run leaves a record that plays |
| 4334 | Playing a session record back draws only the frames something reads, if a measurement shows drawing is half the time |
| 4336 | A tick game's record ends with the step that panicked, and Snake and Trails put theirs in a crash report |
| 4337 | A grid game's rules stop on an integer overflow in a release build as they do in a debug one |
| 4338 | `TurnPlay` holds a turn game's play in one field: its state, commands, undo, events and a record that names the command being applied |
| 4339 (done) | A save still loads after an update renames or removes a row it names: a table's row lists its old ids, and a save can keep an id no row has |
| 4340 | The planning bots do a decision's fixed work once: one checked copy a seed, no second score of a stopped copy, and only the beam's states kept |
| 4341 | An ECS query looks no part up that sits at its own place in the walk, and a `Changed` query over a column nothing wrote ends at once |
| 4342 | `Arena::retain` moves a game's shots and enemies and drops the finished ones in one pass |

**What a player sees, hears and touches:**

| Ticket | What |
| ------ | ---- |
| 4165 | Cells of one background are painted as one rectangle a run, and filled and copied a row at a time |
| 4166 (done) | The window and the web canvas ask the GPU only for what a 2D frame uses |
| 4167 (done) | On the web, a browser frame the game isn't due for paints nothing |
| 4168 | A setting saved by a shortcut never saves the Options screen's unkept changes with it, and Discard goes back to what is saved |
| 4169 | The Key bindings screen says so when the new keys couldn't be saved, and every failed save of the engine's own is in the log |
| 4170 | A player is told once when their progress isn't being saved, with no code in the game |
| 4171 | A game paused without focus still takes the files changed on disk, so a hot reload shows beside the editor |
| 4172 | run --watch reloads a short-path game's sounds: a saved .sfx.ron, sound file or audio.ron is heard at its next play |
| 4173 (done) | A web game's screen never goes black while its sounds load: the browser is asked about all of them together, and never about a WAV the engine made |
| 4174 (done) | A sound whose bytes arrive after a web game has started plays from then on, in place of staying silent for the whole run |
| 4175 | A web game's music starts without the browser decoding the whole track first: the release build proves each track and voice clip, and the page compares a checksum |
| 4176 | A voice clip a screen keeps is loaded once: one that fails isn't loaded again each frame, and one that is stopped or said again stays loaded |
| 4177 | However many sound effects play, music and voice lines find a mixer voice, and the least important effect is dropped, not the newest |
| 4178 | A sound that is stopped, cut, paused or resumed ramps over 8 ms, so it doesn't click |
| 4179 | A sound device given up is tried again, and a machine with no sound card isn't asked for one ten times a second |
| 4180 | The headless Speaker holds its music and voice clocks through a suspend, as every real backend does |
| 4181 | The music clock follows the frames the mixer really played, so a slow frame on the web doesn't leave it ahead of the music |
| 4182 | A looped sound has a place: a waterfall or an engine's hum fades and pans as it or the listener moves |
| 4183 | A painted picture keeps the pixels its screen painted, through a fade and when it is removed and put in again |
| 4184 | A picture or a scene many sprites share is compared, hashed and copied once a call, not once a sprite |
| 4185 (done) | Neighbouring sprites of one picture, blend and mask share a draw call and a texture lookup |
| 4186 | The software raster visits only the pixels that land in the picture, fills by rows, and reads an atlas sprite from its page in place |
| 4188 | A picture of a whole map has every tile under any skin, and point_px lands on the tile it names |
| 4189 | A plain range tint gets stronger as its percent rises, a tile about to change gets no outline in either skin, and a slab casts no shadow on itself |
| 4190 | A corner layer with a sheet of its own plays only that sheet's clips and counts its cells in its own picture size |
| 4191 | A tall picture placed on a map tile can stand among the units: it hides the one behind it, and a range's tint doesn't cover it |
| 4192 | Text in cells and text in a proportional font break lines by one rule, and the rule is right for Japanese, Chinese, Korean and French |
| 4193 | check refuses a broken plural or select in a new game's en.ron, with its line |
| 4194 | A key prompt says what is printed on the player's own key, and its words are in the player's language |
| 4195 (done) | A text font falls back to other fonts for a character it lacks, and a frame says which characters no font could draw |
| 4196 | The engine's question, key-choice and name boxes hold their text: a long question wraps, a translated choice stays inside its box, and a refused name says why |
| 4197 | A menu takes a whole frame's pointer and keys in one call, in one order, so no screen can forget the mouse |
| 4198 | The mouse reaches every row of a scrolled list: the wheel scrolls Options, Key bindings and the level select, hover never moves the list, and a run of locked rows doesn't stop the wheel |
| 4199 | The pause menu and the end of a run wear the game's panel frame, and the menu's text look its colours, as every other engine box does |
| 4601 | The dialogue preview shows the line on screen after any reply, keeps its place when the file is saved, and its line box can be corrected with Backspace |
| 4602 | A game ships the FLAC or MP3 decoder only when it turns the format on, with one feature of shuyi for the check and the player |
| 4603 (done) | A slow frame never turns one key press into several moves, and never loses a second tap on the Playdate |
| 4604 | A game update that adds a required action keeps every key and button the player chose, and gives the new action a free one |
| 4605 | A log line repeated every frame is written once with a count, in the crash report, the log file and a tool's answer |
| 4606 | The lines a game logs in the frame that panics reach the crash report, the log file and the console |
| 4607 | Steps played over the live link reach a game that pauses without focus, and each looks its action up as it plays |
| 4608 | An agent attached to a running build reads the backend's own warnings: missing images and glyphs, sound, controllers, hot reload and other threads' panics |
| 4609 | A panic the game's own code caused points at the game's line, not at the engine's |
| 4610 | `Ctx`'s services each have a file of their own under `crates/ui/src/ctx/`, with no change to the public API |
| 4611 | An atlas made again while the game runs is shown whole: its new picture is never drawn with its old map, nor its new map over the old picture |
| 4612 | On the web, a mouse button let go outside the page and a key let go while Cmd is down are let go in the game |
| 4613 | On the web, one click of the wheel scrolls one row and the picture stays sharp at any zoom and display scale |
| 4614 | A game that can't open its window says so in a message box and in its log |
| 4615 | After a crash, a new game's title says so once and opens the folder with the report |
| 4616 | On Windows, Fullscreen fills the monitor the game is on, and the window never ends up off the screen |
| 4617 | A game on the short path turns on key caps and paints the focused row with one builder call each |
| 4618 | A FLAC or MP3 sound effect is decoded once, and a decoded sound holds only its own samples |
| 4619 | Removing or replacing a run-time sound ends its handles in the queue, the player and the Speaker alike, and a long run's Speaker keeps no log |
| 4620 | Uploading a painted picture costs what changed in it, not the whole picture and a copy of it |
| 4621 | A drop over the limits on the Windows window is refused before its files are read, and each refusal is logged with its reason |
| 4622 | Where the frame, a map's tiles and a game's storage are is said by one public type each: `console::Layout`, `glyph::Layout` and `storage::platform` go |
| 4624 | The mixer's golden script is written once, and action_set!'s test drops the hand-written set it was compared with |
| 4625 | A picture not drawn for a while gives its texture back when textures pass a budget, instead of every picture ever drawn staying on the GPU |
| 4626 (done) | A sprite joins an earlier batch of its texture and blend when nothing drawn between them overlaps it |

**Formats, loading and asset tools:**

| Ticket | What |
| ------ | ---- |
| 3857 (done) | A key written twice in a RON map is an error at its second place in every data file, not a value silently lost |
| 3858 | A `.map` draws its pieces in the rows: one character can stand for a terrain and a feature, and a map answers where its hero, goal and boxes are |
| 3859 | A CSV table loads in one pass over its text, and reads as a spreadsheet saves it: TRUE and FALSE, and rows left empty |
| 3860 | A text asset saved with a UTF-8 byte order mark reads like any other, whatever its format |
| 3861 | A map character missing from the legend is one error with its count, and every problem of a .map file the engine finds has a code |
| 3862 | Every problem in a language file, a keymap or a map's header names its own line, read from the parsed RON tree instead of a text search |
| 3863 | A .fnt that Hiero, Littera or AngelCode's tool writes with its usual options loads, as docs/formats.md says |
| 3864 | An optional field is written bare in every data file a game writes in RON: one rule, not one per reader |
| 3865 | Under run --watch, a file that appears reloads what was missing it: a level a list names, or a new file in a folder the game reads |
| 3866 | A stopped shuyi voice make keeps every clip it made, and the voice manifest says what each clip really says |
| 3867 | shuyi voice make loads the speech model once a run, not once a clip |
| 3868 | font-atlas makes an atlas from a font with cells over 8 pixels wide, keeps the picture within 2048 pixels where it can, and finds a named wide font from any folder |
| 3869 | A cast voice needs no recording: shuyi voice makes a speaker's sample from a written description |
| 3870 | shuyi check --sounds measures every cue of a game and names the silent, clipped, late, unbalanced and badly looping ones |
| 3871 | The manifest check accepts a WAV exactly when the player can play it: 24-bit and float files with an extensible header load, and a 64-bit one is refused by name |
| 3872 | Cutting or renaming a source text never stops a game's languages from loading, and lang-status and the written-out-name check stop giving wrong answers |
| 3873 | A player whose region has no pack starts in the nearest pack of their own language, not in English |
| 3875 | A game links only the formats of the asset kinds it loads, if a measurement shows it is worth it |
| 3876 | Every loader's error is ContentErrors, so `?` and `{e}` work on a failed load |
| 3877 | One file over 16 MiB, or one that can't be read, no longer turns off hot reload for the whole game |
| 3878 | A part set's, a sound effect's and a corner recipe's problems name the right line however the file is spelled or laid out |
| 3879 | The RON text tools read every form ron reads, and a merge never cuts a comment or changes a string |
| 3881 | One scanner knows RON's white space, comments, strings and characters: the save bundle's layout and the map writer use `ron_text`'s |
| 3882 | shuyi-assets' tests say each thing once: one set of sample types, one line a format, and tables for the keymap's errors |

**The web build, exports and releases:**

| Ticket | What |
| ------ | ---- |
| 3390 (done) | A short-path game's web release waits for its streamed pack before it loads, instead of failing for good when the pack is late |
| 3391 | After a panic on the web nothing calls into the dead program again: the crash report kept is the game's own, and the music stops |
| 3393 (done) | The Playdate export reads sounds with shuyi-sound, so a short Ogg file ends where it says and an 8- or 24-bit WAV exports |
| 3395 | A web build that can't replace web.dist leaves the last build whole, and the tools' file moves wait out a short Windows hold |
| 3396 | CI fails a PR that grows Hello, Grid's .wasm past a cap in the repository, and the growth since November is accounted for |
| 3397 | Research: which opt-level, LTO and wasm-opt settings give a web release the smallest download at the same frame time |
| 3398 | shuyi web and shuyi export package the program cargo just built, wherever cargo's configuration puts its target folder |
| 3399 | shuyi export says everything that will stop it before it bakes or compiles: the wrong system, every missing tool, a stale file beside the package, a bad web.dist |
| 4802 | One shuyi export makes the copies of several recipients, and CI's export check builds Hello, Grid twice instead of four times |
| 4803 | A security fix reaches every game on the current minor version, even when `main` already holds a break: it ships from a branch at the last release's tag |
| 4804 | A player whose copy of a game is incomplete reads what to do, whole, in the window and in the package's note |
| 4805 | A changed icon, name or publisher always reaches the exported Windows program, and an unchanged icon is never called out of date |
| 4806 | shuyi-cli's export has one way to list a build's crates, one zip reader and one walk for the features it refuses |
| 4904 | `check` refuses `baked` with a target instead of answering ok with no pack looked at, and says which commands prove a target's pack |
| 4808 (done) | An exported desktop game can start without a window: it loads its pack, plays some frames, writes a report and exits |

**Online play:**

| Ticket | What |
| ------ | ---- |
| 2654 (done) | Leaving and playing again can't make a server send a whole round's history every step |
| 2655 | A panic in one room's rules closes that room and names its seed, and the server's other rooms play on |
| 2656 | A player whose link dies silently is told within seconds, on desktop and the web, instead of watching a frozen room |
| 2657 | A room plays every key its player holds or presses: one held before the seat came, and one pressed right after another was let go |
| 2658 | A room's client that falls behind plays the steps it already holds, and is let go only when its game really differs |
| 2659 | A lockstep match under way isn't ended by a stranger's wrong hello, and an end that stops closes its links so nobody waits for it |
| 2660 | A lockstep match goes on from its saved record after every player has closed the game |
| 2661 | shuyi-server's connection deadlines are tested on a paused clock, and a player cut for a text message gives its seat back at once |
| 2662 | A desktop game connects and hears a close as the web's does: the same URLs, the same close codes, and the server's next address when the first hangs |
| 2663 | shuyi-server has a testing feature: a server on a free port and a WebSocket client that every server test uses |

**The book and the website:**

| Ticket | What |
| ------ | ---- |
| 4401 | The plain-text API says what an enum variant's fields mean, and prints code as it is written |
| 4402 | The book's Codespace builds its site from a clean clone: `book-pad` writes the guides and the how-to pages, as the site's build does |
| 4403 | The quick start and step 1 show what the reader's own game does: the true answer, a first change seen as it is saved, and commands that run in PowerShell |
| 4404 | Moon Garden plays from every chapter of the book, beside its data files, as a step's game does |
| 4405 | Sound, fonts and text that chooses its words have headings of their own in the book, so a reader or `docs` lands on them |
| 4406 | The page for people from Godot and Unity has the words they look for first, and says plainly what Shuyi lacks |
| 4407 | After a release, every Learn and API page of the website says it describes `main` and links the released version's docs |
| 4408 | llms.txt gives the problem codes one line instead of 75, and names the skills and the examples before them |
| 4409 | The contract, the formats and every other page a game's agent reads name none of this repository's tickets, and check-links holds them to it |
| 4410 | The book's exercises search levels with the engine's solver, and `TurnRules::outcome` says it is asked at every check |

### A game-vocabulary list (2026-12-20)

Nick, 2026-12-20, of a public list of about 400 game-development terms
in 15 groups (posted on X on 2026-12-13, as vocabulary to hand an agent
so a game looks and feels right): "we need all of this ticketed", after
the MVP. Each term was checked against the open and done tickets: a term
counted as covered only where a ticket's Scope names it, and what was
missing or left to a follow-up that did not exist is below, 83 tickets,
all tier 2. About half of the list is 3D rendering, so most of it waits
on the 3D block (3101-3123). Each ticket's Context lists the terms it
takes; where rival techniques answer one problem (a dozen kinds of
global illumination), a research ticket chooses before anything is
built. The existing tickets whose Out lines sent work to a follow-up now
name it.

**Light, shadow and reflection in 3D.** Lighting; Shadows & Occlusion;
Reflections. Already planned: directional, point and spot lights, shadow
maps and cascades, cookies, a sky and fog (3103, 3104, 3117); lightmaps,
probes and image-based light that another tool baked (3118); baked
occlusion (3116); ambient occlusion and screen-space reflections as
named effects with no method (3121); a light cycle (2369).

| Ticket | What |
| ------ | ---- |
| 3125 | 3D lights in physical units |
| 3126 | 3D area lights and shaped lights |
| 3127 | 3D shadow quality |
| 3128 | 3D ambient occlusion with a named method |
| 3129 | Many lights in a 3D view |
| 3130 | A physical sky in 3D views |
| 3131 | The sky lights a 3D scene |
| 3132 | `shuyi bake` computes 3D lightmaps and probes |
| 3133 | 3D reflection probes |
| 3134 | Planar reflections in 3D |
| 3135 | Better screen-space reflections in 3D |
| 3151 | Volumes of air in 3D |

**The picture in 3D: exposure, lenses, the camera and time.**
Post-Processing & Camera; Anti-Aliasing & Upscaling. Already planned:
HDR with ACES and AgX, MSAA and FXAA, motion blur by the camera,
chromatic aberration (3121); bloom, vignette, depth of field and a
grading matrix (3104, ADR-0011 §7).

| Ticket | What |
| ------ | ---- |
| 3124 | Research: the 3D painter on wgpu |
| 3136 | 3D exposure and grading |
| 3137 | 3D lens effects |
| 3138 | A physical camera for 3D views |
| 3139 | 3D camera shake |
| 3140 | Temporal rendering in 3D |
| 3141 | Dynamic resolution and upscaling in 3D |

**Surfaces and geometry in 3D.** Materials & Surfaces; Geometry &
Detail; Performance (the streaming part). Already planned:
metallic-roughness materials, normal and occlusion maps (3116); decals
and a game's own material functions (3123); culling to the camera,
levels of detail, instances and chunks (3119); billboards (3103).

| Ticket | What |
| ------ | ---- |
| 3142 | More physically based materials in 3D |
| 3143 | Depth and fine detail on 3D surfaces |
| 3144 | Layered 3D materials |
| 3145 | Light through 3D surfaces |
| 3146 | Weather and age on 3D surfaces |
| 3147 | More 3D decals |
| 3148 | Occlusion culling in 3D |
| 3149 | Levels of detail made for you in 3D |
| 3150 | 3D textures streamed by need |

**Air, water, ground and growth in 3D.** Atmosphere & Sky; Water;
Foliage & Nature; World Building (3D).

| Ticket | What |
| ------ | ---- |
| 3152 | Particles in a 3D view |
| 3153 | A 3D water surface |
| 3154 | Under and through 3D water |
| 3155 | 3D terrain |
| 3156 | Curves in 3D and what follows them |
| 3168 | Wind moves 3D foliage |

**Characters and physics in 3D.** Animation & Characters; VFX & Physics
(3D). Already planned: skeletons and clips from glTF, several clips
mixed, bone masks and morph targets (3102, 3110); collision and a
character mover (3105).

| Ticket | What |
| ------ | ---- |
| 3157 | A 3D animation graph |
| 3158 | Inverse kinematics on 3D skeletons |
| 3159 | Root motion in 3D |
| 3160 | 3D animation retargeting |
| 3161 | 3D rigid bodies |
| 3162 | 3D ragdolls and physical animation |
| 3163 | 3D vehicles |
| 3164 | 3D destruction |
| 3165 | 3D cloth, soft bodies and hair |
| 3166 | 3D facial animation |
| 3167 | Positional sound in 3D |

**Animation, particles and physics in 2D.** Animation & Characters; VFX
& Physics (2D). Already planned: skeletal rigs, states, cross-fades,
layers and blend spaces (2105, 2104, 2134, 2159); procedural bodies and
limbs (2701-2703); particles (2103); rigid bodies over rapier2d (1128);
juice presets (4104).

| Ticket | What |
| ------ | ---- |
| 4301 | Inverse kinematics on 2D bone rigs |
| 4302 | Root motion for 2D bone clips |
| 4303 | Secondary motion on 2D bones |
| 4304 | 2D cloth and soft bodies |
| 4305 | 2D ragdolls |
| 4306 | 2D destruction |
| 4307 | 2D vehicles on shuyi-physics |
| 4309 | Effects as a stack of modules |
| 4310 | 2D fluids on a grid |

**Light, sky, water and screen effects in 2D.** The 2D side of Lighting,
Atmosphere, Water and Post-Processing. Already planned: 2D lights and
normal maps (2328), screen effects (2326, 3237), weather ambiences
(2370), a game's own passes (2327); ripples and a shore sheen are done
(4127).

| Ticket | What |
| ------ | ---- |
| 4138 | A 2D sky that follows the clock |
| 4139 | 2D water and warped air |
| 4140 | More 2D screen effects |
| 4313 | Wind as one value |

**Worlds.** World Building; Foliage & Nature (placing things). Already
planned: level generators (2119), 2D curves (2122), map levels streamed
(3343), scenes and prefabs (2221); noise is done (2118).

| Ticket | What |
| ------ | ---- |
| 4311 | Things scattered by rules |
| 4312 | A level in layers and pieces |

**Game feel.** Game Feel. Already planned: hit stop (2123), shake and
flash (2340), camera follow, lag and look-ahead (1120, 2362), coyote
time and a jump buffer (1127), a fighter's input buffer (2793), rumble
(2408), sequences of tweens (2135), juice presets (4104); easing is done
(2109).

| Ticket | What |
| ------ | ---- |
| 2433 | Analog input that feels right |
| 2434 | Cancel windows: an animation state says which frames let which other states interrupt it (after 4164) |
| 4144 | Squash and stretch |

**Sound.** Audio. Already planned: positional 2D sound (2363), bus
effects with a reverb (3238), a beat and bar clock (2365), sound beds
(3253); ducking and the `sfx` synth are done (2343, 2225).

| Ticket | What |
| ------ | ---- |
| 4145 | Positional sound that moves |
| 4146 | Reverb zones |
| 4147 | Dynamic mixing |
| 4148 | Adaptive music in layers |
| 4149 | Footsteps by surface |
| 4150 | Ambient soundscapes |

**The renderer's speed.** Performance. Already planned: budgets
(ADR-0008 §6, 3342), batching and its counts in CI (3325, 3341), the
frame profiler and GPU frame times (2325, 2382), a render graph for 2D
(2331).

| Ticket | What |
| ------ | ---- |
| 4142 | Shaders ready before they are needed |
| 4143 | Where a frame's GPU time goes |

**Research, each ending in a verdict per term and build tickets.** Ray
Tracing & Path Tracing stays with 2911, whose scope now names every term
of that group. The rest of the list that is too large or too uncertain
to build blind:

| Ticket | What |
| ------ | ---- |
| 2928 | Research: real-time global illumination and many-light sampling |
| 2929 | Research: real displacement in 3D |
| 2930 | Research: GPU-driven 3D rendering |
| 2931 | Research: vendor upscalers and frame generation |
| 2932 | Research: richer character motion |
| 2933 | Research: sound around the head |

**Vocabulary an agent is taught, not a feature.** The list's
art-direction and modelling terms (three-point lighting, composition,
leading lines, kitbashing, trim sheets and their like) are things a
person says, not things an engine draws.

| Ticket | What |
| ------ | ---- |
| 4059 | A shipped skill for how a game looks |
| 4060 | Look lints in the frame lint |
| 4061 | Modelling conventions an agent can follow |

### Requests from Shuyi Crew

Commands Shuyi Crew asks of the engine (`AGENTS.md`, *Sibling
repositories*). Each names its `crew#` ticket, which waits for it.

| Ticket | What |
| --- | --- |
| 4046 (done) | Shuyi Crew's context packs get the ticket and a short charter: `cargo xtask tickets show <NNNN> --json` and `cargo xtask charter` |
| 4047 (done) | Shuyi Crew's context packs get outlines and docs hits: `cargo xtask outline {paths}` and `cargo xtask tickets docs <NNNN>` |
| 4049 (done) | A new game gets `work/` and `decisions/` folders, one file per entry, each with a README saying its format (crew#3709) |
| 4063 (done) | Shuyi Crew can run a course on an engine milestone: `cargo xtask tickets graph --json` lists every open ticket as its graph v1 (crew#0074) |

### Requests from Wurmvor Idle

What the game Wurmvor Idle (`github.com/ibasho-corp/wurmvor-idle`), an
idle game made with `shuyi new`, asked of the engine on 2026-12-19, in
the engine's words. None changes what the game gets.

| Ticket | What |
| --- | --- |
| 2429 (done) | A game may take no controller, and `action_set!` marks an action optional |
| 2430 (done) | The cursor stays shown on a screen the pointer plays, and turns to a hand over what can be clicked |
| 2431 (done) | A held pointer press repeats, a double click is reported, and the sideways wheel is read |
| 2432 | A game may be played with the pointer alone: it says so, its actions need no key, and `check --target` asks the target for a pointer |
| 2894 (done) | A game played on panels, with no stage or map, gets a direction: a `kind` answer and a guide |
| 3386 (done) | A running game is told the wall time it did not step: a suspend, and a frame too late to catch up |
| 3387 (done) | Web saves that last: the page asks to keep its storage, reports its use, and moves to IndexedDB past `localStorage` |
| 3612 (done) | `RandomSource` draws binomial and multinomial counts, in integers, with a frozen bound on its draws |
| 3613 (done) | A turn game keeps a bounded history: `BoundedHistory` drops the oldest commands behind a checkpoint of the live state |
| 3616 (done) | `TimedTurns` drives a turn game's time as one advance command a frame, with hours at once spread over frames (split off 3613) |
| 3614 | `shuyi new --kind idle` writes a game played on panels: a frame with a side menu, a page of cards, a growing big number and time away |
| 3847 (done) | Decimal text in a game's data reads exactly into a scaled integer, `Dec` or the game's own unit type |
| 3848 (done) | Tables of rows keyed by id: a row names a row of another table, checked with file and line, and the rules get dense ids |
| 3849 | A game on the short path bakes its own data kinds into its pack, measured first |
| 3850 (done) | A sheet of equal cells is cut into named pictures by a `sheet.ron` beside it |
| 3851 | A picture's smaller sizes are made with an integer box filter, and drawing picks the closest |
| 3852 (done) | A game reads one sheet of a spreadsheet workbook (XLSX or ODS) as its table, behind a feature |
| 3853 (done) | A RON data file writes a row once over a list, its strings filled per entry, with problems on the template's line |
| 4050 (done) | A playtest reports a measure's p10, p50 and p90 and checks a quantile, and a try may keep no commands |
| 4051 (done) | A play guide says which ship-bar parts its game has none of (a win, a loss, levels, key bindings), with a reason, and its menus may be clicked |
| 4052 (done) | `check-leaks` searches private language packs and tables, and fails a public file byte-equal to a private one |
| 4053 | `art-pick` copies a pick from a person's own bought packs into a game's private files |
| 4054 (done) | `shuyi repos` seeds a private repository that exists with no commit |
| 4055 (done) | A new game's first push carries its `Cargo.lock`, so its first CI run passes |
| 4056 (done) | A new game's `engine-changes` workflow takes the engine's `notify-dependents` dispatch |
| 4057 | A new game gets the supply-chain checks and one `ci-result` check to require |
| 4129 (done) | Messages format numbers and durations by the language pack |
| 4130 (done) | A button widget, a pressable card widget, and a menu item that shows a picture |
| 4131 | A slot grid widget for long lists of one-cell entries |
| 4132 (done) | `PageHost`: pages swap inside a screen whose side menu and header stay |
| 4133 (done) | A pop-up menu opens beside a hit or the pointer |
| 4134 (done) | Every engine screen can be used and left with the pointer alone |
| 4135 (done) | A scroll bar widget: a track, a thumb to drag, arrows that step and a click on the track that pages |
| 4136 | A text field takes the pointer: a click focuses it and places the caret, a drag selects |
| 4241 (done) | `game-green` reads a list of games: those whose green holds a release, and those only reported |

What the same game, now Tarrowby Idle
(`github.com/ibasho-corp/tarrowby-idle`), asked on 2026-12-28:

| Ticket | What |
| --- | --- |
| 2436 (done) | The pointer reports a right click on a hit area as data, with no action bound |
| 3885 | A game's text may be split over several files, each replaced alone |
| 4627 (done) | A game shows fewer frames while its window hasn't the focus (split from 3043) |
| 4628 (done) | The console's background is cleared, not painted as a rectangle over a cleared window |
| 4629 (done) | A frame equal to the last one is shown from a kept texture, as one quad (after 3345) |
| 4630 (done) | The player can turn on a line with the frame rate, in any build |
| 4631 | The frame-rate line shows how long the graphics chip took |
| 4632 (done) | The log of every build says how the run ended, and the next start says when one didn't |
| 4633 (done) | Signing out or shutting the computer down lets a game save, as closing its window does |
| 4598 | A page to translate a game's text line by line, for a person who is not a programmer (after 3885) |
| 4599 | The translation page shows a picture of where a line is used, and sends the work as pull requests (after 4598) |
| 4641 | Text runs draw Chinese: a language names its text fonts, and `text-font` bakes only the characters its text uses (after 4195) |
| 4811 (done) | A web export ships music kept in another folder once, matched by the name it ships under |
| 4812 (done) | A game's export says whether a laptop runs it on the fast graphics chip |

And on 2026-12-30, from a play session:

| Ticket | What |
| --- | --- |
| 4647 (done) | On Windows, a game in full screen never shows an old frame when an overlay opens over it |

What the same game asked on 2026-12-30, to ship on iPhone and then on
Android after its first release. They split 3015, which stays parked, and
nothing else waits for them:

| Ticket | What |
| --- | --- |
| 4817 | Parked: Shuyi export ios puts the web build in a native iPhone app: a web view of our own, the game's files inside it, its icons, launch screen and privacy manifest |
| 4818 | Parked: A phone's shell keeps saves in the app's own files, saves when the player leaves, moves a save in and out as a file, and tells the game its safe area |
| 4819 | A game has a console for tall screens beside its wide one, and check says where a phone's text or touch areas are too small |
| 4820 | A list follows the finger that drags it and runs on after a flick, and a long press shows what a mouse sees by resting |
| 4821 | Parked: Shuyi export ios signs the app and sends it to TestFlight, from a run started by hand or by a tag |
| 4822 | Parked: Shuyi export android puts the web build in a native Android app, signed and ready for Google Play |
| 4823 | Parked: A game asks the system for a notification at a later time and for a light tap of the phone's motor, and permission is asked at the first use |

And on 2027-01-02, from a playtest of its web build on an iPad:

| Ticket | What |
| --- | --- |
| 4825 | A web game's sound comes back after the device's screen was off |
| 4826 | A web game can ask for the screen to stay on while it is played |

### Requests from the game

The engine parts of the game's open tickets, split off by game ticket
1157 (2026-10-19). Each names its game ticket, and that game ticket
waits for it (`engine#NNNN` in its `blocked_by`). 2304 and 2305 are
small and hold up the game's Chapter 1 playtest fixes, so they come
first, before the MVP's tickets above (they are part of the MVP:
parity with what the game needs). The rest come when the game reaches
them.

| Ticket | What | For |
| ------ | ---- | --- |
| 2304 (done) | The grid scene says where the map goes on past the view; the grid skins let a game paint over the units and under the cursor | game#0449 |
| 2305 (done) | The text box paints narration from the left when the game asks | game#0740 |
| 2301 (done) | Wide glyphs: two cells in the glyph buffer, from a wide font in the atlas | game#0236 |
| 2252 (done) | The text checks measure with the font atlas's wide glyphs, and a reloaded atlas changes the frame's widths | 2301 |
| 2302 (done) | Line breaking for text without spaces, and a report of translated text too long for its place | game#0237 |
| 2303 (done) | Wide glyph sets per language, widths by language, Chinese line breaking | game#0239 |
| 2254 (done) | A source language names its wide set and its punctuation's width, as a pack's `lang.ron` does | 2303 |
| 2207 (done) | Bundle layers from outside the binary: files handed in at run time, a folder on disk | game#1012, game#1014 |
| 2101 (done) | A deterministic, sandboxed script runtime: the `shuyi-script` module, and the ADR choosing its language | game#1017 |
| 2102 | The `shuyi-script` module's example | 2101 |
| 2125 (done) | A rollout bot: `Determinize`, and flat Monte Carlo on copies that never see the luck to come (split out of 2113) | game#0506 |
| 2126 (done) | A playtest runner: K tries of each named bot, the game's measures, pass bands as data, `shuyi playtest` | game#0506 |
| 2127 (done) | An autobalance search: the game's knobs change a stage, never the bots, until every bot is in its band (after 2126) | game#0509 |
| 2128 (done) | A turn planner: a bot that plans its side's whole turn, several commands deep, on determinized copies (after 2125) | game#0506 |
| 2129 (done) | Playtest targets by tier: success rules, a band per tier, floors and median comparisons in one file | game#1180 |
| 2130 (done) | Weighted features: a bot's score as named counts times weights from a file, and personas as data | game#1180 |
| 2131 (done) | Threat areas in the tactics kit: what each piece can strike next turn, the danger at a tile, walking distance to goals | game#1180 |
| 2132 (done) | A planner's candidate order: each piece's best strike first, advances and holds, the end of the turn kept (after 2131) | game#1180 |
| 2532 (done) | `shuyi playtest` plays the game's entrants itself: every core, a stage or each, chosen entrants, time per try | game#1180 |
| 2533 (done) | `shuyi playtest` keeps a history: `was …` lines and summary lines from named measures (after 2532) | game#1180 |
| 2021 (done) | A reusable playtest workflow; the grid template calls it (after 2532 and 2533) | game#1180 |
| 2541 (done) | `shuyi autobalance`: the search for a game's stage on every core, a time limit, the stage written back (after 2532) | game#1183 |
| 2133 (done) | The bots' data made alike: settings that refuse unknown fields, one band distance, a seed for an entrant's bots, personas in an ADR | 2125–2130 |
| 2544 (done) | One operation plays a game's bots: `bots` folded into `playtest` (after 2532 and 2533) | 2126 |
| 2540 (done) | `frame-png` scripts wind the crank: a `--crank DEGREES` step beside `--keys`, `--pad` and `--wait` | game#1182 |

The playtest bots (2125–2128, 2026-10-21) are on the game's Act 1
critical path: its persona bots (game#0506) and autobalance
(game#0509) wait for them, and every Act 1 battle is balanced with
them. 2128 came from game#0506's first real battle: one command at a
time, the personas couldn't coordinate their pieces and stalled. So they come with 2304 and 2305, ahead of the MVP's tickets.
2125 and 2126 wait for nothing and can run side by side; 2127 follows
2126. They run on a PC and don't wait for slicing (3009): its first
real user is the game's enemy AI on the Playdate (game#1051).

2129–2132, 2532, 2533 and 2021 (2026-10-22) move what game#0506 had
to write itself into the engine, so a game gets playtest personas and a
playtest command out of the box (Nick, 2026-10-22, after game#0506
merged): targets by tier, weighted scoring, a tactics bot's threat
areas and candidate order, the command's threads, history and summary,
and a CI workflow. None holds up the game, which plays with its own
code meanwhile (game#1180 moves onto them). 2129, 2130, 2131 and 2532
wait for nothing and can run side by side; 2132 follows 2131, 2533
follows 2532, 2021 follows both. 2541 (2026-10-22, from the game's
retro of its last 50 PRs) does the same for autobalance before the game
writes its own command: it follows 2532 and shares its thread pool.

2133 and 2544 (2026-10-22) come from a retro of the PRs that built the
bots and the playtest command: 2133 evens out what seven tickets left
between the bots' modules and waits for nothing; 2544 folds the older
`bots` operation into `playtest` once 2532 and 2533 have reshaped it.
2540 is the game's: its Playdate screens behind the crank (game#1039)
have a workaround in the game until it lands.

### Friction from the game

Game ticket 1153 (2026-10-19) measured the game's biggest screens
against what they should take with a good engine (game ADR-0092, its
`docs/engine/friction.md`). What it found the engine missing, ranked
there by ratio × how many screens shrink. None of it holds up the game:
the game ships with its own code meanwhile, and its follow-up ticket
deletes that code once the engine has the piece.

| Ticket | What | For |
| ------ | ---- | --- |
| 2307 (done) | A list cursor with wrap, disabled rows and a scroll window, under the menu | game#1160 |
| 2306 (done) | A screen hands a result to the one below when it pops; covered and uncovered hooks | game#1158, game#1159 |
| 2208 (done) | A folder loader on the bundle | game#1169 |
| 2312 (done) | A frame time you can trust, a clock a held key speeds up, the text box's Confirm step | game#1166 |
| 2311 (done) | Glyph drawing helpers: a titled box, a meter, text centred or cut | game#1165 |
| 2309 (done) | A question widget | game#1163 |
| 2310 (done) | A player profiles screen and a name entry widget | game#1164 |
| 2308 (done) | Menu items carry a value; labels are text keys | game#1162 |
| 2313 (done) | The kit's grid skin: zoom, a held walk speed, a per-frame painter, glyph-skin styles | game#1167 |
| 2314 (done) | Option rows for an enum setting | game#1168 |
| 2209 (done) | Word wrap in the assets crate, and a fits-its-box check | game#1169 |
| 3028 (done) | The Playdate backend runs the game on a stack of its own | game#1170 |
| 3029 (done) | The audio player for every backend, and Playdate audio | game#1170 |

The sweep also added notes to 3003 (a loading phase), 3010 (the
game's front end as working code to lift) and 3011 (the report a
shipped game keeps, since split out as 3090 by the game's boundary
audit of 2026-11-03).

The game's retro of its last 50 PRs (2026-10-22) added two more, and
notes to 2021 (a push's changed files and a lever script) and 3010
(`pdc` and a big unoptimized ELF):

| Ticket | What | For |
| ------ | ---- | --- |
| 2233 (done) | The bundle's folder loader file by file, as the registry's is, and one all-or-nothing helper | game#1186 |
| 2371 (done) | A one-bit look for the engine's screens and widgets | game#1184 |

The game's boundary audit (2026-11-03) looked for game code that
belongs here, copies what is here, or was left behind by the carve.
Most of what it found is the game's to clean up; these are the pieces
the engine lacks. Each game ticket deletes the game's copy after the
pin moves past its engine ticket:

| Ticket | What | For |
| ------ | ---- | --- |
| 3090 (done) | The Playdate backend's opt-in run report, split out of 3011 | game#1170 |
| 3201 | A credits screen | game#1211 |
| 3202 (done) | A sprite-test debug screen | game#1212 |
| 3203 (done) | The grid kit's skins paint edge arrows and a range outline | game#1213 |
| 3204 (done) | Tests read a frame's text; a game's own Harness keeps the scripts | game#1214 |
| 3205 (done) | A how-many question widget | game#1215 |
| 3206 (done) | A grid viewport, reading-order cycling and walk progress | game#1217 |
| 3207 (done) | The dialogue player's tests cover what the game's copy tests | game#1218 |
| 2243 (done) | Terrain tiles for a tileset as a format | game#1219 |
| 2244 (done) | A public comment-keeping RON editor (from 2517) | game#1220 |
| 2245 (done) | The one-bit bake takes styles, scale, a lift and a rim | game#1221 |
| 2246 (done) | A picture set: named pictures per id | game#1222 |
| 2247 (done) | Loader errors in one call each, across all of shuyi-assets | game#1223 |
| 2578 (done) | `shuyi skills`: write and check a game's copy of the skill pack, and a new game's CI runs the check | game#1224 |
| 2579 (done) | A lint that a screen's draw only paints its view | game#1225 |
| 2580 (done) | Glyph stamping onto a picture, public | game#1226 |
| 4905 | A game's own rule trims a RON file by its entries, and asks a cut list which entries it keeps | game#1401 |

It also added notes to 2109 (game#1228), 2371, 2517, 2544
(game#1240), 3011 and 3049 (game#1229). 3091 (game#1227) is under *After
the releases lined up so far*, and 4905 joined the table on 2026-12-31.

And on 2026-12-31, from an audit of what the game still writes for itself
because the engine lacks it (Nick asked for it that day). 4649 and 4651 save
the most lines and wait for nothing. 3840 and 3876 were widened by the same
audit.

| Ticket | What |
| --- | --- |
| 4649 | A test drives one screen with a rig, and `until` runs frames up to a condition |
| 4650 | A snapshot of part of a frame, and one of its sprites alone |
| 4651 (done) | A game paints a panel once for a color screen and a black and white one, with a pen that takes roles |
| 4652 (done) | A list of rows with aligned columns and a heading, measured in cells (after 4651) |
| 4653 | A page is built in Rust from live values, with the nodes and the painter of a `.ui.ron` (after 2330 and 4652) |
| 3891 (done) | A game's content loads as parts that name what they read: order, skipped checks, steps and reload come from that |
| 3892 | A data row's translatable text is declared once, for the source text and for the lookup |
| 4901 | A game declares its own commands, and `cargo shuyi` parses, documents and runs them |
| 4902 | One command moves a game to another engine release or commit, checks the move, and builds it on a local checkout |

### A frame cap

Nick, 2026-10-19 ([`decisions.md`](decisions.md)): a game runs at most
60 frames a second unless its developer says otherwise, so a simple
game doesn't max out a CPU. Part of the MVP:

| Ticket | What |
| ------ | ---- |
| 2321 (done) | A frame cap: 60 by default, set by the game and the player, working with vsync and VRR, and a request the platform confirms |

### Seeing inside a running game: the debug view

Nick, 2026-10-19 ([`decisions.md`](decisions.md)): see level layouts,
collision bounds and skeletons in real time, in debug mode. The debug
view draws gizmos (outlines, lines, crosses, labels) over the running
game, by channel, from the debug menu. A gizmo is plain data, built
read-only, so a replay with the view on has the same hash as one with
it off. These come after the MVP and need nothing parked:

| Ticket | What |
| ------ | ---- |
| 2315 (done) | Gizmos over the frame, channels on the debug menu, `frame-png --debug`, and the grid kit's layout as the first channel |
| 2316 (done) | In real time: pause, step one frame, slow motion, and a readout of the top screen |
| 3209 (done) | Hello, Grid and the grid template's stage offer the `grid` channel |

The channels for collision (2317), level layouts (2318), skeletons
(2319) and 3D (2320) follow the parked work they draw, and are parked
with it (*Parked*, below).

### Modules and directions

Nick, 2026-10-16 ([`decisions.md`](decisions.md)): a developer sets a
direction and adds modules that don't conflict, and it is obvious what
each piece is built for
([ADR-0009](adr/0009-modules-a-small-default-engine-and-opt-in-crates.md)).

| Ticket | What |
| ------ | ---- |
| 2003 (done) | The `shuyi` crate with a feature per module, module metadata, the catalog by concern, `shuyi modules` and `shuyi add` |
| 2004 (done) | Guides: one per direction, one per move between directions |

Both come before the first module (1128, 1140 or 2701) is built, so it
lands in a place that already works.

### Starting a game: the wizard

Nick, 2026-10-17 ([`decisions.md`](decisions.md)): "some create-react-app
type command with templates", extensible, that asks about perspectives
(several at once, with moves between them), physics, music and export
targets. After the MVP
([ADR-0013](adr/0013-starting-a-game-a-wizard-over-the-catalog-and-templates-made-of-parts.md)).

| Ticket | What |
| ------ | ---- |
| 2501 (done) | Templates as data: `template.ron`, parts, a pure composer behind `shuyi new` |
| 2502 (done) | The wizard's answers from the catalog: `pick` and `question` per concern, a flag per question, parked answers refused, `--id`, `--no-input` |
| 3424 (done) | The wizard's questions as data: `wizard::questions`, `--questions --json` |
| 3425 (done) | The command that makes a game again, printed by `shuyi new`, and the answers kept in `shuyi.ron` under `created_with` |
| 3423 (done) | The wizard's prompts in a terminal, the GitHub and examples questions among them (Nick signs off) |
| 3430 (done) | `shuyi new` asks the save folder's name after the id, prefilled with the id; `--storage` answers it (Nick signs off) |
| 2503 (done) | Several perspectives in one game: a stage each, moves between them, a test that crosses them |
| 2504 | Targets in the wizard: the picked modules' needs checked against each target (with 3017), CI per target (after 3001 and 3004) |
| 2505 | Templates from a folder or git at a revision, no code run, `shuyi template check` and `new` |

The perspective tickets (1122, 1126, 1127) and the first move (1125) each
add their part to the built-in template when they land.

### Export targets: the Steam Deck and the Playdate

Nick, 2026-10-15 ([`decisions.md`](decisions.md)): the game
should run on the Playdate and the Steam Deck. On the Playdate the rules
are 1-bit graphics, a good frame rate, and the d-pad, A, B and the crank
only. Every target has performance budgets
([ADR-0008](adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)).
The tickets, in order:

| Ticket | What |
| ------ | ---- |
| 3001 (done) | Target profiles as data, `shuyi check --target` (screen and text size) |
| 3003 (done) | The platform boundary: `shuyi-platform`, `App::frame`, a headless backend |
| 3002 (done) | Controls fit: each screen's required actions fit the target, or it doesn't ship |
| 3004 (done) | `shuyi export <target>`: Windows, Linux, macOS, the web |
| 3071 | What a package loads, audited against a list per target, and a `linux-arm64` package |
| 3005 (done) | `no_std` core, UI and platform, gated in CI |
| 3008 (done) | Performance budgets: `shuyi bench`, gated in CI |
| 3006 (done) | 1-bit output: patterns per palette role, a check that sides stay distinct |
| 3007 (done) | 1-bit sprites at bake time, hand-drawn overrides per target (after 2204 and 2229) |
| 3009 | Bots think in slices: the frame rate holds, the decision never changes (first user: the game's enemy AI on the Playdate, game#1051) |
| 3012 | Steam Deck target |
| 3013 | Steam Deck on the device: frame times and battery |
| 3010 (done) | The Playdate backend and `shuyi export playdate` |
| 3090 (done) | The Playdate backend's opt-in run report a shipped game keeps (split out of 3011; game#1170 waits on it) |
| 3077 | The Simulator's crash files out of the repository |

3001, 3003 and 3005 are the cheapest early, because each one gets
dearer as code piles up. The game's own Playdate port is still its
ticket 1025, parked until after launch. The other Playdate tickets are
under *After the releases lined up so far*.

### Asset memory: a pack read file by file, and the web's first frame

[ADR-0128](adr/0128-asset-memory-bytes-handed-out-a-pack-read-file-by-file-folders-as-groups.md)
(2919, from 2906's numbers): a Playdate pack over about 6 MB doesn't fit
its heap read whole, against a 40 MB budget, and a web pack over about
12 MB can't arrive before the first frame, against 25 MB. The
game's public assets (0.6 MB packed) fit every budget in every way, so
these come after the game's work, for a game that needs them. 2262, the
one break, is in the MVP above. In order:

| Ticket | What |
| ------ | ---- |
| 2263 (done) | The pack read file by file: its index alone, a check per file, a layer over a source (after 2262) |
| 2265 (done) | The pack lays folders in the order the bake names, and `Bundle::arrived` says when a folder can be read (after 2263) |
| 2267 | A file read from a pack file by file is copied once, a source that holds the pack can lend it, and a folder's files are found by search |
| 3316 (done) | A load in steps counts its units and waits for the platform; the card shows the count |
| 3317 (done) | `shuyi-app` makes a picture's texture when it is first drawn |
| 3318 (done) | The web page fetches the `.wasm` beside the pack and streams the pack in, keeping no copy in JS (after 2265, 3316 and 3317) |

### Follow-ups the backlog audit wrote

On 2026-10-23 Nick asked for the backlog to be checked for work left
between tickets (2027). These are follow-ups that tickets promised
without writing them. Each one comes after the ticket that promised it.
The parked ones are under *Parked* below.

| Ticket | What |
| ------ | ---- |
| 2028 (done) | Each release after the first checked against the last version on crates.io (after 2005 and 2040's complete API catalog) |
| 2029 | Capture plans that play a session record: the real window checked against the raster on a recorded session's frames |
| 2135 | `Sequence` and `Points` in `shuyi_core::ease` (after 2109) |
| 2136 (done) | The motions written by hand moved onto 2109's ease: the grid cursor's pulse, music fades and `Pan` |
| 2234 (done) | JPEG, WebP, QOI and JPEG XL pictures drawn, and FLAC and MP3 sounds played (after 2203) |
| 2275 (done) | FLAC and MP3 tracks streamed by the in-house sound backend (after 2234) |
| 3806 | FLAC and MP3 tracks go round a loop region far into the file by a seek (after 2275) |
| 2235 | Nine-slice frames in a data file, baked in the pack and read by `BasicData` (after 2338) |
| 2236 | Frozen format fixtures: each release's copy read while the version rule covers it |
| 2374 | Eight-way on square maps: the path arrow, steering and an eight-way choice in the grid template (after 2117) |
| 2375 | The log on screen in debug builds: a `log` channel and the console's newest lines (after 2315 and 2356) |
| 2377 | The system's reduced-motion preference as the default of the player's motion setting |
| 2378 (done) | Cue rules, part two: file lengths, copy caps, priority and a voice limit (after 2345) |
| 3419 (done) | `run`'s answer lists the plays the cue rules dropped (after 2345) |
| 2380 | The profiles screen asks the system keyboard for a name (after 2346) |
| 2409 (done) | Mouse and touch on the engine's other widgets and screens, and wheel scrolling (after 2405) |
| 2552 | `shuyi module new`: an outside module's crate, metadata, README and skill (after 2526) |
| 2811 (done) | Animated previews on the website's Examples cards (after 2514 and 2801) |
| 3059 | A one-language build: `shuyi bake --lang` and `shuyi export --lang` (game#1049) |
| 3060 | A debug build's crash report names the session it was recording |
| 3062 | The Fullscreen setting follows the browser's and macOS's own fullscreen controls |

### Follow-ups the skill pack found

On 2026-10-24 the skill pack's worked examples (1134), each run on a game
fresh from `shuyi new`, found these gaps between what the engine does and
what its tools and short path promise.

| Ticket | What |
| ------ | ---- |
| 2556 | One list of a script's step flags: frame-png takes --script, and run, scene and clip take --crank |
| 2557 | `playtest`'s report prints a measure named `turns` once |
| 2558 (done) | import and patch read a short-path game's keymap, English and palette as the game loads them, and the game's own kinds too |
| 2237 | Problem codes on `.dlg` and cinematic errors, and a line on a cinematic's time and shot errors |
| 2773 | Every error of a stage's files names the file with its folder and its code in check: the grid template, Snake and Trails |
| 2383 | A ready-made talk screen: a `.dlg` scene over the screen below, in the engine's text box, with replies |

### The docs audit of 2026-11-25

The last 60 PRs read against the book, the reference docs, the skill
pack and the MCP server. Most kept up; these are the gaps, and the
checks that would have caught them.

| Ticket | What |
| ------ | ---- |
| 3352 | The web build ships a game's FLAC and MP3 music tracks, not only its OGG ones (a bug) |
| 2850 | The book's project starts from the game shuyi new makes today: step 1 is made from the template, not copied by hand |
| 2879 | check-imports reads the book's project, and its steps name the engine through the preludes |
| 2851 | The book says what scales the window, and the glossary gets its missing words |
| 3426 (done) | The MCP `new` tool lists the wizard's questions |
| 3427 | The MCP server's docs and descriptions say what its tools take, and tests keep the docs' lists of operations in step |
| 3428 | The skill pack catches up on sound formats, the audio manifest, the log file, pop-up menus, screen transitions, masks and the ship check |
| 3533 (done) | Each crate's doc names every `pub mod`, checked by `cargo xtask check-docs` |

And so it doesn't drift again, the checks and the process the gaps
showed were missing:

| Ticket | What |
| ------ | ---- |
| 3534 (done) | A docs gate over the changed paths: a contract, template or format change updates the book and the skill pack, or its ticket's `Book:` and `Skills:` lines say why not |
| 3429 (done) | Every flag of an operation's CLI is a field of its input or is listed as the CLI's alone, so MCP gets what the CLI gets |
| 2852 (done) | `cargo xtask check-book` fails a term the book defines that has no glossary row |
| 3535 (done) | The `document` skill names the homes sessions miss, and every retro checks the docs against what merged |

### The website shows the engine at work

On 2026-10-28 Nick asked for pictures in the book, a playground, and a
site that keeps up with the tickets
([`decisions.md`](decisions.md)). Each comes after 2808. On 2026-11-03
the playground's chain (3069, 2814, 2820) moved into phase 2, before
going public, with the one book (2823–2828).

| Ticket | What |
| ------ | ---- |
| 2813 (done) | Pictures in the book: Hello, Grid's shots made by `frame-png`, checked in and tested equal |
| 2815 (done) | The site keeps up with the tickets: feature cards' status from their tickets, and a `Book:` line for a public change |
| 2829 | What changed since your version: a reader who knew an earlier Shuyi sees each page's changes since then (after 2826 and 2005) |
| 2830 | The book's follow-up project: a second, bigger game after the whole book, its plan, and room for a second project (after 2824 and 2825) |
| 2916 (done) | Research: editing a game's Rust code in a web page, what a build server would cost, and whether scripts do the job for free (unparked 2026-11-03) |
| 2837 (done) | The code pad: one Codespace of the book's project, every step built and prebuilt once, opened from each step's page (ADR-0126) |
| 2839 (done) | The book's steps resolve the engine's features alike, so its Codespace builds the engine once, not three times (after 2837) |
| 2838 | Exercises that edit Rust: a command that runs one exercise's check on the step as the reader left it, and the first such exercise (after 2837) |
| 2840 (done) | The book served from its Codespace: the reader follows the book there, and each step's game is rebuilt when its files change (after 2837) |
| 2841 (done) | The step's Rust in the playground's tabs, in the book served from its Codespace (after 2840) |

### Online play: the trails example

On 2026-11-25 Nick chose an online light-trail arena as the next example
([`decisions.md`](decisions.md)): real-time rooms on a server that decides
everything, bots in empty seats, quick play with no accounts, hosted on an
always-free tier. These tickets are unparked; the rest of networking stays
parked below.

| Ticket | What |
| ------ | ---- |
| 2612 (done) | `TickInput` holds eight seats, and a seat's input has a byte form |
| 2613 (done) | `shuyi-net`: the `Transport` trait and an in-memory network |
| 2620 (done) | The in-memory network's seeded faults: loss, duplicates, reordering and delay |
| 2614 (done) | Tick rooms: a server-authoritative room over TickSim with bots in empty seats |
| 2621 (done) | Room client: `RoomClient` follows a room's frames, checks its hash and resyncs |
| 2622 (done) | Rooms keep a seat's input to its game's actions |
| 2615 (done) | Quick play: a black-box director that seats a player in a room with a free seat |
| 2616 (done) | `shuyi-server`: a director's rooms over WebSocket, with TLS, limits, health and a cost guard |
| 2617 (done) | A WebSocket client transport for native games, behind a `net` feature |
| 1142 (done) | WebSocket in the web build through our own JS plugin |
| 2788 (done) | Trails: the example, one player against bots, offline |
| 2789 (done) | Trails' server binary, its room rules and Linux builds from CI |
| 2790 | Trails online: quick play from the title screen on desktop and the web (after 2653) |
| 2791 | The trails server measured at ten full rooms |
| 2618 | Hosting the trails server on Oracle Cloud Always Free (Nick does the account steps) |
| 2619 | Watching the server: an outside uptime and certificate check that tells Nick |
| 2854–2856 | The book's chapter on online play, the skill pack, and hosting your server for free |

### A shared online world: the delve example

On 2026-11-28 Nick chose the example after trails
([`decisions.md`](decisions.md)): *delve*, a first-person dungeon world
drawn in pictures, one shared world for dozens of players, sign-in
through GitHub or Discord, free-text chat with mute and block, on an
always-free host. It starts when trails is built fully, runs on a real
server (2618) and is played from its title screen (2790; D-2026-12-21.7).
It unparks the
crawler and party-RPG pieces it needs (2741–2752) and the message log
(2766); the 3D skin (2753), the single-player crawler example (2754),
its bots (2755) and the rest of networking stay parked. The order:

| Ticket | What |
| ------ | ---- |
| 2741–2752, 2766 | The labyrinth, the view, the 2D skins, the automap, the party, items, making characters, battles, the battle screen, abilities, encounters and drops, shops and services; the message log (unparked) |
| 2797 | Party battles with several players: choosing together, a time to choose, joining and leaving (after 2748) |
| 3272 | A line of free text and the chat panel (after 2766) |
| 3356 | Opening a web address in the player's browser |
| 2631 | A shared world in `shuyi-net`, and its ADR (after trails: 2790, 2791) |
| 2632 | World views: patches and `WorldClient` |
| 2633 | Accounts signed in through a provider, sans-IO |
| 2634 | `shuyi-server` signs players in through GitHub and Discord (after 2616) |
| 2635 | Chat: near, party, world and whisper, mute and block |
| 2636 | `shuyi-server` hosts a shared world, with the operator's command |
| 2637 | A shared world kept on disk |
| 2638 | `shuyi-server` admits players from the countries a game allows (delve: the United States only) |
| 3601 | delve: the world, story, loop and look (Nick signs off the pitch and the loop) |
| 3603 | delve's world rules: places, characters, parties, views, the loop |
| 3602 | delve's pictures |
| 3604 | delve's world rules: battles, items, death, the town |
| 3605 | delve's screens, offline |
| 3606 | `delve-server` and its Linux builds |
| 3607 | delve online: sign-in, chat, mute and block, deleting an account, the privacy page |
| 3608 | The delve server measured at sixty players |
| 3609 | Hosting delve for free (Nick registers the OAuth apps) |
| 2870–2871 | The skill pack and the book's chapter on shared worlds |

### Public demo defenses

On 2026-10-31 Nick asked for a ticket track for countermeasures to
AI-assisted video imitation, demo extraction and reverse engineering
([`decisions.md`](decisions.md)). This is a backlog, not a protection
claim. The web packaging bug (3080) is in the MVP above; the rest below
comes after the MVP. Hosted networking stays parked in the table below.

| Ticket | What |
| ------ | ---- |
| 2912 (done) | Measure footage imitation, package extraction, binary reconstruction and store attribution separately |
| 3081 (done) | Inspect final exports for undeclared files and game-declared forbidden content (after 3080) |
| 3082 (done) | Build named public-demo editions from separate code and content roots (done 2026-11-10) |
| 3304 (done) | The bake takes an edition's content root, so a Playdate edition ships only its own files (done 2026-11-10) |
| 3306 (done) | A Playdate edition's sounds and music come from its content root (done 2026-11-10) |
| 3305 (done) | NOTICES.txt lists the crates of the build as Cargo resolves it, default features included (after 3082; done 2026-11-10) |
| 2816 (done) | Prepare a verifiable public reveal kit from captures and tagged releases (after 2811 and 3050; done 2026-11-13) |
| 2915 (done) | Research capture controls, watermarks and AI-use signals for closed previews |
| 2913 (done) | Test whether human-readable perturbed gameplay clips resist video-to-game imitation (after 2912) |
| 2914 (done) | Test a small protected rules kernel against dynamic AI analysis (after 2912) |
| 2917 (done) | Research: the angles the track had not covered, confirmed at their sources, and the plain statements the book owes (done 2026-11-14; its [report](research/2917-reverse-engineering-angles-not-yet-covered.md) is the source of 3099, 3300, 3301 and 3302) |
| 2918 (done) | Two confirmation notes in 2917's draft ahead of its pass: the Needle takedown row corrected, and 2914's ground restated as the oracle, not its timing (done 2026-11-09) |
| 3099 (done) | Release exports strip their symbols, refuse the debug features, make the crash play-record opt-in and never skip wasm-opt silently (from 2917; done 2026-11-09) |
| 3300 (done) | Desktop and web exports ship a baked pack beside the program, not the files folder as text (from 2917; after 3099; done 2026-11-11) |
| 3303 (done) | Refuse every debug feature in the resolved export build, not the live link alone (done 2026-11-09) |
| 3301 | A store watch: new Steam and itch.io titles matched by name and picture against the reveal kit, with notice templates (from 2917; after 2816) |
| 3302 (done) | Closed builds carry a per-recipient overlay in a signed ledger, a deterrent never proof (from 2917; after 2816 and 3300; done 2026-11-14) |
| 2602 (done) | Host a turn-game preview as bounded actions and pixels, built and tested locally only; no paid hosting until Nick approves its measured cost (unparked 2026-11-23): its worker, a visitor's game in a process of its own (done 2026-11-23) |
| 2609 (done) | The hosted preview's action API: sessions over HTTP, one frame an action, and deadlines (after 2602; done 2026-11-23) |
| 2610 (done) | The hosted preview's quotas: per address, actions and their rate, the game's time, memory and bytes sent; idle and old sessions ended, and the connections at once (after 2609; done 2026-11-23) |
| 2611 | The hosted preview's page, its load test and accessibility review, and a month's cost to host it, for Nick (after 2610) |
| 2093 (done) | Move the research scripts under `tools/research/` to a repository of their own and keep their reports (unparked 2026-11-25; done 2026-11-25) |

### The launch: developers who try it for a weekend

Nick, 2026-11-28: traction after the first release "without overpromising
or getting heat", at little or no cost. A research pass and a heat check
wrote these. Agents prepare facts, kits and checks; Nick writes and posts
every post in his own words. Nobody is pitched or contacted.

| Ticket | What |
| ------ | ---- |
| 2859 | Decide the launch: the channels, the agent-written disclosure, the held crate names, the listings, 7DRL, and what counts as traction |
| 2860 (done) | Traction as a number: stars, issues, views, clones and downloads, collected weekly from before the release |
| 2861 | One honest page: today, not yet, how it is built, where it came from, contributions |
| 2862 | No `shuyi` crate left at 0.0.0 after the release, and each crate's page says what it does (after 2005) |
| 2863 | The demo: an uncut recording of an agent making an original grid puzzle, and the puzzle on the website (after 2005) |
| 2864 | An itch.io tool page kit, for Nick to upload |
| 2865 | The launch-day kit: a fact sheet, a FAQ and one checklist row per channel |
| 2866 | The MCP server in the official MCP Registry from the release job, and the skill pack ready for the plugin directory (after 2005) |
| 2867 | After the launch: the cadence with a stop rule per channel, and the material for Nick's technical post |
| 2868 | Parked: enter 7DRL 2027 with a small original roguelike (if Nick says yes in 2859) |

### What 0.3.0 and 0.4.0 hold

Nick, 2026-12-31 ([`decisions.md`](decisions.md), D-2026-12-31.4 to .8):
more kinds of game in each release and 3D sooner, a side-view exploration
game as 0.3.0's demo, a small 3D game on the Examples page by 0.4.0, and what
an outside review found, at the back. Their rows moved out of the tables
above. The order between the two releases and the Playdate is the session's
reading: the Playdate comes after both.

**0.3.0, in order.** On 2027-01-02 Nick went through both releases feature by
feature ([`decisions.md`](decisions.md), D-2027-01-02.1). First the first hour
(D-2027-01-01.2; what a one-prompt game shows is in
[`research/first-hour.md`](research/first-hour.md)), with the renderer started
at the same time beside it: none of these needs it.

| Ticket | What |
| ------ | ---- |
| 2899 | An agent is no longer told that a moving game can't be built |
| 4918 | A vague prompt, or one that asks for everything, still ends in a first play |
| 2528 | `shuyi web --serve`: the page shows each change by itself |
| 4906 | A new game's first picture is its web page, after one compile, not three |
| 2384 | Music plays, a `.wav` too, and a missing track fails the build |
| 4580 | Every sound in one call, at one loudness |
| 2299 | Sprites from a few lines of text, with stages and colours |
| 4907 | A new game starts light, and `shuyi add ship` brings the strict checks (Nick answers first) |
| 3488 | The agent's loop on a new game: what was asked, and a bounded repair |
| 3439 | `docs` answers with a type's signature |
| 3745 | A new game's agent searches the docs, and reads no source |
| 4658 | A painter for glows, soft discs and turned shapes |
| 4155 | A small shake moves the frame |
| 4104 | One call for a hit: sound, shake, flash and a short stop |
| 4912 | A moving game is aimed or steered with the mouse, recorded and replayed |
| 3628 | `shuyi new --template arena`: a start that is already a moving game |
| 4908 | A picture of any moment: a bot plays until it happens |

The proof comes as soon as that table is done:

| Ticket | What |
| ------ | ---- |
| 2935 | The proof: three runs with Shuyi and three with three.js, seven requests each, faults counted (Nick answers first) |

Then what makes the second hour look, sound and feel better (4347 also needs
4042, of 0.2.0's Snake tickets):

| Ticket | What |
| ------ | ---- |
| 4103 | A bright look, a title font and a wide frame (Nick answers first) |
| 2300 | Twenty starter pictures, nine of them in a new grid game |
| 4102 | A counter, a bar, a key prompt and a feed |
| 4922 | Sliders in the page for a game's numbers |
| 3285 | The debug menu in every new game |
| 4921 | Jump to any moment: the game's scenarios in the debug menu and in the page's address |
| 4347 | A playtest names dull and unfair stretches |
| 4915 | A page to choose sounds from, and several takes of one |
| 4914 | A sound effect in layers: click, body and tail |
| 2272 | Sounds at 22.05, 24, 32 and 48 kHz play as they are |
| 3870 | `check --sounds` names the silent, clipped, late and unbalanced cues |
| 3802 | Tunes from text |
| 4080 | The Key bindings screen works in a new game |
| 3201 | The credits screen |
| 4083 | A new game's title is a menu, with pause, options, keys and credits wired |
| 4311 | Props scattered over a map by rules |
| 4913 | The arena start with shots, levels and a choice |
| 4916 | The cells that a closed line cuts off, in one call |
| 4917 | A jump, a fall and a shadow seen from above |

Then what lets others in, and several agents work:

| Ticket | What |
| ------ | ---- |
| 3354 | The page's icon, title, tagline and card |
| 3357 | `shuyi publish`: one link that stays, and a way back (Nick answers first) |
| 4910 | A link for a friend, while the game runs (Nick answers first) |
| 4909 | An open page says a new version is out |
| 4920 | Player names that are safe to show |
| 4919 | A new moving game comes with online rooms for up to eight (after 2790) |
| 2407 | On-screen controls and phones' browsers (Nick answers first) |
| 3491 | Two agents' additions to one file both survive |
| 3492 | Several agents on one game: one file a feature |
| 4752 | CI times the edits agents make |
| 4923 | A bare cloud machine gets to a playable page |

The renderer, in order, from the release's first day:

| Ticket | What |
| ------ | ---- |
| 3325 | `shuyi-gpu`: our 2D renderer over wgpu, tested with no window |
| 3326 | The window on winit, painted through the new renderer |
| 3327 | Keys, mouse and touch over winit |
| 3328 | The window facts the old backend lacks, on winit |
| 3330 | The web build on the new backend: WebGPU, then WebGL 2 |
| 3331 | The web plugins moved to the new web build |
| 3329 | Typing Chinese, Japanese and Korean on the new backend |
| 3332 | The new backend is the default |
| 3333 | macroquad is removed |

Steam, in order:

| Ticket | What |
| ------ | ---- |
| 3036 | Achievements and stats as data, for any store |
| 3037 | Steam achievements, stats and cloud saves (Nick sets up) |
| 3321 | A game's tag release publishes to Steam (Nick sets up) |

Then movement, collision and the camera:

| Ticket | What |
| ------ | ---- |
| 1122 | Tile collision, boxes, movers and triggers |
| 3610 | The top-down controller, for rooms and walls |
| 1120 | World layers: cameras that follow, and parallax |
| 2124 | Collision queries: casts, overlaps and probes |
| 2362 | The camera's feel: look-ahead, rooms and blends |

Then turned sprites, and Aseprite's and Tiled's files:

| Ticket | What |
| ------ | ---- |
| 2335 | Sprites drawn at any angle |
| 1123 | Aseprite and TexturePacker sheets become clips |
| 1124 | Tiled maps, read and reloaded as the game runs (after 3807) |
| 2232 | A map's objects as the game's own types, from Tiled and LDtk |
| 2274 | A Tiled or LDtk map as a grid game's map |
| 2360 | A tile-layer painter, culled to the camera |

Then lights and particles:

| Ticket | What |
| ------ | ---- |
| 3237 | Screen effect passes as an asset |
| 2328 | 2D lights and normal maps |
| 2103 | Particles as data |

Then this release's demo, a small side-view exploration game, each ticket
as soon as what it needs is in:

| Ticket | What |
| ------ | ---- |
| 2787 | The arcade template part, with `shuyi new`'s question on time |
| 3618 | The platformer controller and its template part |
| 1127 | A two-level platformer, small enough to read whole |
| 2185 | Hits and hurts for tick games |
| 2186 | Shots and their patterns as data |
| 2143 | Foes as state machines |
| 2187 | Waves, encounters and bosses in phases |
| 3619 | cavern: the design, with Nick's sign-off |
| 3620 | cavern: the rooms, walked in plain tiles |
| 3621 | cavern: three abilities, the map and saves (after 3276) |
| 3622 | cavern: foes, hits and health |
| 3623 | cavern: the boss and the end |
| 3624 | cavern: its pictures and sounds |
| 3625 | cavern: light and particles |
| 3626 | cavern: finished, on the website's Examples page |
| 3627 | cavern: on a phone |

**0.4.0, in order.** First 3D, up to a small 3D game on the website's
Examples page:

| Ticket | What |
| ------ | ---- |
| 1121 | Analog sticks as axes, and the pointer in a tick game |
| 3101 | The 3D space in fixed point |
| 3102 | Meshes, materials and skeletons, from glTF |
| 3103 | The 3D view and its software picture |
| 3104 | The 3D painter on the graphics chip |
| 3105 | 3D collision |
| 3106 | 3D cameras: first person and third person |
| 3108 | A small 3D place to walk in, and two templates |
| 3169 | high-tide: a small 3D game with a goal, a win and a loss, on the Examples page |

Then more kinds of game, placed here and still held until Nick says yes
(2735, 2795 and 2796), with what each needs:

| Ticket | What |
| ------ | ---- |
| 2120 | Field of view on a grid |
| 4345 | Caves and other generators from a seed |
| 4346 | Weighted tables as data |
| 2735 | Held: a small roguelike and its template |
| 2122 | Curves in fixed point |
| 2158 | Circles, capsules and polygons as bodies |
| 2795 | Held: a top-down racer |
| 2776 | A maze chase |
| 2796 | Held: a tower defense |

Then the phones, 4817 to 4823, in the table of Wurmvor Idle's requests above.
Then the visual novel, and beside it three kinds of game that are held until
Nick says yes (2736, 2737 and 2738):

| Ticket | What |
| ------ | ---- |
| 4335 | One cursor plays a dialogue scene, for the screen and for tools |
| 3874 | A story that branches |
| 2721 | The visual novel module: a story as turn rules |
| 2722 | Its scene and skin |
| 2723 | Text speed, auto, skip, the backlog and going back |
| 2724 | Saves at any line, the gallery and story checks (after 3276) |
| 2725 | Voices and living characters |
| 2726 | A short visual novel with three endings, and its template |
| 2736 | Held: a match-3 |
| 2737 | Held: a card battle |
| 2738 | Held: a brick-breaker, and the ticket for a vertical shooter |

Then things to carry, to make and to wear, and advanced effects:

| Ticket | What |
| ------ | ---- |
| 4924 | Choose a look before you play |
| 3888 | One file fills several tables of rows |
| 2142 | Stats with modifiers, timed effects, and items in bags |
| 4308 | Particles that bounce, are pulled, and make others |
| 4141 | Particles on the graphics chip |
| 4137 | 2D shadows and more lights |
| 2326 | 3237's effects on the new renderer |
| 2327 | A game's own shaders |

Then what an outside review found in the tools (3763, 4071, 4072, 4413 and
4414, which help an agent find them, keep their places above), and the rest
of the first hour:

| Ticket | What |
| ------ | ---- |
| 3383 | A new game compiles the engine once, not twice |
| 3384 | What a game's dev build should optimize, measured on two cores too |
| 3789 | The MCP tool list's budgets count what a model reads |
| 3788 | A session's answers carry only what is new |
| 4068 | Each group of tools has a published cost |
| 3581 | The prebuilt `shuyi` as the MCP server of a game on a release |
| 4064 | `patch` answers with the errors it brought to the game's other files |
| 3479 | `shuyi monkey`: random actions through every screen |
| 4065 | `shuyi monkey` reports dead actions and silent cues |
| 3481 | A playtest judged against a baseline |
| 3482 | What no playtest try reached, and where tries stalled |
| 3485 | The playtest agent skill |
| 2936 | Research: what agents get from other engines today, and the gaps |
| 4266 | The tools build without the window (after 4906 and 4752) |
| 4515 | A new worktree starts with its build |
| 4911 | The page on the local network, and the exporter's run step |
| 3527 | Nick decides platform and service scope |

**After 0.4.0,** in no order yet. Day and night (2369), Steam's lobbies (1144)
and presence (3055), leaderboards and accounts stay parked:

| Ticket | What |
| ------ | ---- |
| 1128 | Rigid-body physics, optional |
| 2604 | Rollback shown to be cheap before any socket |
| 1147 | Rollback and snapshots online |
| 1141 | Friend rooms by an invite code |
| 1145 | Sessions and lobbies |
| 1146 | A referee server for hidden information |
| 3054 | Parked: leaderboards |
| 1148 | Parked: accounts, matchmaking and ratings |

### After the releases lined up so far: the Playdate

Nick, 2026-12-30 ([`decisions.md`](decisions.md)): the Playdate ships later
than the releases lined up so far, unless a game asks for a piece of it,
and even then the request is questioned. Those releases are:

- **0.2.0:** the tickets that say *For 0.2.0*, black and white art (2245),
  the large number for idle games (2798), what a game's own rule needs of a
  cut list (4905), the ECS (2108) and
  translation (4598, 4599 and 4641);
- **0.3.0 and 0.4.0:** what *What 0.3.0 and 0.4.0 hold* lists, above.

These Playdate and one-bit tickets, which no game asked for, moved out of
the tables above to the milestone `Engine: Playdate`. In order:

| Ticket | What |
| ------ | ---- |
| 3220 | A one-bit game over a pack read file by file draws its pictures, and the frame never reads a file only to throw it away |
| 3315 | The Playdate reads its pack file by file through the SDK's seek and read (after 2263 and 3220) |
| 3073 | `frame-png` on a one-bit target paints sprites from the target's one-bit pictures |
| 3394 | shuyi bench on the Playdate counts the draw the device does: only what changed, and nothing on a still frame |
| 3011 | Playdate on the device: frame times and memory, budgets calibrated |
| 3074 | The Playdate export proves the pack it ships equal to its sources |
| 4801 | The Playdate export works with cargo's target folder on another drive, and a stopped audio bake never leaves a cut track for the next export |
| 3392 | The Playdate loads a game's sounds a slice a callback, as it loads the game, and its run report counts them |
| 3076 | A crash report on the Playdate (after 3046) |
| 3353 | A game on the short path runs on the Playdate, and Snake's Playdate build |
| 4187 | The one-bit partial redraw is right after a language change, and a frame that changed all over is drawn as one region, not fifteen |
| 4623 | Every one-bit pixel test checks the fast renderer and the reference, through one shared drawing helper |
| 3880 | A keymap gives a Playdate's buttons one way, in `targets`: the file's top-level `playdate` table and `KeymapDef::playdate` go |

Six more moved here on 2026-12-31 (D-2026-12-31.2), after the games'
requests for them were questioned:

| Ticket | What | For |
| ------ | ---- | --- |
| 4807 | The Playdate's system menu follows the language the player picks | before game#1170 |
| 3091 | Built-in target profiles readable from a no_std crate | game#1227 |
| 4646 | The one-bit look of Key bindings, Profiles, name entry and the layout picker, each fitting a 50 × 15 console | game#1184 |
| 3290 | The one-bit renderer draws a half-size backdrop at half size, its shades kept | game#1461 |
| 4816 | A Playdate export ships the game's launch image, beside its card and icon | game#1052 |
| 3078 | Voice clips baked for the Playdate | |

## Parked

**On 2026-11-28 Nick unparked 181 of these to tier 2**, parity with the
other engines ([`decisions.md`](decisions.md), *the tiers*): the
real-time core, animation, visual effects (3325 still waits for 3079),
grids and generation, the tick soak, online play, accessibility, MIDI,
split screen, all of 3D and the genre packs. The orders below still say
in what order they go. What stays parked: the editor (2506–2508), phones
(2407, 3015), the consoles and old handhelds (tier 3), the in-house
platform's winit chain, store services, Steam networking, accounts and
chat, the community and governance files, and Shuyi Studio's research
(crew#3718, tier 3, in Shuyi Crew). On 2026-12-01 four of the unparked ones joined the MVP:
2139, 2231, 2359, and 3282 (1120's draw order, split out of it). The 2026-10-20 rule that real time waits for the
game's launch no longer holds for the unparked tickets.

Nick, 2026-10-14: "document the parked (i.e. after MVP/parity) tickets
for networking, styles for later". Each one's title starts with
`Parked:`. None is started until Nick unparks it.

On 2026-10-20 Nick put the game first, the way Jai is built for one game
and happens to handle many ([`decisions.md`](decisions.md)): "unless
these real-time work tickets overlap with [the game] they should
be parked until [the game] is complete". So the real-time work
(1119–1128, and the tickets built on it below) waits until the
game launches, not only until the MVP. The game's 0060 still unparks
1119–1125, and a piece the game asks for through its `engine-change`
skill is split out and unparked alone. On 2026-10-30 Nick unparked the
demo chain alone: 2137 (1119's tick part), 2739, 2776, 2572 and 2562
(*The end goal*, above).

On 2026-10-17 Nick added 3D, HD-2D, and GBA and DS ports as engine
features ([`decisions.md`](decisions.md)). Nothing in the game needs
them, so they are parked like the rest. The order inside each, when
unparked:

- **3D** (3101 to 3106 and 3108 are in 0.4.0 since 2026-12-31): 3101, then 3102 and 3105, then 3103, 3104 and 3106, then
  3107, then the examples 3108 and 3109.
- **The GBA and the DS:** 3017 and 3018 first, then 3019, 3020 and
  3023, then the GBA (3021, then 3027 and 3022), then the DS (3024,
  3025, 3026, and 2264, the pack's paths for the DS's heap). DS 3D
  (3025) also needs 3103 and 3107.

On 2026-11-08 Nick put the export targets in tiers
([`decisions.md`](decisions.md)): tier 1 is Windows, Linux, macOS and
the web; tier 2 is the Steam Deck, the Playdate (the first of them being
worked), the Switch, Android and iOS, PlayStation and Xbox, the GBA and
the DS; tier 3 is PICO-8. Its research ticket, 3098, waits for every
tier 1 and tier 2 target as well as for Nick.

On 2026-10-19 Nick asked for a visual editor like Godot's or Unreal's
Blueprints, and for the debug view's channels
([`decisions.md`](decisions.md)). The editor follows the visual
scripting research (1135), which is parked, so it is parked too. Each
channel is parked with the work it draws. The order, when unparked:

- **The debug view's channels:** collision (2317) after 1122; level
  layouts (2318) after 1120 and 1124; skeletons (2319) after 2318, 2701
  and 2702; 3D (2320) after 3102, 3103 and 3105.
- **The editor:** the research (2506) after 1129 and 2316, then the
  shell (2507), then the graph panel (2508) after 1135.

On 2026-10-18 Nick added real-time strategy with a thousand units or
more and the AI to run it, visual novels, and detective games
([`decisions.md`](decisions.md)). These wait longer than the rest:
**until after the game launches**, not just the MVP. The order
inside each, when unparked:

- **Real-time strategy** (ADR-0015): 2705 (measure first) and 2706, then
  2707, then 2708, 2709 and 2713, then 2710, 2711 and 2712, then the
  economy (2733), the AI (2714, 2715) and the view (2716, then 2734),
  then 2717, 2718 and the example (2719). Multiplayer (2720) needs 2706 and the networking ticket 1140.
- **Visual novels** (ADR-0016; in 0.3.0 since 2026-12-31): 2721, 2722, then 2723 and 2725, then
  2724, then the example (2726).
- **Detective games** (ADR-0016): after 2722, 2727, then 2728, 2729 and
  2730, then the fair-play check (2731, after 2724), then the example
  (2732, after 2726).

On 2026-10-19 Nick decided macroquad and the libraries around it leave
the engine, after the MVP ([`decisions.md`](decisions.md),
[ADR-0021](adr/0021-the-platform-layer-in-house-clean-room-pieces-in-their-own-crates.md)):
graphics through wgpu and the window through winit, as in Bevy, with our
own code for the rest where research says so. Ours is written from
specifications, never copied. The order, when unparked:

- **Sound:** 2902 chose library codecs/output and an owned small mixer,
  conditional on automated correctness/speed parity (2026-10-31,
  [ADR-0066](adr/0066-sound-uses-library-codecs-and-output-with-an-owned-mixer-and-parity-gates.md)).
  Nick unparked the whole chain on 2026-10-31, ahead of the MVP
  ([`decisions.md`](decisions.md)). It starts with a working native/browser
  baseline gate (2573), then PCM/decoder adapters (2210), mixer (3030),
  Windows/web (3031) and its headphones check (3087; its fix 3365), Linux/macOS (3032; its
  macOS capture route 3348 and its recordings 3360, and 3351, which kept ALSA's library a Linux requirement), loop
  regions (2397), the new default (3084), speed limits of its own (3942), and
  quad-snd's removal (3079), once the last comparison passed and the game had run on
  the new default ([ADR-0252](adr/0252-quad-snd-is-removed.md)). 4222 then makes
  the gate short. Original
  clean-room codec tickets 2211–2214 were dropped.
- **Controllers:** the research (2903, done) chose SDL3 for desktop pads,
  with our own start-up for Switch 2 pads
  ([ADR-0147](adr/0147-desktop-pads-through-sdl3-with-our-own-start-up-for-switch-2-pads.md)).
  First the Steam Deck is tried (2414, not parked), then 2402 moves
  desktop pads to SDL3 and removes gilrs, then 2403 starts Switch 2 pads.
- **The two small ones:** web saves (3033, done: unparked on its own on
  2026-11-12) and file embedding (2215, done: unparked on its own on 2026-11-22).
- **macroquad:** the research (3034) is done. Nick unparked it alone on
  2026-11-22, and it wrote
  [ADR-0136](adr/0136-replacing-macroquad-winit-wgpu-and-wasm-bindgen.md).
  It plans winit for the window and our own 2D renderer over wgpu, which
  draws on Vulkan, Metal, Direct3D 12, OpenGL and GLES, WebGL 2 and
  WebGPU. Its tickets are parked, and all of them come after 3079:
  - `shuyi-gpu`, the renderer (3325);
  - the winit backend on the desktop (3326), its input (3327) and the
    window facts miniquad lacks (3328);
  - the web build on `wasm-bindgen` (3330) and its plugins (3331);
  - the IME everywhere (3329, after 2346);
  - winit as the default (3332), then macroquad removed (3333).
- **Repositories of their own** (2008): last, for each piece we wrote, when
  it is a full replacement and Nick says so.

On 2026-10-20 a comparison with Bevy 0.20 and Godot 4.6 found engine
features that no ticket covered (`AGENTS.md` rule 2). The game needs
none of them, so each is parked under Nick's rule of 2026-10-14. Nick
then asked that Steam achievements and cloud saves have tickets too
([`decisions.md`](decisions.md), 2026-10-20), and decided Spine import picks,
when unparked, between the official runtime in an opt-in module
whose users bring their own Spine license, and a reader of our own (the
same day; the game never uses Spine). The order, when unparked:

- **Animation beyond clips:** particles (2103) and state machines over
  clips (2104) after 1123; skeletal animation (2105) after 2703, then
  DragonBones import (2216) and Spine import (2217).
- **Free movement:** the navigation mesh (2106) after 1122.
- **Accessibility:** hold or toggle and slower timings (2404), the
  accessibility tree (2322) and a text size the player picks (2323,
  after 2209) need nothing parked; the colour-vision check (2324) after
  3006; screen reader output (3035) after 2322 and the winit backend
  (3326).
- **The debug view:** the frame profiler (2325) after 2315, 2316 and
  3063.
- **2D effects:** screen effects (2326) on the wgpu renderer (3325),
  then a game's own shaders (2327) and 2D lights (2328, also after
  1120).
- **Store services:** achievements and stats with no store in them
  (3036), then Steam achievements, stats and cloud saves (3037).

On 2026-10-20 a second comparison, with Unity, Unreal and the 2D engines
too, parked what the game doesn't need (phase 3, *The second
comparison*, has the rest). The order, when unparked:

- **Real time** (until the launch, like 1119–1128): 1119 (after 2137,
  which is unparked), then 1120. Animation clips for any game (2231) need
  nothing parked, then animated tiles and unit frames (2359). The
  tile-layer painter (2360) after 1120, 1124 and 2231, and before 1125
  and 1127. Drawing between steps (2361) after 1119 and 1120; camera
  feel (2362) after 1120; game speed and hit-stop (2123) after 1119;
  curves and a follower (2122) after 1119; collision queries (2124)
  after 1122; map objects as the game's types (2232) with 1124;
  positional sound (2363) and local multiplayer seats (2406) need
  nothing parked. The arcade template and snake (2739) are unparked
  (2026-10-30).
- **Animation and sound:** cinematic tracks and markers (2364) after
  2109 and 2339; a beat and bar clock (2365) after 2341.
- **Accessibility and input:** captions for sounds (2366) and rumble
  (2408) need nothing parked.
- **Screens:** overlay screens that let the screen below run (2367),
  with its first user, 3036 or 1119.
- **Localization:** translator exchange files (2227) after 2302; the
  engine's screens machine-translated (2352) after 2351 and 2350; research on
  right-to-left and shaped scripts (2908) after 2301.
- **The debug view:** memory (2368) after 2315, 2316 and 3064.
- **Store services and the network:** leaderboards (3054) after 3036;
  presence (3055) after 3036 and 3037; HTTP requests (2601) with their
  first user; crash reports sent (3047) after 3046 and 2601; several
  peers in one headless run (2529) after 1140.
- **Export targets that cost money or need a yes:** phones' browsers
  (2407) after 2405; paid signing (3051) after 3004 (done).

The same day Nick added three kinds of game. Like real-time strategy,
visual novels and detective games, they wait until after the
game launches. The order inside each, when unparked:

- **Roguelikes:** field of view (2120) needs nothing; noise (2118),
  then the level generators (2119), then the example (2735).
- **A gallery of small games:** match-3 (2736) and the card battle
  (2737) in either order; the brick-breaker and the shooter (2738)
  after 1119, 1122 and 2739.
- **Hex grids:** 2121 after 2117, then 2740.

Video (2909) waits with the visual novels.

On 2026-10-22 Nick asked about weather, a day and night, proximity audio
and voice chat, and ray- and path-traced light and sound
([`decisions.md`](decisions.md)). Proximity audio is 2363, above. The
rest, when unparked:

- **A day and night:** the light cycle (2369) needs nothing parked.
- **Weather:** ambiences (2370) after particles (2103), 2337 and 2344.
- **Voice chat:** the research (2910), with networking; it ends with a
  question to Nick.
- **Ray and path tracing:** the research (2911), for PCs and current
  consoles only, behind a `ray_tracing` capability (3017); 3034 (done)
  planned the renderer it needs (3325, ADR-0136 §7).

Later on 2026-10-22 Nick added first-person dungeon crawlers (a party
of one first, any size allowed) and Diablo-likes, asked for the
roguelike gaps, and set the bar: engine pieces must serve several kinds
of game, a genre's habits go in its template, and each genre gets a demo
([`decisions.md`](decisions.md), ADR-0033 §17). They wait until after
the game launches. The order inside each, when unparked:

- **Dungeon crawlers** (ADR-0033; 2741–2752 were unparked for delve on 2026-11-28, above): `shuyi-crawl` (2741), then the view
  (2742), then the 2D skins (2743, after 2336 and 2109) and the automap
  (2744). `shuyi-rpg` (2745), then items (2746), making characters
  (2747) and battles (2748), then the battle screen (2749), abilities
  (2750), encounters and drops (2751), then shops and services (2752).
  Then the example and template (2754), then the explorer bot and
  playtest (2755). The 3D skin (2753) after 3102–3104.
- **Action RPGs** (ADR-0034), after the real-time work (1119, 1121,
  1122, 2124, 2106, 1126): hits (2756), then skills (2757), spawners
  (2760), moving to a pointed place (2761) and the HUD (2762). Loot
  (2758) and the inventory grid (2759) need only 2746. Waypoints (2763)
  need nothing. Then the example and template (2764).
- **Roguelikes, the gaps:** turn order by speed (2765), the message log
  (2766) and progress between runs (2767) need nothing; the template's
  habits (2768) after them, 2735 and 2746.

On 2026-10-24 Nick asked for local split screen, side by side and
stacked, for up to four players, parked since the game doesn't
need it ([`decisions.md`](decisions.md)). The order, when unparked:
the layouts and the player's pick (2385) after 1120; a view per seat
and the check per target (2386) after 2385 and 2406; a listener per
view (2387) after 2363 and 2386; then the example (2774), then the
template part (2775).

On 2026-10-26 Nick asked for an A/B against Bevy: the same agent making
a maze chase in each engine, scored on one-shot passes, friction,
deterministic checks and lines, with both games on Pages
([`decisions.md`](decisions.md)). It runs in real time, so he parked
it, and on 2026-10-30 he unparked it with the demo chain: the maze chase
example (2776) after 2739, its eval task (2572) after 2776 and 2524, then
the A/B (2562) after 2572 and 2525 (*The end goal*, above).

| Tickets | What | Unparked early if |
| ------- | ---- | ----------------- |
| 1119–1125 | Real time: fixed-step simulation, cameras, pointer and analog input, collision, animation, Tiled and LDtk, and a walkable town that starts a grid battle. Waits until the game launches (2026-10-20) | the game's 0060 says the army walks around freely, or the game asks for a piece |
| 1126–1128 | Isometric, side view (platformer), optional physics. Wait until the game launches (2026-10-20) | — |
| 2231, 2359–2363, 2122–2124, 2232, 2406 | Real time from the second comparison: clips for any game, animated tiles, the tile-layer painter, drawing between steps, camera feel, positional sound, curves, game speed and hit-stop, collision queries, map objects as the game's types, and local multiplayer seats | the game asks for the piece (each ticket's Parked note says how) |
| 2385–2387, 2774–2775 | Local split screen for two to four players: layouts side by side or stacked and the three- and four-player shapes with the player's pick, a view per seat with its camera, HUD rectangle and spare quarter, a check that views fit the target, a listener per view, an example and a template part | Nick asks (2026-10-24: "These will be parked since they're not needed for [the game]") |
| 2364–2368, 2408, 2227, 2352, 2908 | Cinematic tracks, a beat clock, captions for sounds, overlay screens that let the screen below run, memory in the debug view, rumble, translator files, machine-translated engine screens, and research on right-to-left scripts | Nick asks |
| 3047, 3054–3055, 2601, 2529 | Crash reports sent, leaderboards, presence, HTTP requests, several peers in one headless run | Nick asks; 2529 with networking |
| 2603, 3083 | Server-held future content, and marked closed previews with supported capture limits (2602 and its split, 2609–2611, the hosted preview itself, were unparked on 2026-11-23 to be built and tested locally only) | Nick asks; networking stays parked |
| 2407, 3051 | Phones' browsers as a way to play a web build; paid code signing | Nick decides (each ticket asks) |
| 2118–2121, 2735–2738, 2740 | Roguelikes, a gallery of small games, and hex grids | Nick asks, after the game launches (2026-10-20) |
| 2909 | Research: video playback | with the visual novels |
| 1135 | Research: visual scripting as a view over text | — |
| 2506–2508 | The editor (Godot- or Unreal-style): research on where it runs and how it talks to a running game through the tool contract, the shell with a live view, a tree and an inspector over settings files, and the graph panel over `*.graph.ron` | Nick asks (2026-10-19: "UI layer for visual code -- like Godot editor or Unreal Blueprints") |
| 2317–2320 | The debug view's channels: collision bounds, level layouts, skeletons of procedural bodies, and 3D bones and colliders | the work each one draws is unparked (1122; 1120 and 1124; 2701 and 2702; 3102, 3103 and 3105) |
| 1140–1141, 1143–1150 | Networking: lockstep, relay, LAN, Steam, sessions, referee server, rollback, accounts and ratings, chat, MMO and global chat research (1142 and the trails tickets were unparked on 2026-11-25, above) | the game's 0053 picks an online mode |
| 2701–2704 | Procedural animation, a module (ADR-0010): bodies of points in `Fx`, limbs and gaits that find footholds, strips and rotated sprites to draw them, and a side-view cave example | Nick asks (2026-10-16: "this will be very late addition since it won't tie into [the] game") |
| 2205–2206 | MIDI music, a module (ADR-0014): `.mid` and `.sf2` formats, a synth, cues that play a sequence, an example | Nick asks (2026-10-17: he chose to park it, since the game doesn't need it) |
| 3014–3016 | Export targets that cost money and bring agreements: Nintendo Switch and the eShop, mobile (Android, iOS), research on PlayStation and Xbox | Nick asks (2026-10-15: "eventually nintendo eshop and maybe even mobile and console") |
| 3017–3027 | The GBA and the DS (ADR-0012): target capabilities and the check that a game fits its target's hardware, toolchain research and the selling question, indexed colour, old ARM builds in CI, the GBA backend, its audio and device, two screens, the DS backend, DS hardware 3D, the DS device | Nick asks (2026-10-17: "I want GBA, and DS ports") |
| 3101–3109 | 3D and HD-2D, as modules (ADR-0011): the 20.12 fixed-point space, glTF meshes, the 3D view and a software rasterizer, the GPU painter, 3D collision, cameras, the HD-2D diorama skin, and four templates with their examples (first person, third person, top-down 3D, HD-2D) | Nick asks (2026-10-17: "add true 3D support (all kinds, first person, third, top down with 3D models), and HD-2D") |
| 2705–2720, 2733–2734 | Real-time strategy at scale, a module (ADR-0015): measuring units at scale, command sims, units in columns, a spatial grid, sectors and flow fields shared by armies, steering and formations, combat, fog of war, the economy (resources, workers, construction, production), AI for units, squads and commanders, the view and selection, parallel steps on desktops, budgets of a thousand units, an example, and lockstep multiplayer | Nick asks, after the game launches (2026-10-18: "make tickets parked for after [the game] launches") |
| 2721–2726 | Visual novels, a module (ADR-0016): a story as turn rules, stage directions, characters as data, the scene and skin, text speed, auto, skip, the backlog, going back, saves anywhere, the gallery, story checks and a route chart, voices, an example | the same |
| 2727–2732 | Detective games, a module on top of visual novels (ADR-0016): clues and the case file, investigation, deductions, testimony, a fair-play check that every case can be solved, an example | the same |
| 2402–2403, 2008 | The rest of the platform layer (ADR-0021): the controllers' replacement that 2903 chose (ADR-0147); separate repositories for owned pieces. Its sound chain (2573, 2210, 3030–3032, 2397, 3084, 3079; ADR-0066) was unparked on 2026-10-31, web saves (3033) on 2026-11-12, and file embedding (2215) and the macroquad research (3034) alone on 2026-11-22 | Nick asks |
| 3325–3333 | Replacing macroquad (ADR-0136): `shuyi-gpu`, our 2D renderer over wgpu; the winit backend on the desktop, its input and the window facts miniquad lacks; the web build on `wasm-bindgen` and its plugins; the IME everywhere; winit as the default; macroquad removed | Nick asks, after the MVP; and each waits for 3079 (2026-11-22) |
| 2103–2105, 2216–2217 | Animation beyond clips: particles drawn from a seed and the time, state machines over clips with direction sets and frame events, 2D skeletal animation in `Fx` (a `shuyi-bones` module), and DragonBones and Spine import (Spine through the official runtime, its users bringing their own Spine license, or a reader of our own: Nick picks when unparked) | Nick asks |
| 2106 | Paths for free movement: a navigation mesh built from tile collision, routes with clearance, and a path a mover follows | 1122 is unparked |
| 2322–2324, 2404, 3035 | Accessibility: an accessibility tree from the engine's views, a text size the player picks, a colour-vision and text-contrast check, hold or toggle and slower timings, and screen reader output through AccessKit | Nick asks |
| 2325 | A frame profiler in the debug view: phase times, spans, a graph, and a trace file | Nick asks |
| 3036–3037 | Store services: achievements and stats as data with a local backend, an unlock notice and an achievements screen, then Steam achievements, stats and Steam Cloud saves behind the `steam` feature | Nick asks (2026-10-20: "make sure steam achievements and cloud saves are covered by some ticket so it's not lost") |
| 2331 | A render graph on the wgpu renderer: passes as nodes, a game's own passes, recorded in parallel on native | 3325 is unparked |
| 3110 | 3D animation: several clips blended at once, and morph targets from glTF | 3D is unparked |
| 3111 | 3D meshes in the pack: meshes, materials, skeletons and clips baked as postcard sections and proven equal to their glTF | 3D is unparked |
| 2016 | Governance and continuity: `GOVERNANCE.md`, a backup owner, the accounts and secrets, and `cargo xtask repo-settings` | Nick asks (2026-11-01: "I would rather park it altogether") |
| 1132 | Community files and the contribution policy: who may send code, a channel, a code of conduct | the engine gets traction and Nick asks (2026-11-01) |
| 2807 (done) | A custom domain for the website | Nick has a domain (2026-10-20: "can use custom domain later") |
| 2326–2328 | 2D effects on the wgpu renderer: screen passes (CRT, bloom, palette remap, vignette, flash), a game's own WGSL passes and sprite materials, and 2D lights with normal maps | 3325 is unparked |
| 2369–2370 | A light cycle for day and night, and ambiences for weather (particles across the view, an overlay and a looped sound, with a fade) | the game asks (2026-10-22); 2370 with particles (2103) |
| 2910 | Research: voice chat and proximity voice, ending with a question to Nick | with networking |
| 2911 | Research: ray- and path-traced light and sound, an opt-in module behind a `ray_tracing` capability, for PCs and current consoles | Nick asks (2026-10-22: "would be for diff comp targets like PC, new gen consoles") |
| 2753–2755 | Dungeon crawlers (ADR-0033), the rest: 2741–2752 were unparked for delve on 2026-11-28 (above). Two modules: `shuyi-crawl` (a labyrinth of cells and walls, moving as turn rules, the view as plain data, lines, pictures and 3D skins, the automap and travel, an explorer bot) and `shuyi-rpg` (a party of one or more, sheets as data, items, making characters and the roster, front-view battles, abilities, encounters and drops, shops and services), and a demo with an opening, a town and two floors | Nick asks, after the game launches (2026-10-22: "if we can have tickets to add support for this type of game too"); 2753 also waits for 3D |
| 2756–2764 | Action RPGs (ADR-0034): `shuyi-action` (hits and hurts, skills with cooldowns, spawners and aggro, moving to a pointed place, the HUD), loot rolled from affix tables and an inventory grid in `shuyi-rpg`, waypoints, and a demo | the same, after the real-time work (2026-10-22: "I also want support for roguelikes, and Diablo-likes") |
| 2765, 2767–2768 | Roguelike gaps: turn order by speed, progress kept between runs, and the genre's habits in its template (the message log, 2766, was unparked for delve on 2026-11-28) | the same; 2765 and 2766 sooner if the game asks |
| 2134, 2373, 2376, 2379, 2381, 2382, 2549–2551, 2769–2772, 3057, 3058, 3061, 3112 | Follow-ups of parked work that the backlog audit wrote (2027): states over bone clips, rigid bodies in the debug view, a console that grows by whole cells, cue pitch, a side on sound captions, GPU frame times, soaks of tick and command sims, a relay or referee in `shuyi peers`, an online template part, an isometric RTS, command records in `shuyi replay`, a hex template part, MIDI on the Playdate, a screen reader on the web, DS music, and 3D views between steps | the parked tickets each one follows are unparked |
