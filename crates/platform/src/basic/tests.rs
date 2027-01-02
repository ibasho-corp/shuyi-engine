//! `BasicGame` on the blank template's own files: its context, its
//! screens, its start in an `App` on the headless backend, the Harness,
//! and every problem of broken files.

use shuyi_assets::keymap::{Layout, UiAction};
use shuyi_assets::lang::LangCode;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::settings::Settings;
use shuyi_ui::{FrameInput, Transition};

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use core::cell::Cell;

use shuyi_assets::dialogue::{DialogueLimits, NoDirective, NoTokens, SceneRules, Tokens};
use shuyi_ui::dialogue::preview::{Play, PreviewScreen, PreviewView, Showing};
use shuyi_ui::dialogue::{DialoguePlayer, Plain};

use super::*;
use crate::app::App;
use crate::harness::{FRAME_DT, Harness};
use crate::headless::{HeadlessPlatform, Presented};
use crate::platform::Millis;

/// The formats a game adds, and its own part's pictures.
mod formats;
/// Its pack arriving in parts, as a web page streams it.
mod streamed;

include!("../../../ui/src/basic/template_files.rs");

/// Its files, with the dialogue preview's words in its language file.
static WITH_PREVIEW: &[(&str, &[u8])] = &[
    ("en.ron", include_bytes!("preview_en.ron")),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("palette.ron", PALETTE),
];

/// Its files with the keymap and the palette missing.
static BROKEN: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
];

type Data = BasicData<UiAction>;

/// A screen that draws `H` and quits on Cancel.
struct Hello;

impl Screen<Data> for Hello {
    fn name(&self) -> &'static str {
        "hello"
    }

    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(vec![UiAction::Cancel])
    }

    fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        if input.actions.contains(&UiAction::Cancel) {
            Transition::Quit
        } else {
            Transition::None
        }
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let text = ctx.palette.engine(shuyi_ui::frame::EngineColor::Text);
        buf.print(0, 0, "H", text, text);
    }
}

/// A second screen, for `screens`.
struct Other;

impl Screen<Data> for Other {
    fn name(&self) -> &'static str {
        "other"
    }

    fn update(&mut self, _: &mut Ctx<Data>, _: &FrameInput<UiAction>) -> Transition<Data> {
        Transition::None
    }

    fn draw(&self, _: &Ctx<Data>, _: &mut GlyphBuffer) {}
}

/// A module that puts a number on the context.
struct Marker;

impl Module<Data> for Marker {
    fn name(&self) -> &'static str {
        "marker"
    }

    fn install(&mut self, install: &mut shuyi_ui::module::Install<'_, Data>) {
        install.state(7_u8);
    }
}

fn one_marker(_: &Ctx<Data>) -> Vec<Box<dyn Module<Data>>> {
    vec![Box::new(Marker)]
}

fn two_markers(_: &Ctx<Data>) -> Vec<Box<dyn Module<Data>>> {
    vec![Box::new(Marker), Box::new(Marker)]
}

/// Who the demo is.
const DEMO: AppInfo = AppInfo::new("Demo", "com.example.demo", "0.1.0").with_storage("demo");

fn demo(files: &'static [(&'static str, &'static [u8])]) -> BasicGame<UiAction> {
    BasicGame::new(DEMO, Layer::table("files", files), |_| Box::new(Hello))
}

#[test]
fn it_starts_on_its_first_screen_in_the_keymaps_first_layout() {
    let game = demo(GOOD);
    assert_eq!((game.name(), game.storage_name()), ("Demo", "demo"));
    assert_eq!(game.app(), DEMO);
    let own_storage = BasicGame::<UiAction>::new(
        AppInfo::new("A", "com.example.a", "1.0.0"),
        game.files,
        |_| Box::new(Hello),
    );
    assert_eq!(own_storage.storage_name(), "com.example.a");
    assert_eq!(game.console_spec(), BASIC_CONSOLE);
    assert!(game.bundle().has("keymap.ron"));
    let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ctx.layout(), Some(Layout::named("Arrows")));
    assert_eq!(ctx.console, BASIC_CONSOLE);
    let started = game.game(ctx).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(started.screens(), ["hello"]);
    // With debug tools on, the module that reloads its files, alone.
    let names: Vec<&str> = started.modules().iter().map(|m| m.name).collect();
    assert_eq!(names, ["basic_reload"]);
    let small = ConsoleSpec::text(20, 10);
    assert_eq!(game.console(small).ctx().map(|c| c.console), Ok(small));
}

