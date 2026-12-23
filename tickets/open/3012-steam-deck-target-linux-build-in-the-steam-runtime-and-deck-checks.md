---
id: "3012"
title: "Steam Deck target: the Linux build takes the Deck's profile when it starts on one, 1280×800 fullscreen with integer scaling, Deck pad detection, resume after sleep, and the Deck Verified checks"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["3001", "3002", "3003", "3004", "3042", "3053"]
nick_input: none
completed:
---

# 3012 — Steam Deck target

## Context

Nick, 2026-10-15 (`docs/decisions.md`): "I also want it to be exported
to steam deck". The Deck is a Linux PC with a 1280 × 800 screen, and
macroquad already runs on Linux.
[ADR-0008](../../docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
§1 gives the `steam-deck` profile. What Deck Verified asks for
(Steamworks documentation, *Steam Deck Compatibility Review Process*,
read 2026-10-15):

- text at least 9 px tall at 1280 × 800, with 12 recommended;
- a default controller layout that reaches all content;
- the on-screen keyboard where the player types.

The first two are engine checks (3001's text check, 3002's controls
check). The keyboard needs Steamworks. Steam itself (the partner account,
`steamworks`, depots, the store) is the game's ticket 0903, so the engine
only offers the `TextInput` hook (3003) that the game's Steam build
fills.

**Found on the Deck (2026-11-29).** Nick played the game's plain `shuyi
export linux` package on a Deck (3032's listening copy: the game's `main`
at 2a4ab1af, the engine at 0b9914ed), added to Steam as a non-Steam game:

- **Game Mode shows the frame very small**, in the intro's dialogue
  among others. The package runs with the `desktop` profile, and the
  game's `desktop` frame is 800 × 512 at `scale: integer`: in the Deck's
  1280 × 800 the largest whole scale that fits is 1, so the frame sits at
  its own size inside wide borders. This ticket's *Display* is the fix on
  the Deck. Since then game#0935 (done) switched the game to
  `ScaleMode::Fit` (ADR-0140), which fills the Deck at × 1.5625.
- **A Deck runs the plain Linux build**, as this run shows, so the
  profile is chosen when the game starts and not when it is built. The
  code is most of the way there: `shuyi-app` embeds all three profiles in
  every build and looks one up by id at run time (`PROFILES` and
  `facts_for`, `crates/app/src/facts.rs`), and only `this_target()` is
  fixed at build time, through `option_env!("SHUYI_TARGET")`. The `linux`
  exporter already builds in the Deck's own runtime
  (`crates/cli/src/export/desktop.rs:150-153`). A second program for the
  Deck would add a build and a package, and leave the plain one as it is
  above. Whether Steam can hand a Deck a build of its own wasn't
  confirmed, and nothing here needs it to.
- **How a game knows it is on a Deck** without Steamworks (whose
  `ISteamUtils::IsSteamRunningOnSteamDeck` is the game's 0903) wasn't
  confirmed either. Candidates, from general knowledge: the `SteamDeck`
  environment variable Steam sets, `XDG_CURRENT_DESKTOP` for Game Mode,
  and the names under `/sys/class/dmi/id`.
- **In Desktop Mode, the Deck's A button did nothing**, while the D-pad
  and B worked. Steam's default Desktop layout sends keys, not a pad:
  Enter for A, Escape for B, the arrow keys for the D-pad, Space for Y.
  The game binds Confirm to `f` only, so A had no action. That is the
  game's keymap (game#0265). A game made from the engine's template
  doesn't meet it: the template's Confirm takes Enter, as Hello, Grid's
  does.

**The loop's clock stops while the Deck sleeps.** `pacing::seconds()`
(`crates/app/src/pacing.rs:340`) reads an `Instant`, which on Linux is
`CLOCK_MONOTONIC` by std's documentation, and that clock doesn't count a
suspend. After an hour asleep the next frame looks only a little late. So
the rule ADR-0024 §5 and `docs/platform-backends.md:370` name (a gap of
more than a second between frames sends `Resume`) misses the sleep, and
fires on a slow frame instead. Without the `Resume`, the audio isn't
restarted and held input isn't let go (`App::on_system_event`,
`crates/platform/src/app.rs`).

Amended 2026-12-22 (audit): one Linux program picks the Deck's profile at
start, in place of a second build, and a sleep is found by comparing two
clocks, not by a long frame.

## Nick input

None. Running it on a real Deck is 3013.

## Scope

**In:**
- **The target, chosen at start** (`crates/app/src/facts.rs`).
  `this_target()` keeps `SHUYI_TARGET` as an override. Otherwise, on
  Linux, it answers `steam-deck` when a pure `is_deck` over the
  environment (and the system's names, if they are needed) says so.
  - It says so in Game Mode only. In Desktop Mode the Deck is a PC with a
    window and perhaps a keyboard, and stays `desktop`.
  - **Either order with 2414:** if 2414 is done, take the signs it read
    on the Deck; if not, write `is_deck` from the candidates in the
    Context, with a comment that no Deck has confirmed them, and 2414
    corrects them (3013 sees the result on the device).
  - ADR-0060 §5 and `facts.rs`'s module comment say that only the build
    can tell a Linux desktop from the Deck: amend both (`write-adr`).
- **The `steam-deck` exporter** (3004) is a row of
  `crates/cli/src/export/desktop.rs` beside `linux`, not an exporter of
  its own: the same program, triple, container, launcher, notices and,
  with `--release`, debug file (for 3441's `shuyi crash --symbols`). It
  differs in its `profile()`, `steam-deck`, so the checks and the pack's
  bake are the Deck's (`ExportCx::bake_pack`).
  - The `linux` package's pack is baked for `desktop`, so a game with an
    `assets@steam-deck` layer doesn't show it when that package runs on a
    Deck. The `linux` export says so in its warnings, and the docs say
    which package to ship then.
  - **Either order with 3071:** if 3071 is done, the exporter also runs
    its library audit against the `linux` list; if not, nothing to do
    (3071 runs it in `steam-deck` when it lands).
- **Display:**
  - with the target `steam-deck`, `shuyi-app` takes its
    platform facts from its embedded `targets/steam-deck.ron` (3053):
    not windowed (the backend shows full screen whatever
    `Frame::fullscreen` says, and the options screen hides the
    Fullscreen row), `Keyboard::Absent` (the first-key screen never
    opens), and Quit by the game (`quit: Game`);
  - fullscreen at the display's size from the start;
    - from 3044 (done, the window record): the Deck's fullscreen
      applies when there is no record, and a record's mode never takes
      the Deck out of fullscreen, since the Deck is not windowed: set it
      through `window::conf_from` (`crates/app/src/window.rs`), and keep
      `present`'s full screen whatever the frame says;
  - the frame is placed by the game's scale mode through
    `shuyi_ui::frame::console::place` (2333): `integer` by default, the
    largest whole number that fits, with letterboxing in the skin's
    backdrop colour (**from 2333, done:** `place` and `render::placement`
    are there, and `shuyi-app` draws a `Fit` frame sharp);
  - the game's `targets.steam-deck` frame (3001) decides the layout. An
    example uses 640 × 400 at scale 2.
- **The pad:**
  - the Deck's built-in controller (Valve's USB vendor id `28de`, and the
    virtual Xbox pad Steam Input gives by default) is reported as
    `PadKind::SteamDeck`, so the help text names the Deck's buttons
    through `HelpKeys` (the `input-actions` skill);
  - the Steam and Quick Access buttons are never read;
  - **either order with 2402 (parked):** if 2402 is done, pads come
    through SDL3 (ADR-0147), so the Deck is told apart by the ids SDL
    reports for it, as 2414 records; if not, by gilrs's, and 2402
    carries the detection over when it lands;
  - the context starts with `ctx.device` on
    `Device::Pad(PadKind::SteamDeck)` when the target is `steam-deck`,
    not on the keyboard it doesn't have, so the first screen's help names
    the Deck's buttons before the player presses one (3053's Out leaves
    this here).
- **Resume after sleep**, in every Linux build. The Deck freezes a
  sleeping process without a signal. The macroquad backend compares, once
  a frame, the change in `SystemTime` with the change in `Instant`: a pure
  `time_slept(wall: Duration, mono: Duration)` gives the difference when
  it is over 2 s, and nothing otherwise. When it gives a time, the backend
  sends `Resume` (3003) and writes one log line with it. A slow frame moves both clocks alike and sends
  nothing. A system clock set forward looks like a sleep, and costs one
  `Resume`: say so in its comment. A burst of steps was never the danger
  (`TickClock` caps a frame at 4, `crates/platform/src/tick.rs`).
  - Amend ADR-0024 §5 and `docs/platform-backends.md`'s passage on the
    Deck, which name the gap between frames.
  - **Either order with 3386:** if 3386 is done, its backend already
    works out the time slept from the same two clocks: send `Resume` when
    there is one, and write no second rule, and test that a `Resume` sent
    with no `Suspend` gives the game one `Away`; if not, 3386 answers with
    this ticket's `time_slept` and reports the bare `Resume` when it
    lands.
- **Focus.** Since 3042 the macroquad backend sends `FocusLost` and
  `FocusGained` from miniquad's focus events on Linux as on every
  desktop, so nothing Deck-specific is added here. Under gamescope the
  Steam overlay may not take the window's focus; a game that must know
  the overlay opened uses Steamworks' `GameOverlayActivated_t` callback,
  which is the game's 0903.
- **The checks.** `shuyi check --target steam-deck` runs 3001's text
  check and 3002's controls check with the Deck's profile. A game whose
  required actions need the keyboard or the touchscreen fails.
- **Docs.** `docs/targets/steam-deck.md` covers:
  - how to test on a Deck without Steam publishing (the SteamOS Devkit
    Client, or a non-Steam game in desktop mode), what Deck Verified
    asks, what the engine covers, and what is the game's (0903);
  - attaching from a computer over the LAN with `shuyi attach` (3734,
    split from 2522). **Either order with 3734:** if 3734 is done, add
    the Deck's launch options (`SHUYI_LINK_LAN=<port>
    SHUYI_LINK_TOKEN=<token> %command%`) and link the steps in
    `docs/contract.md`'s "Attaching to a running build". If not, 3734
    adds that section here;
  - where the game's data folder is on the Deck, which holds its
    saves and settings: the folder `shuyi_app::storage::data_dir` gives
    inside the Steam Linux Runtime (check whether it sets
    `XDG_DATA_HOME`), and how a player finds it in desktop mode.
    **From 3046 (done):** the page says that crash reports
    (`crash-<when>.ron`) land there, and `docs/crash-reports.md`'s
    *Where it lands* links to this page for the Deck.
    **From 3041 (done):** the page says that the log files
    (`latest.log` and `previous-1.log` to `previous-3.log`) land in
    its `logs` folder (`shuyi_app::storage::log_dir`), and
    `docs/targets/desktop.md`'s *The log file* links to this page for
    the Deck.

**Out (do not do):**
- Steamworks, Steam Input action sets (the game's 0903);
- Steam achievements and Steam Cloud saves (3036, 3037);
- measuring on the device (3013);
- the new-game wizard's Steam Deck part. **Either order with 2504:** if
  2504 is done, its `packages.yml` builds the Deck package from the plan
  with nothing added; if not, nothing to do;
- the Deck's on-screen keyboard over Steamworks (3037 does it, if Nick
  says yes to 3527's question 2; a game may hand in its own through
  `AppConfig::text_input`);
- the release from a tag. From 3050 (done): the `steam-deck` exporter
  fills `Exporter::host()` (`Host::Linux`), `container()` (the sniper
  SDK image, `export::SNIPER`) and `ci()` (`InCi::Build`), which the
  trait requires, so `export --plan` lists it and a tag's release builds
  it in the container through `export.yml` (the itch.io job skips the
  `steam-deck` package already); the plan's tests in
  `crates/cli/src/contract/export/tests.rs` and the `shuyi-ship`
  example's plan (its Steam Deck is a limit today) change with it;
- an engine-drawn keyboard (the game already has a letter grid; Nick
  chose Steam's keyboard for the Steam build, game 0903);
- the engine's profiles screen asking the system keyboard for a name
  when a controller opens its name box: 2380. It tests on the headless
  backend's keyboard, so it needs nothing from this ticket, nor this
  ticket from it.

**Estimated size:** about 900 lines (code 350, tests 350, docs 200).

## Implementation steps

1. Write `is_deck` and the start-time choice in `this_target()`, and the
   ADR amendments (ADR-0060 §5, ADR-0024 §5).
2. Add the `steam-deck` row to the desktop exporters, the `linux`
   export's warning, and a CI step that exports it in 3004's sniper
   container job, after `linux`, so the program is built once.
3. Add the fullscreen setting to the macroquad backend: where the facts
   say not windowed, fullscreen from the start and whatever the frame
   says. The scaling is 2333's `place` with the game's `ScaleMode`.
4. Add Deck pad detection and its `HelpKeys` names (positions stay
   positions).
5. Add `time_slept` and the `Resume` it sends, tested with two fake
   clocks.
6. Write the docs, and export an example.

## Acceptance criteria

- [ ] CI produces a `steam-deck` package for an example, built in
      3004's sniper container job. `tools/export-check/check.sh` finds
      no `GLIBC_` version above the floor in it (and 3071's audit
      passes, if 3071 is done).
- [ ] `this_target` gives `steam-deck` for a Deck in Game Mode, and
      `desktop` for a Deck in Desktop Mode and for a Linux PC, over
      made-up inputs, and `SHUYI_TARGET` wins over all three. A headless
      test with the `steam-deck` facts shows no Fullscreen row.
- [ ] The `steam-deck` package holds the same program as the `linux` one
      and a pack baked for `steam-deck`. The `linux` export of a game with
      an `assets@steam-deck` layer warns.
- [ ] `time_slept`: (3600 s, 0.02 s) is a sleep; (5 s, 5 s), (1 s,
      0.02 s) and a system clock that went back are none. A sleep sends
      one `Resume`, and the frame after it runs at most one tick step.
- [ ] `check --target steam-deck` fails a fixture whose screen needs the
      keyboard for a required action, and passes the examples.
- [ ] The help text on a fixture with `PadKind::SteamDeck` names the
      Deck's buttons (snapshot).
- [ ] On the Deck, the first screen's help names the Deck's buttons
      before any input (`ctx.device` starts on
      `PadKind::SteamDeck`; a test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `place` with `ScaleMode::Integer` (the scale and the letterbox)
  at 1280 × 800 and 1280 × 720; pad detection by ids; `is_deck` and
  `time_slept` as above.
- Integration: the export in CI; a `Resume` with no `Suspend` through the
  headless backend.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
