---
id: "3201"
title: "A credits screen: the rolling list of a game's credits, grouped, with title, author, license and link"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3201 — A credits screen
> **Sprint of 2026-12-15:** **Either order with 4103:** if 4103 is done, the credits screen takes its look; if not, 4103 does.


## Context

A request from the game.

1. **The game ticket:** game#1211, which deletes the game's own credits
   screen once this lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1211-use-the-engines-credits-screen.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** show every third-party work a game
   uses, grouped by kind, each with its title, author, license and
   link (what CC BY asks for), rolling up by itself, with the player
   able to pause it or scroll it by hand.
3. **The friction numbers:** no friction review: found by the
   game/engine boundary audit of 2026-11-03. The game's
   `CreditsScreen` (`crates/ui/src/screens/credits.rs`, `view.rs` and
   `glyph.rs`, about 270 production lines and 640 of tests) names no
   game concept. It reads this engine's `shuyi_assets::credits::Credits`
   by `CreditGroup::ALL`; its only game inputs are a music cue and wrap
   widths hard-coded for a 100-cell console. 2223 left this screen Out
   until a game asks, and `skills/shuyi-ship/SKILL.md` tells every game
   to write its own.
4. **The generic shape:** `shuyi_ui::screens::credits::CreditsScreen<G>`,
   given a `&Credits` (what `credits::merge` makes), beside `options`,
   `profiles` and `key_bindings`. Its view (`CreditsView`) is plain data
   and `credits::glyph::paint` paints it. The list is wrapped to the
   console the frame is drawn on (`ctx.console`), so it works on a
   50-cell handheld as well as a 100-cell PC.
5. **An example from a game that isn't tactics:** a farming game with
   CC-BY music and a CC0 tile pack opens the same rolling list from its
   main menu, and a platformer shows it after its last level.

What came after this ticket was written, checked on 2026-12-22:

- `shuyi verify --complete` looks for a screen by its name, `"credits"`
  unless `ship.credits` says another
  (`crates/cli/src/contract/verify/ship.rs:115` and 454), and fails with
  SH2211. The engine's other screens each have a public `NAME`
  (`PauseMenu::NAME`, `crates/ui/src/screens/run.rs:148`).
- `Motion::Reduced` (`crates/ui/src/settings.rs`) says nothing slides for
  show, and this list rolls by itself.
- The engine's screens take the pointer beside the keys (ADR-0134).

Amended 2026-12-22 (audit): the screen has the name the ship bar looks
for, starts stopped under reduced motion and scrolls by the wheel, and it
lands before the new game's title, so nobody writes a stand-in for it.