#[test]
fn every_screen_is_the_first_alone_until_said() {
    let game = demo(GOOD);
    let mut ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let names = |screens: Vec<Box<dyn Screen<Data>>>| -> Vec<&'static str> {
        screens.iter().map(|s| s.name()).collect()
    };
    assert_eq!(names(game.every_screen(&mut ctx)), ["hello"]);
    let game = game.screens(|_| vec![Box::new(Hello), Box::new(Other)]);
    assert_eq!(names(game.every_screen(&mut ctx)), ["hello", "other"]);
}

/// A private checkout's files: one in place of a public file, one of its
/// own.
static PRIVATE: &[(&str, &[u8])] = &[
    ("sprites/x.png", b"private x"),
    ("text/only.txt", b"only private"),
];

#[test]
fn its_private_files_are_read_before_every_other_layer() {
    let public: &'static [(&str, &[u8])] = &[("sprites/x.png", b"public x")];
    let game = BasicGame::<UiAction>::new(DEMO, Layer::table("files", public), |_| Box::new(Hello));
    let shown = |bundle: &Bundle, path: &str| bundle.display_path(path);
    assert_eq!(
        game.bundle().bytes("sprites/x.png").as_deref(),
        Some(&b"public x"[..])
    );

    // Not marked private by the game: `private` marks it.
    let game = game.private(Layer::table("private", PRIVATE));
    let bundle = game.bundle();
    assert_eq!(
        bundle.bytes("sprites/x.png").as_deref(),
        Some(&b"private x"[..])
    );
    assert_eq!(
        bundle.file("text/only.txt").as_deref(),
        Some("only private")
    );
    for path in ["sprites/x.png", "text/only.txt"] {
        assert_eq!(shown(&bundle, path), format!("private/{path}"));
        assert!(bundle.is_private(&shown(&bundle, path)), "{path}");
    }

    // A folder laid over the files (`run --watch`'s) stays under them: its
    // public placeholder never hides the private file.
    let watched: &'static [(&str, &[u8])] = &[
        ("sprites/x.png", b"public x, saved"),
        ("palette.ron", b"public palette"),
    ];
    let bundle = game.over(Layer::table("files", watched)).bundle();
    assert_eq!(
        bundle.bytes("sprites/x.png").as_deref(),
        Some(&b"private x"[..])
    );
    assert_eq!(
        bundle.file("palette.ron").as_deref(),
        Some("public palette")
    );
    assert!(!bundle.is_private(&shown(&bundle, "palette.ron")));

    // A second call replaces the first's layer.
    let empty: &'static [(&str, &[u8])] = &[];
    let bundle = game.private(Layer::table("private", empty)).bundle();
    assert_eq!(
        bundle.bytes("sprites/x.png").as_deref(),
        Some(&b"public x"[..])
    );
    assert!(!bundle.has("text/only.txt"));
}

#[test]
fn its_modules_are_installed_in_its_game_and_its_harness() {
    let game = demo(GOOD).modules(one_marker);
    let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let started = game.game(ctx).unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<&str> = started.modules().iter().map(|m| m.name).collect();
    // The engine's reload first, with debug tools on.
    assert_eq!(names, ["basic_reload", "marker"]);
    assert_eq!(started.ctx().module_state::<u8>(), Some(&7));
    assert_eq!(game.harness().ctx().module_state::<u8>(), Some(&7));
}

