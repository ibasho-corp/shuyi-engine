---
id: "3279"
title: "A \"Made with Shuyi Engine\" card before a game's first screen, on unless the game turns it off"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2874"]
nick_input: none
completed:
---

# 3279 — A "Made with Shuyi Engine" card before a game's first screen, on unless the game turns it off

## Context

Nick asked for "an opt out title intro card like 'Made with Shuyi Engine'
similar to other game engines" (`docs/decisions.md`, *2026-11-28: games
show a "Made with Shuyi Engine" card unless they turn it off*). Every game
shows it unless it says not to, and it is the game's choice: the licenses
(MIT OR Apache-2.0) ask nothing of the kind.

2874 draws the pictures: `brand/card/made-with.png` (colour, 160×90) and
`brand/card/made-with-one-bit.png` (one bit, 200×120).

What exists:

- `shuyi_platform::Start` (`crates/platform/src/app.rs`) says how a game
  starts. Its `card: Card` is shown from the first frame while the load
  runs behind it (ADR-0024 §6). `Start` is `#[non_exhaustive]` with
  methods for its optional parts (ADR-0039).
- `Card` (same file, `#[non_exhaustive]`) is `Text` or `Picture`. The
  macroquad backend paints it in `draw_card_face`
  (`crates/app/src/backend.rs`), the Playdate's in `Screen::show`
  (`crates/playdate/src/display.rs`, text only today).
- `BasicGame::start` (`crates/platform/src/basic.rs`) builds the `Start`
  of a game on the short path, with `Card::text(app.name)`.