Amended 2026-12-28 (game#0907): a section of plain text among the groups.

## Nick input

None.

## Scope

**In:**
- `CreditsScreen::NAME`, a public constant, `"credits"`, which
  `Screen::name` returns.
- `crates/ui/src/screens/credits.rs` with `view.rs` and `glyph.rs`,
  ported from the game's screen (behavior unchanged but for reduced
  motion, the wheel and an empty list):
  - rows: each group with entries under its heading, a blank row, then
    each entry as `credits.entry` (`{title}`, `{author}`) and
    `license · source`, wrapped with `shuyi_assets::text::word_wrap`;
  - rolling: a row every `row_secs` (default 0.5), a rest of
    `rest_secs` (default 2.0) at the top and the bottom, at most once
    round the list in one frame; a list that fits stays put;
  - `UiAction::Up`/`Down` stop rolling and scroll a row (`MenuSound::Move`,
    silent at the ends), `Confirm` toggles rolling (`Select`), `Cancel`
    pops (`Cancel`). `actions()` declares those four through
    `ui_actions`;
  - the wheel stops rolling and scrolls a row a notch, away from the
    player showing the rows before, as a `Menu`'s does;
  - with `ctx.settings().motion` at `Motion::Reduced` the list starts
    stopped, and Confirm still rolls it. (Not `shows_idle_motion`, which
    is off in captures too);
  - with no credits (a new game's list is empty), the title, the line
    `credits.none` and the help. Nothing rolls.
- Builders: `CreditsScreen::new(ctx, &Credits)`, `.with_music(cue)`
  (asked for once on the first update; none by default),
  `.rolling(row_secs, rest_secs)`, and `.painted_by(paint, layout)`
  like `ProfilesScreen::painted_by`.
- **A section of plain text:** `.with_section(CreditsPlace, heading,
  lines)`, with `CreditsPlace` one of `First`, `Before(CreditGroup)`,
  `After(CreditGroup)` and `Last`: a heading and lines of the game's own
  words (who made the game, a thank-you, how something was made), by text
  key. It scrolls with the list, its lines are wrapped as an entry's title
  is, and it has a `CreditRowKind` of its own, so a painter can tell it
  apart. Several at one place keep the order given. A list with a section
  and no credits shows the section, not `credits.none`.
- `CreditsLayout` (rows shown, wrap width per `CreditRowKind`) and
  `glyph::layout(ConsoleSpec)`: a panel 2 cells in from each side and
  3 rows shorter than the console, so 100 × 32 gives 25 rows and
  widths 91/89/87, exactly the game's today.
- Text keys as constants, the game's names: `credits.title`,
  `credits.group.{music,sound_effects,art,fonts,software}`,
  `credits.entry`, `credits.help.rolling`, `credits.help.stopped`, and
  one new one, `credits.none`.
- `CreditsView` and `CreditRowView` are `#[non_exhaustive]` with
  constructors (ADR-0039); `CreditRowKind` is a plain enum. Additive:
  no break to the public API.
- Docs: `screens.rs`'s module comment, `skills/shuyi-screen/SKILL.md`'s
  list of ready-made screens, `skills/shuyi-ship/SKILL.md` step 5 (use
  this screen instead of writing one), and the book's
  `site/content/learn/book/games-and-screens.md`, *The engine's own
  screens and widgets*.

**Either order with 4134:** if 4134 is done, the credits screen paints its
Back mark (`paint_back_mark`, `BACK_WIDGET`), and a click on it does what
Cancel does; if not, nothing to do (4134 adds the mark here with the
others).

**Either order with 2351:** if 2351 is done, the credits keys' English
goes in its engine English file; if not, put it in
`crates/ui/src/toy/en.ron` (2351 moves it with the rest).

**From 2371 (done):** the credits' painter takes a `WidgetLook`, the
screen's own by `Ctx::widget_look()`, as `screens/options/glyph.rs` does
(ADR-0289), with a layout for a 50 × 15 console and a one-bit snapshot. A
painter for one bit alone only if that layout differs in structure.

**Either order with 4646:** if 4646 is done, the other screens' painters
are the pattern to follow; if not, nothing to do (Options' is).

**Out (do not do):**
- License lists, the credits pass of `check` and the credits in
  `NOTICES.txt` (2223): this screen only shows `Credits`, which 2223
  doesn't change.
- Opening the screen from a new game's title: 4083 does it, after this
  ticket.
- A screen of `NOTICES.txt` or of license texts.
- Hello, Grid opening it: it has no credits file until 2223.

## Implementation steps

1. Port the three files into `crates/ui/src/screens/credits*`, generic
   over `G: GameData`, with `EngineColor` roles (`Highlight` title,
   `Focus` headings, `Text` entries, `TextDim` details and marks).
   About 230 production lines; the game's file is the reference.
2. Take widths and rows from `CreditsLayout` instead of constants; the
   screen builds its rows in `new` from `(self.layout)(ctx.console)`.
3. Add the builders and the text-key constants, then the English
   (either-order clause above).
   Then the name, the wheel, reduced motion and the empty list.
4. Port the game's unit tests (`credits/tests.rs`,
   `credits/glyph/tests.rs`) on a toy `Ctx` with made-up credits, and
   add a glyph snapshot on 100 × 32 and one on 50 × 15.
5. Update the docs and skills listed; run `check-skills`.
6. The PR says the game's PR that moves the pin (game#1211) follows it.

## Acceptance criteria

- [x] `CreditsScreen::new(&ctx, &credits)` on a 100 × 32 console wraps
      headings, entries and details at 91, 89 and 87 characters.
- [x] Ported tests pass: rolling every `row_secs` after a rest, rest
      then restart at the bottom, at most once round per frame, Confirm
      toggles, cursor stops rolling, Cancel pops with its sound.
- [x] A test in `crates/cli/src/contract/verify/ship/tests.rs`: the
      bar's default `credits` is `CreditsScreen::NAME`, so a game whose
      controls list this screen passes the `credits` item with nothing
      set.
- [x] With `Motion::Reduced`, 10 seconds of frames change no row, and
      Confirm then rolls the list.
- [x] A notch of the wheel moves the list one row and stops it rolling.
- [x] An empty `Credits` shows `credits.none`.
- [x] A section at `First` is above the first group's heading, one
      `Before` and one `After` a group stand beside it, a long line wraps,
      and a section alone rolls with no `credits.none`.
- [x] `.with_music("m")` asks for `m` once; without it, no music request.
- [x] Snapshots of the glyph look at 100 × 32 and 50 × 15.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: rows, wrapping, scrolling, the wheel, rolling, reduced motion,
  an empty list, a section at each place, actions, sounds, music,
  view and help, on a toy context. Snapshot: the glyph look at two sizes.

## Completion notes

- `shuyi_ui::screens::credits::CreditsScreen<G>` with `CreditsView`,
  `CreditsLayout`, `CreditsPlace` and `glyph::{layout, paint, paint_in_look}`,
  ported from the game's screen, with the empty list, reduced motion, the
  wheel, sections of text and the builders the Scope lists. An entry with no
  license or link shows only what it has, and no detail row with neither.
- `PanelKind::Credits` (last) lets a game frame the panel as it does the
  other screens'.
- Built each frame from the console and the language, as `LogHistory` is.
- A click stops nothing: the pointer stops and scrolls by the wheel only,
  as the Scope says. A player with touch alone gets the Back mark from 4134
  and, if wanted later, 4135's scroll bar.
- The words are the game's keys in its language file (the toy's `en.ron`
  holds the English); built-in English is 2351.
- **Whoever lands second, 4134 (#1247):** the credits screen needs its Back
  mark (`paint_back_mark`, `BACK_WIDGET`, a click pops with the Cancel
  sound). **4135 (#1260):** nothing to reconcile; this screen keeps the
  `▲`/`▼` marks. **3257 (#1237):** both add to `screens.rs`'s module
  comment, the toy's `en.ron`, the book section and `shuyi-screen`.
- About 1,300 counted lines. It would split between the screen and its
  snapshots and builders, but the Scope is one screen.
- Coordinated: no peers told (the conductor's instruction).

Follow-ups: none
Game: game#1211 moves the pin and
deletes the game's screen.
Behaviour: shuyi-ui: `PanelKind` has a new kind, `Credits`, which a game's
`panel_look` is asked for on the credits screen.