#[test]
fn a_game_at_another_screen_has_its_modules_and_no_reload() {
    let game = demo(GOOD).modules(one_marker);
    let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let started = game
        .game_at(ctx, Box::new(Hello))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(started.screens(), ["hello"]);
    let names: Vec<&str> = started.modules().iter().map(|m| m.name).collect();
    assert_eq!(names, ["marker"]);
}

/// A game whose own part is a greeting it reads from its files.
type Greeted = BasicData<UiAction, String>;

/// A screen of the greeted game that shows nothing.
struct Quiet;

impl Screen<Greeted> for Quiet {
    fn name(&self) -> &'static str {
        "quiet"
    }

    fn update(&mut self, _: &mut Ctx<Greeted>, _: &FrameInput<UiAction>) -> Transition<Greeted> {
        Transition::None
    }

    fn draw(&self, _: &Ctx<Greeted>, _: &mut GlyphBuffer) {}
}

/// A module made with the game's greeting, which it puts on the context.
struct Greeter(String);

impl Module<Greeted> for Greeter {
    fn name(&self) -> &'static str {
        "greeter"
    }

    fn install(&mut self, install: &mut shuyi_ui::module::Install<'_, Greeted>) {
        install.state(self.0.clone());
    }
}

#[test]
fn its_modules_are_made_from_its_own_part_on_its_context() {
    let game = BasicGame::<UiAction, String>::with_own(
        DEMO,
        Layer::table("files", GOOD),
        |_| Ok(String::from("Hello from its files")),
        |_| Box::new(Quiet),
    )
    .modules(|ctx| vec![Box::new(Greeter(ctx.game.own.clone()))]);
    let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let started = game.game(ctx).unwrap_or_else(|e| panic!("{e}"));
    let greeting = started.ctx().module_state::<String>();
    assert_eq!(greeting.map(String::as_str), Some("Hello from its files"));
    let h = game.harness();
    let greeting = h.ctx().module_state::<String>();
    assert_eq!(greeting.map(String::as_str), Some("Hello from its files"));
}

#[test]
fn a_module_that_cant_be_installed_is_the_games_error_and_the_loads() {
    let game = demo(GOOD).modules(two_markers);
    let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let error = game.game(ctx).err();
    assert_eq!(error, Some(ModuleError::SameName { name: "marker" }));
    let mut app = App::new(game.start());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    assert!(app.game().is_none());
    assert_eq!(app.errors(), Some("the module marker is installed twice"));
}

#[test]
fn an_app_shows_its_card_then_its_first_screen() {
    let mut app = App::new(demo(GOOD).start());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(p.last_frame(), Some(&Presented::Card(Card::text("Demo"))));
    let _ = app.frame(&mut p, Millis(16));
    let game = app.game().unwrap_or_else(|| panic!("{:?}", app.errors()));
    assert_eq!(game.screens(), ["hello"]);
    let shown = p.last_frame().and_then(Presented::buffer);
    assert_eq!(shown.and_then(|b| b.get(0, 0)).map(|c| c.glyph), Some('H'));
}

#[test]
fn its_crash_record_reaches_the_app() {
    let mut app = App::new(demo(GOOD).start());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    assert_eq!(app.crash_record(), None, "none until said");
    let game = demo(GOOD).crash_record(|game| game.top_screen().map(|name| format!("on {name}")));
    let mut app = App::new(game.start());
    let _ = app.frame(&mut p, Millis(32));
    assert_eq!(app.crash_record(), None, "loading");
    let _ = app.frame(&mut p, Millis(48));
    assert_eq!(app.crash_record().as_deref(), Some("on hello"));
}

/// The demo's hook: a lost focus hands the top screen Cancel, which quits
/// Hello.
const CANCEL_ON_FOCUS_LOST: crate::SystemHook<Data> = |game, event| {
    if event == crate::SystemEvent::FocusLost {
        game.act(UiAction::Cancel);
    }
};

/// An app of `game`'s start, its first screen loaded, after its window
/// lost focus.
fn unfocused(game: &BasicGame<UiAction>) -> App<Data> {
    let mut app = App::new(game.start());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    assert!(app.game().is_some(), "{:?}", app.errors());
    p.push_system(crate::SystemEvent::FocusLost);
    let _ = app.frame(&mut p, Millis(32));
    app
}

