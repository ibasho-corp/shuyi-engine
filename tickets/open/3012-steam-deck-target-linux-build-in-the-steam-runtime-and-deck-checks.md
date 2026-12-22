---
id: "3012"
title: "Steam Deck target: a Linux build in the Steam Linux Runtime, 1280×800 fullscreen with integer scaling, Deck pad detection, resume after sleep, and the Deck Verified checks"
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
- **Which build a Deck runs.** *Display* below assumes the Deck runs a
  build of its own (`SHUYI_TARGET=steam-deck`). Before building that, find
  out from Steamworks' documentation whether Steam can hand a Deck a
  different Linux build from the one a Linux PC gets (a depot or a
  launch option of its own): if it can't, a Steam game ships one Linux
  build to both, and the `steam-deck` profile has to be chosen when the
  game starts, on the Deck, not when it is built. Steamworks has
  `ISteamUtils::IsSteamRunningOnSteamDeck`, which needs Steamworks
  (the game's 0903); a way that doesn't (an environment variable Steam
  sets, the system's own name) wasn't confirmed on 2026-11-29, and is
  for this ticket to verify on the Deck.
- **In Desktop Mode, the Deck's A button did nothing**, while the D-pad
  and B worked. Steam's default Desktop layout sends keys, not a pad:
  Enter for A, Escape for B, the arrow keys for the D-pad, Space for Y.
  The game binds Confirm to `f` only, so A had no action. That is the
  game's keymap (game#0265). A game made from the engine's template
  doesn't meet it: the template's Confirm takes Enter, as Hello, Grid's
  does.

## Nick input

None. Running it on a real Deck is 3013.

## Scope

**In:**
- **The `steam-deck` exporter** (3004):
  - it reuses the `linux` exporter's build (3004):
    `x86_64-unknown-linux-gnu` in the Steam Linux Runtime 3.0
    ("sniper") SDK container, in CI, with 3004's path remapping and
    path search, so the binary runs on the Deck's libraries. **Either
    order with 3071:** if 3071 is done, the exporter also runs its
    library audit against the `linux` list; if not, nothing to do (3071
    runs it in `steam-deck` when it lands). 3004 set
    the container up and recorded the image, so this exporter only adds
    `SHUYI_TARGET=steam-deck` to the build (see *Display*) and changes
    the package;
  - it writes a `tar.gz` with a launch script and the notices;
  - with `--release`, it keeps the debug file beside the package as
    3004's `linux` exporter does (for 3441's `shuyi crash --symbols`).
- **Display:**
  - the build sets `SHUYI_TARGET=steam-deck`, so `shuyi-app` takes its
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
    `Device::Pad(PadKind::SteamDeck)` in the Deck's build, not on the
    keyboard it doesn't have, so the first screen's help names the
    Deck's buttons before the player presses one (3053's Out leaves
    this here).
- **Resume after sleep.** The Deck freezes a sleeping process without a
  signal. When the macroquad backend sees more than 1 s between two
  frames, it sends `Resume` (3003), so the game never runs a burst of
  catch-up steps.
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
- the new-game wizard's Steam Deck part. Either order: if 2504 is done,
  add the Deck export to the built-in template's `target-steam-deck`
  part's CI matrix in this PR; if not, 2504 adds it;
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

## Implementation steps

1. Settle *Which build a Deck runs* (Context): read Steamworks'
   documentation on depots and launch options, and look on the Deck for a
   way to know it without Steamworks. If Steam can't hand the Deck a
   build of its own, the profile is chosen when the game starts: change
   steps 2 and 3 to that before writing the exporter, and record what was
   found in the completion notes.
2. Add the exporter over 3004's `linux` build, with
   `SHUYI_TARGET=steam-deck` set for the build, and a CI step that runs
   it in 3004's sniper container job.
3. Add the fullscreen setting to the macroquad backend: where the facts
   say not windowed, fullscreen from the start and whatever the frame
   says. The scaling is 2333's `place` with the game's `ScaleMode`
   (without 2333, integer through `console::layout`).
4. Add Deck pad detection and its `HelpKeys` names (positions stay
   positions).
5. Add the resume after a gap, with a test through the headless backend
   (a fake clock gap).
6. Write the docs, and export an example.

## Acceptance criteria

- [ ] CI produces a `steam-deck` package for an example, built in
      3004's sniper container job. `tools/export-check/check.sh` finds
      no `GLIBC_` version above the floor in it (and 3071's audit
      passes, if 3071 is done).
- [ ] The package's binary is built with `SHUYI_TARGET=steam-deck` (the
      exporter's test reads its build command), and a headless test
      with the `steam-deck` facts shows no Fullscreen row.
- [ ] A test: a frame gap of 5 s produces `Resume`, and at most one
      tick step.
- [ ] `check --target steam-deck` fails a fixture whose screen needs the
      keyboard for a required action, and passes the examples.
- [ ] The help text on a fixture with `PadKind::SteamDeck` names the
      Deck's buttons (snapshot).
- [ ] In the Deck's build, the first screen's help names the Deck's
      buttons before any input (`ctx.device` starts on
      `PadKind::SteamDeck`; a test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `place` with `ScaleMode::Integer` (the scale and the letterbox)
  at 1280 × 800 and 1280 × 720 (without 2333, `console::layout`); pad
  detection by ids.
- Integration: the export in CI; resume through the headless backend.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
