---
id: "2353"
title: "A generated pseudo-language and a Harness walk over every screen for cut text and text not from a key"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2511", "4073"]
nick_input: none
completed:
---

# 2353 — A generated pseudo-language and a walk over every screen


## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8. Three of them can show a game in a made-up language
built from the source text, so that a developer sees which text is cut
by its box and which text never went through translation:

- Godot's pseudolocalization
  (<https://docs.godotengine.org/en/stable/tutorials/i18n/pseudolocalization.html>):
  accented letters, doubled vowels, an expansion ratio, a prefix and a
  suffix, placeholders left alone.
- Unity's Localization package has a Pseudo-Locale with an Accenter, an
  Expander and an Encapsulator
  (<https://docs.unity3d.com/Packages/com.unity.localization@1.5/manual/Pseudo-Localization.html>).
- Unreal's localization tools can show leetified text to find text that
  isn't localized.
- Bevy has nothing built in.

Shuyi today:

- Language packs over English, with missing and stale entries shown in
  English (`crates/assets/src/lang.rs`), and `lang-status`, which lists
  them for a translator (`crates/cli/src/lang_status.rs`). Both are
  static: they read files, not screens.
- A debug language a game writes by hand: `GameData::debug_lang`, which
  `Ctx::effective_lang` shows only with debug tools on
  (`crates/ui/src/ctx.rs`). The toy's is three uppercase lines
  (`DEBUG_LANG` and `DEBUG_UI` in `crates/ui/src/toy.rs`).
- `check-text` is a line scanner over source (`crates/cli/src/check_text.rs`);
  2006 (done) runs it on the engine's own code. It can't see text a
  screen builds at run time.
- 2209 (done) checks at load that a dialogue line fits its box; 2302
  will add a `max_cells` per screen-text key and an overflow list in
  `lang-status`. Both cover text whose place is declared, before it is
  drawn.
- No tool can pick the language: `frame-png`, `run` and `scene` have no
  `--lang`, and the Harness has no setter (only `h.ctx_mut().lang`).

Why it matters:

- **The game first.** Visions of Shuyi will ship Japanese and Chinese
  made by a machine (game#0718, game#0725), and nobody on the project
  can read the Japanese. Translated text often takes more cells than
  English (a Japanese character takes two, 2301), and a screen that
  cuts it is found today only by someone looking. A pseudo-language
  shows every screen at about a third longer, in a build with debug
  tools, before a single line is translated.
- **Other 2D games.** Every game that ships in more than one language
  has the same question: does every screen survive translation?
- **The end goal (2026-10-19).** An agent can't look at every screen.
  A walk that answers in a list, run by the tests, and a `--lang` flag
  on `frame-png`, `run` and `scene`, give an agent and CI a check with
  no translator.

**A game already lists its screens.** `BasicGame::every_screen`
(`crates/platform/src/basic.rs`) builds each screen a short-path game
declares, and 4073 makes `check` draw them. So `check` finds cut text on
those screens with no test to write, and a hand-written stop is only for
a screen that needs play to reach.

Amended 2026-12-22 (audit): `check` looks for cut text on the screens a
game lists, stops are for the rest, and the engine's walk covers every
engine screen.

## Nick input

None.

## Scope

**In:**

- **The generator, `shuyi_assets::lang::pseudo`** (`crates/assets/src/lang/pseudo.rs`,
  `no_std` with `alloc` like the rest of the crate):
  - `pub const PSEUDO: &str = "qps-Ploc"`, the pseudo-locale tag Windows
    uses (`qps-ploc`), as a `LangCode` writes it (**from 2226, done:**
    `qps` is in ISO 639's range for local use, `qaa` to `qtz`, and
    `ploc`, four letters after the language, is a script subtag, so its
    canonical case is `Ploc`; `LangCode::parse("qps-ploc")` gives it).
  - `pub fn pseudo_text(text: &str, can_draw: &dyn Fn(char) -> bool) -> String`:
    1. everything between `{` and `}` is copied as it is, as
       `shuyi_core::text::split_tokens` reads them (the rule
       `tip::placeholders` keeps); an unclosed `{` and the rest of the
       text are copied as they are too;
    2. each ASCII letter outside them becomes the first of its accented
       forms that `can_draw` accepts, from a fixed table in the module
       (`a` → `á à â ä å ā`, `E` → `É È Ê Ë Ē`, and so on); a letter with
       none stays as it is, so an ASCII or 1-bit atlas gets plain letters;
    3. the text is lengthened to at least `w + ceil(w × 35 / 100)` cells,
       not counting the brackets, where `w` is `text_width` of the text
       outside placeholders: by doubling vowels from the start, then by
       `~` before the closing bracket if the vowels run out (whole
       numbers only);
    4. it is wrapped in `[` and `]`.
  - **From 2301 (done):** `pseudo_text` and `with_pseudo` also take
    the atlas's width table (a `CellWidths`) and measure with
    `text_width` over it.
  - **From 2348 (done):** `pseudo_text` reads a text with
    `Message::parse` (`shuyi_assets::message`, ADR-0127). It keeps a
    message's syntax as it is (argument names and types, branch
    selectors, `#`) and changes only the words inside its branches, and
    the property test checks each of `Message::forms`. A text that
    doesn't parse is changed as plain placeholders.
  - **Either order with 2390:** if 2390 is done, `fill` and
    `tip::placeholders` are built on `split_tokens` too, and
    `pseudo_text`'s step 1 walks it: a `Token` copied back as `{name}`,
    an `Unclosed` part as it is, and only `Text` parts changed; if not,
    walk `split_tokens` all the same, never a brace loop of its own, and
    2390 has nothing to move in `pseudo_text`.
  - `Lang::with_pseudo(self, can_draw: impl Fn(char) -> bool) -> Result<Self, String>`:
    adds a pack under `PSEUDO` with an entry for every English screen
    text, every data text and every dialogue line and caption
    (`LineText::One`), each with `source` today's English, and a
    `LangInfo` named `[Pseudo]`, `made_by: Machine`. It fails, naming the
    glyph or the code, if `can_draw` refuses `[`, `]` or `~`, or if a
    pack under `PSEUDO` exists.
  - **Either order with 2351:** if it is done, a game calls
    `with_pseudo` after `with_engine_english`, so the engine's own keys
    get pseudo text too, and the users below do so; if not, 2351 puts
    its `with_engine_english` calls before `with_pseudo`.
  - **From 4163 (done):** a short-path game's packs are read by
    `shuyi_assets::lang::from_bundle` (`read_languages` in
    `crates/ui/src/basic.rs`): `BasicData` adds the pseudo pack to what
    that function gives.
  - `LangPack::texts(&self) -> impl Iterator<Item = (&str, &str)>`: key
    and text of every screen and data entry and every one-text line, for
    the walk to name a key.
  - **From 2350 (done):** `with_pseudo` takes the English it copies
    from `Lang::texts` (`crates/assets/src/lang/texts.rs`; the rows
    whose `lang` is `None`), and `LangPack::texts` gives a pack's
    `Screen`, `Data` and `Dialogue` rows of the same walk: split the
    per-pack half of `Lang::texts` into one function over a pack, which
    `Lang::texts` and `LangPack::texts` both call, so a `TextPart` added
    later reaches the pseudo pack and the walk's key.
- **Builds with debug tools only.** `Ctx::effective_lang` treats
  `PSEUDO` as it treats the game's debug language: English unless
  `debug_tools` is on. A game adds the pack where it loads its text,
  under `shuyi_ui::DEBUG_TOOLS`. `GameData::debug_lang` is unchanged; a
  game keeps its own debug language if it has one.
  **From 2349 (done):** `Ctx::languages_offered` offers the game's
  debug language only with debug tools, and the first-start pick
  (`FirstLanguage::System`, in `Ctx`'s `pick_lang`) never takes it from
  the system (`Ctx::is_debug_lang`). Give `PSEUDO` the same two rules,
  with a test beside 2349's in `crates/ui/src/ctx/lang_tests.rs` (the
  toy's Language row then shows `[Pseudo]` after `Debug`); tools still
  pick it with `Harness::set_lang`.
- **Picking the language in tools:**
  - `Harness::set_lang(&mut self, code: &str) -> &mut Self` sets
    `ctx.lang` and redraws (`Game::redraw`, as `snapshot_as` does); a
    code that isn't a `LangCode` panics like a bad chord in a test
    script. A code with no pack shows English, as `Lang::text` does.
  - `Step::Lang(String)` in `shuyi_cli::frame_png`: played with
    `set_lang` in `Script::play`, checked by `Step::check`, read from
    `--lang <code>` by `Script::parse_step`. `frame_png::parse_args` and
    `contract::run::parse_args` pass `--lang` to `parse_step` beside
    `--keys`, `--pad` and `--wait`, so `frame-png`, `run` and `scene`
    take it. It is a step like the others: every step after it plays in
    that language. In the contract's JSON script it is
    `{"lang": "qps-Ploc"}`, so the MCP server (1133) gets it too.
  - The contract's schema changes, so regenerate `crates/cli/schemas/`
    and add the line in `crates/cli/schemas/versions.json`. A new
    step variant breaks no client, so `contract::VERSION` stays
    (ADR-0150).
  - **From 2566 (done):** the steps are `shuyi_platform::script::Step`
    (`crates/platform/src/script.rs`, re-exported as `frame_png::Step`):
    add `Lang(String)` there, played by `Script::play` with
    `Harness::set_lang` (as `Crank` is played with `Harness::crank`),
    read by `frame_png::parse_step`; make the link's plan
    (`script::frames`, and `link::check_play`) refuse it ("lang: not
    over the live link yet"), and a capture plan too
    (`capture::Plan::parse`, as it refuses a crank).
- **The walk, `shuyi_platform::harness::walk`** (`crates/platform/src/harness/walk.rs`,
  behind the `harness` feature, `no_std` with `alloc` like the Harness):
  - **One reader of a drawn frame**, which the walk and `check` share:
    `text_problems(buffer: &GlyphBuffer, pack: &LangPack, skip: &[Rect],
    allow: &[&str])`, giving the `Cut` and `NotFromKey` problems below
    without a screen's name, which the caller adds.
  - `pub struct Stop<G: GameData> { pub screen: &'static str, pub reach: fn(&mut Harness<G>), pub skip: Vec<Rect> }`:
    a screen, the script that opens it from the start, and the cells
    not to read (a map, a picture), as `shuyi_ui::frame::Rect`s.
  - `pub fn walk_text<G: GameData>(start: impl Fn() -> Harness<G>, stops: &[Stop<G>], allow: &[&str]) -> Vec<TextProblem>`.
    For each stop: a fresh Harness from `start`, `set_lang(PSEUDO)`,
    text speed `TextSpeed::Instant` (through `Ctx::preview_settings`, so
    a text box has finished showing), `reach`, then `text_problems`
    reads the glyph buffer's cells (`Game::buffer`) in reading order,
    outside `skip`. The walk turns on 4073's collector in `Ctx::text`,
    so a missing key is one more problem it lists and doesn't end it.
    Brackets pair in reading order over the whole buffer, so a text
    wrapped over rows keeps its pair.
  - `TextProblem`, with `Display` naming the screen and the cell:
    - `Missed { screen, shown }`: the stop's script ended on another
      screen (`shown` is `Harness::top_screen`);
    - `Cut { screen, x, y, row, key }`: a `[` whose `]` never comes, or a
      `]` with no `[` before it, at cell `(x, y)`, with `row` the text of
      that row. This is text cut by its box (the `cut` helper in
      `shuyi_ui::frame::draw` drops the closing bracket with the tail),
      clipped at the buffer's edge, or drawn over. `key` names the
      pseudo text (`LangPack::texts`) that starts with what is shown up
      to its first placeholder, when exactly one does;
    - `NotFromKey { screen, x, y, text }`: a run of two or more letters
      (`char::is_alphabetic`) outside every bracket pair: text that
      didn't come through `Ctx::text` or the pack's data. Digits,
      punctuation, symbols, box drawing and single letters (a keycap, a
      map glyph) are never reported. A string in `allow` (the player's
      own name, say) is not reported where it stands on the row.
  - **Rule 9:** cut text is a look, so the walk reads cells, as tests of
    a look may (`AGENTS.md` rule 9).
  - **From 2301 (done):** the walk skips wide-glyph continuation cells
    (`Cell::is_continuation`).
  - **From 4643 (done):** `Stop` is there as `ScreenStop`, as
    `shuyi_core` has a `Stop` in the same test prelude
    (`crates/platform/src/harness/text_sizes.rs`, built with
    `ScreenStop::new` and `with_skip`), its `skip` a `fn(ConsoleSpec) -> Vec<Rect>` and not
    a `Vec<Rect>`, as the cells change with the text size: this walk uses
    it, shares the cut finding of `check_text_sizes`, and runs at every
    offered size. The toy's and the engine screens' stops are in
    `crates/ui/tests/it/text_sizes.rs`.
  - **From 2323 (done):** a game offers text sizes
    (`GameData::text_sizes`), and a watched buffer notes the text it has
    no room for (`GlyphBuffer::watch_lost_text`, `lost_text`).
  - **From 2334 (done):** the walk also reads the buffer's text runs
    (`GlyphBuffer::texts()`), leaving out a run inside `skip`: a run
    with `cut` set is a `Cut`, and two or more letters of its text
    outside a bracket pair are a `NotFromKey`, each at the cell under
    the run's top-left with the run's text as `row`. A test screen
    draws a cut run.
- **`check` looks for cut text** on every screen the game lists: when
  the game's data holds the `PSEUDO` pack, the draw 4073 added
  (`BasicTools`, `crates/cli/src/basic.rs`) draws each screen of
  `every_screen` once more with `lang` at `PSEUDO`, and each `Cut` is a
  warning with a problem code (the first free `SH2nnn`), naming the
  screen, the row and the key. It reports no `NotFromKey`: a listed
  screen gives no `skip` and no `allow`, so a glyph map or a player's
  name would warn on every run of a sound game. `docs/contract.md` says
  so, and that the walk finds those. A game with no `PSEUDO` pack gets a
  limit saying cut text was not looked for.
- **Who runs the walk:**
  - the toy (`crates/ui/src/toy.rs`): `Toy::new` always adds the pack
    (it is a test game). It has no font, so its `can_draw` accepts every
    character and its text snapshots show the accents. A test in
    `crates/ui/tests/it/pseudo.rs` walks every screen the toy opens:
    its `home`, `menu`, `picker`, `gallery`, `lobby`, `talk` and
    `field`, and every engine screen: `OptionsScreen`,
    `KeyBindingsScreen`, `LayoutPickerScreen`, `ProfilesScreen`,
    `LevelSelect`, `PauseMenu` and `RunOver`. It calls `walk_text` once
    per start: `toy::game()`, `toy::lobby()`, a `Field` game as
    `crates/ui/tests/it/grid.rs` makes one, and a `Game` on the toy's
    context for an engine screen the toy never opens. A test compares
    the engine screens walked with the `impl<G: GameData> Screen<G> for`
    lines under `crates/ui/src/screens/`, so a new engine screen fails
    until it is walked;
  - `examples/hello-grid`: `Hello::load_from` adds the pack under
    `DEBUG_TOOLS` with `|c| font.draws(c)` (`FontAtlasDef::draws`,
    2350's one answer to "can the atlas draw this?"); a test in
    `examples/hello-grid/tests/it/pseudo.rs` walks `title`, `talk`,
    `stage` (its map in `skip`), `leave` and `end`, and the engine's
    `options` and `profiles` from the title;
  - **Either order with 4588:** if 4588 is done, the example has no `end`
    screen: walk `over` (the engine's `RunOver`) in its place; if not,
    walk `end`, and 4588 renames it.
  - the templates: the line in `BasicData::load`
    (`crates/ui/src/basic.rs`, 2511), so every game on the short path
    has the pack and so `check`'s warnings from its first commit, the
    template's grid stage too (2501 moved it onto `BasicData`). One
    template test, in the grid stage's `crates/game/tests/stage.rs`,
    walks `title` and the `stage` reached by play, its map in `skip`:
    the worked example of a stop. The blank template gets no test.
  - Fix what the walk finds in the engine's own screens
    (`crates/ui/src/screens/`, `crates/ui/src/widgets/`) and the toy's
    (its lobby's items are literals today, `Lobby::ITEMS`) when the fix
    is a few lines. Otherwise skip it with the stop's `skip` or the `allow`
    list, with a comment saying why, and write a ticket. Text an example
    doesn't translate yet (a dialogue scene it shows without
    `Lang::scene`) is skipped the same way.
- **Docs:** the `frame-png --help` text (`frame_png::usage`), `run`'s
  usage (`contract::run::usage`) and the steps paragraph of
  `docs/contract.md` name `--lang`; the doc comment of `walk` says how
  to list a game's stops.
- **For the game:** new items, a new `Step` variant and a new contract
  version. A game that matches `Step` needs an arm for `Lang`; a game
  that only builds steps needs nothing. Say so in the PR.
- **Size:** if the PR would pass about 600 changed lines (snapshots and
  schemas not counted), the walk and its runs on the toy, hello-grid
  and the grid template (steps 5 and 6, but not `text_problems` and
  `check`'s draw) go to a follow-up ticket written with the
  `write-ticket` skill (After MVP, blocked by 2353), with their
  acceptance criteria. The PR says so.

- **Either order with 3483** (Frame lint; written 2026-11-28 from the analysis of other engines): 3483 builds beside this ticket and its scope says what it takes from here. If 3483 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3483 does its part when it lands).

**Out (do not do):**

- The static overflow list per key (2302's `max_cells`) and the
  load-time box check for dialogue (2209): this walk is their runtime
  half, not a replacement.
- Reading 2329's `Layout::overflows()`: the walk reads what was drawn.
- Text in pictures (sprites), which the walk can't read. 2334's text
  runs are read (the clause above).
- Markup inside text files: 2347 keeps its styles out of them (its
  Out), and the ticket that adds markup adds it to what `pseudo_text`
  copies as it is.
- Walking 2352's machine-translated engine packs: the walk finds cut
  text by the pseudo-language's brackets, which a real language lacks.
  2352's Out leaves cut text to this walk, whose pseudo text covers the
  engine's keys too.
- Fake right-to-left text (Godot's `fake_bidi`): right-to-left is the
  parked research 2908.
- Pseudo text made of wide glyphs, or a longer expansion for short
  labels.
- The pseudo-language in a build without debug tools: a game adds the
  pack only under `DEBUG_TOOLS`, and `effective_lang` shows English
  without them.
- Translator files (the parked 2227) and machine translation.

## Implementation steps

1. Read `crates/assets/src/lang.rs` (`Lang`, `LangPack`, `Entry`,
   `text_width`, `entries`' placeholder rule), `lang/lines.rs`
   (`LineEntry`, `LineText`), `lang/source.rs` (`SourceText`),
   `tip::placeholders`, `Ctx::effective_lang` and the Harness
   (`crates/platform/src/harness.rs`). Check the *Either order* tickets
   (2226, 2301, 2334, 4643, 2346, 2348, 2350, 2351, 2390, 2501)
   for which are done.
2. Write `pseudo_text` with its accent table and its tests, then
   `Lang::with_pseudo` and `LangPack::texts`.
3. Gate `PSEUDO` in `Ctx::effective_lang`, with a test beside the debug
   language's in `crates/ui/src/ctx/tests.rs`. Add the pack in
   `Toy::new`.
4. Add `Harness::set_lang`, `Step::Lang` and `--lang`; regenerate the
   schemas (`cargo shuyi schema --out crates/cli/schemas`) and add
   their line to `versions.json`.
5. Write `text_problems`, then the draw in `PSEUDO` that `check` makes
   beside 4073's, its problem code and its page. Then the walk, `mod
   walk;` in `harness.rs`, and its tests in
   `crates/platform/tests/it/walk.rs`: two test screens on the toy
   (`Game::new(toy::ctx(), …, toy::hooks())`, as the other test screens
   in `crates/platform/tests/it/main.rs`), one that prints a literal and
   one that `cut`s a toy text key into a box too narrow for its pseudo
   text.
6. Add the walk to the toy's tests with the guard over the engine's
   screens, the pack to `BasicData::load`, and the pack and the walk to
   hello-grid and the grid template; fix or skip what it finds. The templates aren't
   formatted by `cargo fmt --all`: run the template job's checks too.
7. Write the docs, then run the gates.

## Acceptance criteria

- [ ] `pseudo_text` keeps every placeholder, starts with `[`, ends with
      `]`, is at least `w + ceil(w × 35 / 100)` cells without its
      brackets, and holds only characters `can_draw` accepts plus the
      text's own (property test).
- [ ] With an atlas of ASCII only, the pseudo text has no accented
      letter; with one that has `á`, it uses it (unit test).
- [ ] The pack `with_pseudo` makes covers every English screen text,
      data text and dialogue line, and `Lang::status` for the `PSEUDO`
      code lists nothing missing or stale (unit test).
- [ ] With `debug_tools` off, a `Ctx` whose `lang` is `PSEUDO` shows
      English (unit test).
- [ ] With `--lang` and the `PSEUDO` code, `frame-png` on the toy writes
      a picture other than the English one (`crates/cli/tests/it/toy.rs`),
      and `run` on hello-grid answers a `frame` that holds the pseudo
      text of `title.name`; `--lang 7` is an argument error for both
      (integration tests).
- [ ] On a test screen, a literal string is reported as `NotFromKey` and
      a label in a box too narrow for it as `Cut` naming its key, each
      with the screen's name (integration test).
- [ ] The walk finds no problem on the toy, hello-grid and the grid
      template, with every `skip` and `allow` commented.
- [ ] On a new blank game whose title prints a key's text into a box too
      narrow for its pseudo text, `check` still passes and warns, naming
      the screen and the key. A new blank and a new grid game get no
      such warning (integration tests).
- [ ] The toy's walk covers every `Screen` under
      `crates/ui/src/screens/`, and the test fails when one is left out.
- [ ] `shuyi-assets`, `shuyi-ui` and `shuyi-platform` still build for
      `thumbv7em-none-eabihf` (3005's gate).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `pseudo_text` on placeholders, unclosed braces, text with no
  vowels, empty text and a line break; `with_pseudo`'s errors; the
  `effective_lang` gate; `Harness::set_lang`; `Step::check` and
  `Script::parse_step` with a bad code.
- Property: the `pseudo_text` criteria above over random text and random
  atlases; `with_pseudo` keeps the placeholder rule of
  `pack_from_files` (text and source have the same placeholders).
- Snapshot / integration: an insta text snapshot (`Harness::snapshot`)
  of the toy's options screen in the pseudo-language; `frame-png` and
  `run` with `--lang`; the walk on the toy, hello-grid and the grid
  template; the walk failing on the test screens; `check` on a new
  blank game with a cut text.

## Completion notes

*(Filled in by the session that completes the ticket.)*