#[test]
fn its_background_and_its_hook_reach_its_start() {
    let start = demo(GOOD).start();
    assert_eq!((start.background, start.on_system.is_some()), (None, false));
    let app = unfocused(&demo(GOOD));
    assert_eq!(app.background(), <() as GameSettings>::BACKGROUND);
    assert!(!app.is_paused() && !app.has_quit());

    let paused = Background::KEEP_RUNNING.paused();
    let start = demo(GOOD).background(paused).start();
    assert_eq!(start.background, Some(paused));
    let app = unfocused(&demo(GOOD).background(paused));
    assert_eq!(app.background(), paused);
    assert!(app.is_paused());

    let start = demo(GOOD).on_system(CANCEL_ON_FOCUS_LOST).start();
    assert!(start.on_system.is_some());
    assert!(unfocused(&demo(GOOD).on_system(CANCEL_ON_FOCUS_LOST)).has_quit());
}

/// The scales `game`'s start asks for: its loading card's, its first
/// frame's, its frame's once the player picked `pick`, and its frame's
/// after "Restore defaults".
fn scales(game: &BasicGame<UiAction>, pick: ScaleMode) -> [ScaleMode; 4] {
    let seen = Rc::new(Cell::new(None));
    let kept = Rc::clone(&seen);
    let mut p = HeadlessPlatform::new();
    p.set_present_hook(Some(Box::new(move |frame: &crate::Frame<'_>| {
        kept.set(Some(frame.scale));
    })));
    let mut app = App::new(game.start());
    let mut frame = |app: &mut App<Data>, ms| {
        let _ = app.frame(&mut p, Millis(ms));
        seen.take().unwrap_or_else(|| panic!("no frame at {ms}"))
    };
    let card = frame(&mut app, 0);
    assert!(app.is_loading());
    let first = frame(&mut app, 16);
    let mut set = |app: &mut App<Data>, change: fn(&mut Settings<()>, ScaleMode), ms| {
        let game = app.game_mut().unwrap_or_else(|| panic!("not loaded"));
        game.ctx_mut().preview_settings(|s| change(s, pick));
        frame(app, ms)
    };
    let picked = set(&mut app, |s, pick| s.scale = Some(pick), 32);
    let restored = set(&mut app, |s, _| *s = s.restored(), 48);
    [card, first, picked, restored]
}

#[test]
fn its_scale_is_its_cards_its_first_frames_and_the_restored_one() {
    use ScaleMode::{Fit, Integer};
    assert_eq!(demo(GOOD).scale_mode(), Integer);
    assert_eq!(scales(&demo(GOOD), Fit), [Integer, Integer, Fit, Integer]);
    let filled = demo(GOOD).scale(Fit);
    assert_eq!(filled.scale_mode(), Fit);
    assert_eq!(scales(&filled, Integer), [Fit, Fit, Integer, Fit]);
}

/// A game's own settings, which say it fills the window.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Filled {
    dots: bool,
}

impl GameSettings for Filled {
    type Theme = ();
    const DEFAULT_SCALE: ScaleMode = ScaleMode::Fit;
}

/// The first screen of a game whose settings are [`Filled`].
struct Blank;

impl Screen<BasicData<UiAction, (), Filled>> for Blank {
    fn name(&self) -> &'static str {
        "blank"
    }

    fn update(
        &mut self,
        _: &mut Ctx<BasicData<UiAction, (), Filled>>,
        _: &FrameInput<UiAction>,
    ) -> Transition<BasicData<UiAction, (), Filled>> {
        Transition::None
    }

    fn draw(&self, _: &Ctx<BasicData<UiAction, (), Filled>>, _: &mut GlyphBuffer) {}
}