- A game's tools and tests run the same `Start` headless
  (`HeadlessPlatform`, `crates/platform/src/headless.rs`), and a session
  record made by a debug build is played back from it
  (`session::prepare`, `crates/platform/src/session.rs`). The game's
  `crates/ui/src/start.rs` says so: "the tools (`cargo shuyi run
  --session`) and the tests that play a kept session record" use its
  `Start`.

## Nick input

None. The product question (on unless turned off) is answered.

## Scope

**In:**
- **What the player sees.** From the first frame, the made-with card,
  centred at the largest whole scale that fits, on its own background
  colour, with the game's load running behind it as it runs behind the
  loading card today.
  - It stays 2 seconds, measured on the platform's clock.
  - A press of any key, button, or click or tap ends it early. The press
    is used up: the game's first screen doesn't see it (App lets go of
    the held input, as it does on `SystemEvent::FocusLost`). No text
    on the card names a key (`AGENTS.md`, rule 8): it says nothing
    about skipping.
  - Then, if the load is still running, the game's own loading card
    shows, with its bar, until it ends; if not, the game's first screen.
  - It is still: no fade, no animation, no sound.
- **Where it shows.** Only on a backend with a window or a device
  screen: `shuyi-app` (desktop and web) and `shuyi-playdate`. It never
  shows:
  - on `HeadlessPlatform` (the tests, the contract's `start`, `step`,
    `scene` and `frame_png`, the bots);
  - when a session record is played (`cargo shuyi run --session`,
    `session::prepare`);
  - under `cargo shuyi run --watch` (the dev loop).
  
  A platform says whether it shows the card with a new `Platform` method
  that is `false` by default, so a test platform never shows it, and that
  the two backends answer `true` outside those cases.
- **Records and hashes don't move.** A session record's frames and a
  frame's hash start at the game's first frame, as after the loading
  card today: a record made with the card shown plays back the same with
  it off.
- **Turning it off**, one call, either path:
  - `Start::no_intro(self) -> Self`, which sets a new field
    `pub intro: Intro`. `Intro` is a new `#[non_exhaustive]` enum,
    `MadeWith` (the default) or `Off`, so a later ticket can add a
    variant (a shorter time, a game's own studio card after it) without
    a break.
  - `BasicGame::no_intro(self) -> Self`, which `BasicGame::start` hands
    to its `Start`.
  - The templates write nothing: a new game shows the card. The
    template's line budget doesn't move (`cargo xtask template-lines
    --check`). **From 3529 (done):** `shuyi new` asks whether a game
    shows the card, default yes (`D-2026-12-19.6`); 2848 asks it.
    **Either order with 2848:** if 2848 is done, it kept the answer
    (`made_with_card`) without writing the call: make its "no" write
    `.no_intro()` on the game's start, and drop its `limits` line; if
    not, nothing to do (2848 writes the call).
- **The pictures.** Copies of 2874's two card pictures in
  `crates/platform/intro/`, read with `include_bytes!` and named
  `intro::MADE_WITH_PNG` and `intro::MADE_WITH_ONE_BIT_PNG`.
  - The copies live in the crate, not `brand/`, because a crate packaged
    for crates.io (4247) can't read a file outside its folder.
  - A test checks that the copies are equal to `brand/card/`'s, byte for
    byte.
  - The two together are at most 8 KiB, checked by a test. A game that
    turns the card off still carries them. That is not a toggle under
    the 2026-11-24 decision (`AGENTS.md`, rule 13): they are not a
    dependency, and a cargo feature for 8 KiB costs more than it saves.
- **Painting it.** A new `Card` variant, `Card::MadeWith` (additive,
  `Card` is `#[non_exhaustive]`):
  - `shuyi-app` paints the colour picture as `Card::Picture` is painted
    (`draw_centred`), decoding the engine's bytes, not the game's files.
  - `shuyi-playdate` paints the one-bit picture with what it draws the
    game's one-bit pictures with.
- **An ADR** (the `write-adr` skill): the card, where it shows and where
  it never does, `Intro`, and why records don't move.
- **Docs** (the `document` skill):
  - the book's *Targets and export* chapter
    (`site/content/learn/book/targets-and-export.md`) says what the card
    is and shows the one call that turns it off;
  - `docs/platform-backends.md` says a backend paints `Card::MadeWith`
    and answers the new `Platform` method;
  - the `shuyi-ship` skill says the card is on, and how a game turns it
    off.
- **What changes for a game.** No break: `Start` and `Card` are
  `#[non_exhaustive]`, so a new field, method and variant are additive.
  A `Behaviour:` line in the completion notes: every game shows the card
  until it calls `no_intro`. The game's PR that moves the pin follows
  (`game#1430`).

**Out (do not do):**
- Drawing the logo or the cards (2874).
- The game's use of it (`game#1430`).
- A sound with the card, a fade, an animation, or a card in another
  language: the card is one English picture, as other engines' are.
- A game's own studio or publisher card after it. A game shows one as
  its first screen today; a `Start` part for it is a follow-up if a game
  asks.
- Showing the card on the GBA, the NDS or a console backend: they don't
  exist yet, and each one's ticket paints `Card::MadeWith` when it is
  written (`docs/platform-backends.md` says so).
- The web shell's own download progress before the game's `.wasm` runs
  (3052).

**Estimated size:** about 1,000 lines (code 480, tests 360, docs 160).
Counted from the steps and doubled.

**Split:** past 900 lines, split off step 6 (the Playdate's one-bit
painting) into a new ticket, and let the Playdate show the game's
loading card in its place until it lands.

## Implementation steps

1. Read ADR-0024 §6, ADR-0039, ADR-0060, `Start` and `Card` in
   `crates/platform/src/app.rs`, `App::new` and `App::frame`, and how a
   load in steps runs behind the card.
2. In `shuyi-platform`:
   - add `intro.rs` with the two `include_bytes!` constants and `Intro`;
   - add `Start::intro` (`Intro::MadeWith` in `with_loader`) and
     `Start::no_intro`;
   - add `Card::MadeWith`;
   - add the `Platform` method (named for what it answers, say
     `shows_intro`), `false` by default.
3. In `App`: while `start.intro` is `MadeWith` and the platform answers
   `true`, the frame shows `Card::MadeWith` until 2 seconds have passed
   since the first frame, or a press arrives. The load runs behind it
   from the second frame, as behind the loading card. Then the game's
   loading card if the load hasn't ended, or the game. Let go of the held
   input when the card ends on a press. A game's first frame, its
   frame count and its hash are as they are today.
4. `BasicGame::no_intro`, handed on by `BasicGame::start`.
5. `shuyi-app`: `draw_card_face` paints `Card::MadeWith` from
   `MADE_WITH_PNG`; the backend's `Platform` answers `true` except under
   `run --watch` (`watched_layer` is `Some`) and when a session record
   plays.
6. `shuyi-playdate`: `Screen::show` paints `Card::MadeWith` from
   `MADE_WITH_ONE_BIT_PNG`; its `Platform` answers `true` except when a
   session record plays.
7. `HeadlessPlatform` keeps the default `false`. Check that no tool path
   (`crates/cli/src/contract/`, `frame_png`, the bots) builds a platform
   that answers `true`.
8. The ADR, the docs (Scope) and the completion notes' `Behaviour:` line.
9. Run the `run-gates` skill.

## Acceptance criteria

- [ ] On a platform that answers `true`, a game's first frames show
      `Card::MadeWith`; at 2 seconds the game's loading card or first
      screen shows, whichever the load has reached.
- [ ] A press at 0.5 seconds ends the card at that frame, and the game's
      first screen sees no press.
- [ ] A load that ends at 0.3 seconds still shows the card until 2
      seconds; a load that ends at 5 seconds shows the card to 2 seconds
      and then the game's loading card to 5.
- [ ] `Start::no_intro` and `BasicGame::no_intro` each start the game
      with no card: its first frame is the game's loading card, as today.
- [ ] `HeadlessPlatform` never shows the card, and a session record made
      with it shown plays back to the same hashes with it off.
- [ ] Under `cargo shuyi run --watch`, the card doesn't show.
- [ ] `crates/platform/intro/`'s pictures equal `brand/card/`'s, byte for
      byte, and together are at most 8 KiB.
- [ ] The desktop window and the Playdate simulator paint the card
      (a `frame_png`-style capture from `crates/app/src/capture.rs` for
      the window, and the Playdate's display test for the one-bit card).
- [ ] `cargo xtask api` shows only additions to `shuyi-platform`'s API.
- [ ] `cargo xtask template-lines --check` passes unchanged.
- [ ] The ADR, the book's paragraph, `docs/platform-backends.md` and the
      `shuyi-ship` skill say what the Scope says.
- [ ] The completion notes have the `Behaviour:` line and name
      `game#1430`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `App` with a test platform that answers `true`, its clock driven
  by hand: the 2-second card, the press that ends it and is used up, a
  short load and a long one, `no_intro`, and a platform that answers
  `false`. `BasicGame::no_intro` reaches `Start`.
- Property: for any time the load ends and any frame a press comes, the
  game's first frame and its hashes are the same as with the card off.
- Snapshot / integration: the window's capture of the colour card; the
  Playdate display's one-bit card; a session record played back with the
  card shown when recorded and off on playback; the byte-equal and size
  tests of the pictures.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