#[test]
fn a_game_says_its_scale_in_its_settings_or_in_its_builder_never_in_both() {
    use ScaleMode::{Fit, Integer};
    let game: BasicGame<UiAction, (), Filled> =
        BasicGame::new(DEMO, Layer::table("files", GOOD), |_| Box::new(Blank));
    assert_eq!(game.scale_mode(), Fit);
    let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ctx.game.default_scale(), Fit);
    assert_eq!(ctx.settings().game, Filled::default());
    for here in [Integer, Fit] {
        let errors = game.scale(here).data().unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(
            errors[0].to_string(),
            format!(
                "files: the scale is said twice: GameSettings::DEFAULT_SCALE is Fit and \
                 BasicGame::scale is {here:?}; keep one"
            )
        );
    }
}

/// A screen type per number, for a game that names many.
struct Numbered<const N: u8>;

impl<const N: u8> Screen<Data> for Numbered<N> {
    fn name(&self) -> &'static str {
        "numbered"
    }

    fn update(&mut self, _: &mut Ctx<Data>, _: &FrameInput<UiAction>) -> Transition<Data> {
        Transition::None
    }

    fn draw(&self, _: &Ctx<Data>, _: &mut GlyphBuffer) {}
}

#[test]
fn a_game_pauses_over_eight_types_of_screen_and_says_so_past_them() {
    let eight = demo(GOOD)
        .pause_on_focus_lost::<Numbered<1>>()
        .pause_on_focus_lost::<Numbered<2>>()
        .pause_on_focus_lost::<Numbered<3>>()
        .pause_on_focus_lost::<Numbered<4>>()
        .pause_on_focus_lost::<Numbered<5>>()
        .pause_on_focus_lost::<Numbered<6>>()
        .pause_on_focus_lost::<Numbered<7>>()
        .pause_on_focus_lost::<Numbered<8>>()
        // Named again, it takes no more room.
        .pause_on_focus_lost::<Numbered<1>>();
    assert!(eight.data().is_ok());
    assert_eq!(eight.start().pause_over.len(), 8);
    let mut game = eight.game(eight.ctx().unwrap()).unwrap();
    game.push(Box::new(Numbered::<8>));
    let mut h = eight.harness_on(game);
    h.system(crate::SystemEvent::FocusLost);
    assert_eq!(h.screens().last(), Some(&"pause"));

    let errors = eight
        .pause_on_focus_lost::<Numbered<9>>()
        .data()
        .unwrap_err();
    assert_eq!(
        errors[0].to_string(),
        "files: the game names more than 8 types in BasicGame::pause_on_focus_lost"
    );
}

#[test]
fn its_harness_pauses_and_hears_the_system_as_its_start_says() {
    let mut h = demo(GOOD).harness();
    assert_eq!(h.app().background(), <() as GameSettings>::BACKGROUND);
    h.system(crate::SystemEvent::FocusLost);
    assert!(!h.app().is_paused() && !h.quit_requested());

    let mut h = demo(GOOD)
        .background(Background::KEEP_RUNNING.paused())
        .harness();
    h.system(crate::SystemEvent::FocusLost);
    assert!(h.app().is_paused());

    let mut h = demo(GOOD).on_system(CANCEL_ON_FOCUS_LOST).harness();
    h.system(crate::SystemEvent::FocusLost);
    assert!(h.quit_requested());
}

#[test]
fn its_record_is_in_a_release_builds_report_only_when_said() {
    assert!(!demo(GOOD).records_play_in_release(), "off until said");
    assert!(
        demo(GOOD)
            .crash_record_in_release()
            .records_play_in_release()
    );
}

#[test]
fn broken_files_give_every_problem_to_ctx_and_to_the_load() {
    let game = demo(BROKEN);
    let errors = game.ctx().err().unwrap_or_default();
    let lines: Vec<&str> = errors.lines().collect();
    assert!(
        lines.iter().any(|l| l.starts_with("files/keymap.ron")),
        "{errors}"
    );
    assert!(
        lines.iter().any(|l| l.starts_with("files/palette.ron")),
        "{errors}"
    );
    let mut app = App::new(game.start());
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    assert!(app.game().is_none());
    assert_eq!(app.errors(), Some(errors.as_str()));
}

#[test]
fn the_harness_plays_a_key() {
    let mut h = demo(GOOD).harness();
    assert_eq!(h.top_screen(), "hello");
    h.keys("Backspace");
    assert!(h.quit_requested());
}

#[test]
#[should_panic(expected = "files/keymap.ron")]
fn the_harness_of_broken_files_panics_with_their_problems() {
    let _ = demo(BROKEN).harness();
}

#[test]
fn a_game_is_copied_and_shown_by_its_name() {
    let game = demo(GOOD);
    let copy = game;
    assert_eq!(game.name(), copy.clone().name());
    let shown = format!("{game:?}");
    assert!(
        shown.starts_with("BasicGame { app: AppInfo { name: \"Demo\""),
        "{shown}"
    );
}

/// The demo's dialogue screen: Confirm reads on, and it pops after its
/// last line.
struct Talk(DialoguePlayer<Plain>);

impl Screen<Data> for Talk {
    fn name(&self) -> &'static str {
        "talk"
    }

    fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        if input.actions.contains(&UiAction::Confirm) {
            self.0.advance();
            if self.0.is_finished() {
                return Transition::Pop;
            }
        }
        Transition::None
    }

    fn draw(&self, _: &Ctx<Data>, _: &mut GlyphBuffer) {}
}

impl PreviewScreen<Data> for Talk {
    fn showing(&self) -> Showing {
        Showing::of(&self.0)
    }
}

/// What the demo hands its preview: its limits, and its talk.
struct DemoPreview;

impl PreviewGame<Data> for DemoPreview {
    type Directive = NoDirective;
    type Rules = DemoRules;

    fn rules(&self, _: &Ctx<Data>) -> DemoRules {
        DemoRules(LIMITS)
    }

    fn play(
        &self,
        _: &mut Ctx<Data>,
        play: &Play<'_, NoDirective>,
    ) -> Box<dyn PreviewScreen<Data>> {
        Box::new(Talk(play.player(Plain)))
    }
}

/// The engine's usual limits, in a box of 40 × 3.
const LIMITS: DialogueLimits = DialogueLimits::new(40, 3);

/// The rules the demo's scenes are checked against.
struct DemoRules(DialogueLimits);

impl SceneRules<NoDirective> for DemoRules {
    fn limits(&self) -> &DialogueLimits {
        &self.0
    }

    fn tokens(&self) -> &dyn Tokens {
        &NoTokens
    }
}

/// A folder of one scene of one line, `words`.
fn scenes(words: &str) -> Layer {
    let files = BTreeMap::from([("dusk.dlg".to_owned(), scene(words))]);
    Layer::owned("scenes".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"))
}

fn scene(words: &str) -> Vec<u8> {
    format!("@scene dusk\n> {words}\n@end\n").into_bytes()
}

type Preview = DialoguePreview<Data, DemoPreview>;

fn preview_view(h: &Harness<Data>) -> PreviewView {
    let preview = h
        .screen::<Preview>()
        .unwrap_or_else(|| panic!("no preview"));
    preview.view(h.ctx())
}

#[test]
fn its_preview_plays_a_scene_of_the_folder_and_its_saved_file_again() {
    let folder = scenes("The moon is up.");
    let mut h = demo(WITH_PREVIEW)
        .modules(one_marker)
        .preview_harness(folder, DemoPreview);
    assert_eq!(h.ctx().module_state::<u8>(), Some(&7), "its modules");
    h.wait(FRAME_DT);
    let view = preview_view(&h);
    assert_eq!(view.scenes.len(), 1);
    assert_eq!(view.scenes[0].id, "dusk");
    // Play it.
    h.keys("Enter");
    let view = preview_view(&h);
    let playing = view.playing.unwrap_or_else(|| panic!("not playing"));
    assert_eq!((playing.scene.as_str(), playing.finished), ("dusk", false));
    assert_eq!(view.lines[0].words, "The moon is up.");
    // The writer saves the file: it is read again.
    h.watch_files(true);
    h.change_file(folder, "dusk.dlg", scene("The garden sleeps."));
    h.wait(FRAME_DT);
    assert_eq!(preview_view(&h).lines[0].words, "The garden sleeps.");
    // Read on past its one line: the scene is over.
    h.keys("Enter");
    assert!(preview_view(&h).playing.is_some_and(|p| p.finished));
}

#[test]
fn its_preview_starts_after_its_card_with_no_debug_screen() {
    let mut app = App::new(demo(WITH_PREVIEW).preview_start(Ok(scenes("Hi.")), DemoPreview));
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    assert_eq!(p.last_frame(), Some(&Presented::Card(Card::text("Demo"))));
    let _ = app.frame(&mut p, Millis(16));
    let game = app.game().unwrap_or_else(|| panic!("{:?}", app.errors()));
    assert_eq!(game.top_screen(), Some("dialogue_preview"));
    assert!(!game.ctx().debug_tools);
}

#[test]
fn a_folder_that_couldnt_be_read_is_the_previews_error() {
    let unread = Err("scenes: no such folder".to_owned());
    let mut app = App::new(demo(WITH_PREVIEW).preview_start(unread, DemoPreview));
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    assert!(app.game().is_none());
    assert_eq!(app.errors(), Some("scenes: no such folder"));
}

#[test]
fn a_preview_whose_module_cant_be_installed_is_the_loads_error() {
    let game = demo(WITH_PREVIEW).modules(two_markers);
    let mut app = App::new(game.preview_start(Ok(scenes("Hi.")), DemoPreview));
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    assert_eq!(app.errors(), Some("the module marker is installed twice"));
}

/// The fixture `name` of this test's dropped files, by its whole path:
/// wasm32's tests run in another folder.
#[cfg(feature = "std")]
fn dropped(name: &str) -> String {
    format!("{}/src/basic/drop/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
#[cfg(feature = "std")]
fn a_scene_dropped_on_the_preview_joins_its_folder_and_plays_again_dropped_changed() {
    use crate::script::{Script, Step};
    use shuyi_ui::FileDrops;
    let empty =
        Layer::owned("scenes".to_owned(), BTreeMap::new()).unwrap_or_else(|e| panic!("{e:?}"));
    let mut h = demo(WITH_PREVIEW).preview_harness(empty, DemoPreview);
    // Nothing is listed: where files can't be dropped, the note says to
    // save one, and where they can, to drop one.
    let note = |h: &Harness<Data>| preview_view(h).note;
    assert_eq!(
        note(&h).as_deref(),
        Some("No scenes: save a .dlg file in the folder")
    );
    let facts = h.ctx().platform.clone().with_file_drops(FileDrops::Heard);
    h.ctx_mut().platform = facts;
    assert_eq!(
        note(&h).as_deref(),
        Some("No scenes: drop a .dlg file here")
    );
    // A file of another kind is left out.
    h.drop_file("notes.txt", b"not a scene".to_vec());
    assert_eq!(preview_view(&h).scenes, []);

    let drop = |name: &str| Step::Drop(dropped(name));
    Script::new(vec![drop("first/dusk.dlg")]).play(&mut h);
    let view = preview_view(&h);
    assert_eq!(view.scenes.len(), 1);
    assert_eq!(
        (view.scenes[0].file.as_str(), view.scenes[0].id.as_str()),
        ("dusk.dlg", "dusk")
    );
    assert_eq!(view.note, None);
    h.keys("Enter");
    assert_eq!(preview_view(&h).lines[0].words, "The moon is up.");
    // The writer changes it and drops it again: it plays again.
    Script::new(vec![drop("changed/dusk.dlg")]).play(&mut h);
    h.wait(FRAME_DT);
    let view = preview_view(&h);
    assert_eq!(view.scenes.len(), 1);
    assert_eq!(view.lines[0].words, "The garden sleeps.");
    assert!(view.playing.is_some_and(|p| !p.finished));
}

#[test]
fn a_game_whose_text_lacks_the_drop_note_shows_the_folders() {
    let empty =
        Layer::owned("scenes".to_owned(), BTreeMap::new()).unwrap_or_else(|e| panic!("{e:?}"));
    // The preview's words as a game had them before the drop's note.
    let words = String::from_utf8_lossy(include_bytes!("preview_en.ron"));
    let words = words
        .lines()
        .filter(|line| !line.contains("no_scenes_drop"))
        .collect::<Vec<_>>()
        .join("\n");
    let files = BTreeMap::from([("en.ron".to_owned(), words.into_bytes())]);
    let older = Layer::owned("older".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"));
    let mut h = demo(WITH_PREVIEW)
        .over(older)
        .preview_harness(empty, DemoPreview);
    let facts = h
        .ctx()
        .platform
        .clone()
        .with_file_drops(shuyi_ui::FileDrops::Heard);
    h.ctx_mut().platform = facts;
    let note = preview_view(&h).note;
    assert_eq!(
        note.as_deref(),
        Some("No scenes: save a .dlg file in the folder")
    );
}

#[test]
#[cfg(feature = "std")]
fn the_previews_start_hears_a_drop() {
    use crate::dropped::DroppedFile;
    let empty = Layer::owned("scenes".to_owned(), BTreeMap::new());
    let mut app =
        App::new(demo(WITH_PREVIEW).preview_start(empty.map_err(|e| e.to_string()), DemoPreview));
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    let dusk = DroppedFile::new(r"C:\writer\dusk.dlg", scene("Hi."));
    p.push_system(crate::SystemEvent::FilesDropped(vec![dusk]));
    let _ = app.frame(&mut p, Millis(32));
    let game = app.game().unwrap_or_else(|| panic!("{:?}", app.errors()));
    let files = game
        .ctx()
        .module_state::<shuyi_ui::dialogue::preview::DialogueFiles>();
    let names: Vec<_> = files.map_or_default(|f| f.files().map(|(path, _)| path).collect());
    assert_eq!(names, ["dusk.dlg"]);
}

#[test]
fn files_that_couldnt_be_read_are_its_one_problem_and_its_pack_has_its_stamp() {
    let game = demo(GOOD);
    assert_eq!(game.pack_stamp(), "com.example.demo 0.1.0");
    assert_eq!(game.bake().stamp(), game.pack_stamp());
    assert_eq!(game.made().game, game.pack_stamp());
    let why = "the game's files, demo.pack, aren't beside the program";
    let unread = game.files_unreadable(why);
    let errors = unread.data().unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        (errors[0].file.as_str(), errors[0].message.as_str()),
        ("files", why)
    );
    assert_eq!(
        unread.ctx().err().as_deref(),
        Some(format!("files: {why}").as_str())
    );
}

/// The blank template's files with an empty English pack: a game written
/// in another language.
static IN_FRENCH: &[(&str, &[u8])] = &[
    ("en.ron", EN),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("lang/en/lang.ron", b"(name: \"English\", made_by: Machine)"),
    ("lang/en/ui.ron", b"[]"),
    ("palette.ron", PALETTE),
];

#[test]
fn a_game_says_which_language_it_is_written_in_and_bakes_its_packs() {
    fn french() -> SourceLang {
        let code = LangCode::new("fr").unwrap_or_else(|| panic!("a tag"));
        SourceLang::new(code, "Français")
    }
    // English until said: an `en` folder is then its own language twice.
    assert!(demo(IN_FRENCH).data().is_err());
    let game = demo(IN_FRENCH).written_in(french);
    let data = game.data().unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(data.lang().source_lang(), &french());
    assert_eq!(
        game.bake().kinds(),
        ["english", "palette", "font atlas", "language pack"]
    );
    let plain = demo(GOOD);
    assert_eq!(plain.bake().kinds(), ["english", "palette", "font atlas"]);
    let data = plain.data().unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(data.lang().source_lang(), &SourceLang::default());
}
