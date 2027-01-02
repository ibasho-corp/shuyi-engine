//! `check` drawing the screens a game lists, on a toy with two screens.

use std::rc::Rc;

use super::*;
use crate::contract::Answer;
use crate::contract::check::{CheckInput, CheckOutput, check};
use shuyi_assets::font::{FontAtlasDef, FontTable};
use shuyi_assets::image::{ImageInfo, ImageTable};
use shuyi_ui::frame::text::TextStyle;
use shuyi_ui::frame::{Cell, Rect, Rgb};
use shuyi_ui::text::Label;

/// The engine's own words for keys, which naming a key reads.
macro_rules! en {
    ($($line:literal),*) => {
        concat!(
            "{ \"keys.not_mapped\": \"none\", \"keys.arrows\": \"arrows\", ",
            "\"keys.chord_join\": \"+\", ",
            "\"bag.keys\": \"{n, plural, one {# key} other {# keys}}\"",
            $(", ", $line,)*
            " }"
        )
        .as_bytes()
    };
}

/// The toy's text: what its screens ask for.
static TEXT: &[(&str, &[u8])] = &[
    (
        "en.ron",
        en!(
            "\"options.sound\": \"Sound\"",
            "\"home.count\": \"{n} left\"",
            "\"home.help\": \"Help\""
        ),
    ),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("palette.ron", PALETTE),
];

/// The same files with the screens' own keys removed.
static BARE: &[(&str, &[u8])] = &[
    ("en.ron", en!()),
    ("font/atlas.png", ATLAS_PNG),
    ("font/atlas.ron", ATLAS_RON),
    ("keymap.ron", KEYMAP),
    ("palette.ron", PALETTE),
];

type Toy = Ctx<BasicData<UiAction>>;

/// The toy's list of its screens.
type ToyScreens = fn(&mut Toy) -> Vec<Box<dyn Screen<BasicData<UiAction>>>>;

/// A screen that draws what its function says.
struct Page(&'static str, fn(&Toy) -> String);

impl Screen<BasicData<UiAction>> for Page {
    fn name(&self) -> &'static str {
        self.0
    }

    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(Vec::new())
    }

    fn update(&mut self, _: &mut Toy, _: &FrameInput<UiAction>) -> Transition<BasicData<UiAction>> {
        Transition::None
    }

    fn draw(&self, ctx: &Toy, buf: &mut GlyphBuffer) {
        let text = ctx.palette.engine(shuyi_ui::frame::EngineColor::Text);
        let bg = ctx.palette.engine(shuyi_ui::frame::EngineColor::Background);
        buf.print(0, 0, &(self.1)(ctx), text, bg);
    }
}

fn options(ctx: &Toy) -> String {
    ctx.text("options.sound").to_owned()
}

fn count(ctx: &Toy) -> String {
    ctx.text_with("home.count", &[("n", &2)])
}

fn help(ctx: &Toy) -> String {
    ctx.label(&Label::Key {
        key: "home.help".into(),
        args: Vec::new(),
    })
}

fn pages(
    files: &'static [(&'static str, &'static [u8])],
    screens: ToyScreens,
) -> Answer<CheckOutput> {
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    let game =
        BasicGame::new(app, Layer::table("files", files), |_| Box::new(Hello)).screens(screens);
    check(&BasicTools::new(game), &CheckInput::default())
}

fn errors(answer: &Answer<CheckOutput>) -> Vec<(&str, &str)> {
    let output = answer.result.as_ref().expect("an output");
    output
        .errors
        .iter()
        .map(|e| (e.code.as_deref().unwrap_or_default(), e.message.as_str()))
        .collect()
}

fn warnings(answer: &Answer<CheckOutput>) -> Vec<&str> {
    let output = answer.result.as_ref().expect("an output");
    output.warnings.iter().map(|w| w.message.as_str()).collect()
}

fn two(_: &mut Toy) -> Vec<Box<dyn Screen<BasicData<UiAction>>>> {
    vec![
        Box::new(Page("options", options)),
        Box::new(Page("home", |ctx| count(ctx) + &help(ctx) + &options(ctx))),
    ]
}

#[test]
fn a_sound_game_passes() {
    let answer = pages(TEXT, two);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(warnings(&answer), Vec::<&str>::new());
    assert!(
        !answer.limits.iter().any(|l| l.contains("screen")),
        "{:?}",
        answer.limits
    );
}

#[test]
fn one_check_names_every_missing_key_and_each_screen_that_drew_it() {
    let answer = pages(BARE, two);
    assert!(!answer.ok);
    assert_eq!(
        errors(&answer),
        [
            (
                "SH2014",
                "text key `options.sound` isn't in the source text (drawn by `options`, `home`)"
            ),
            (
                "SH2014",
                "text key `home.count` isn't in the source text (drawn by `home`)"
            ),
            (
                "SH2014",
                "text key `home.help` isn't in the source text (drawn by `home`)"
            ),
        ]
    );
    assert_eq!(warnings(&answer), Vec::<&str>::new());
}

#[test]
fn a_value_under_the_wrong_name_and_a_number_as_text_fail() {
    let answer = pages(TEXT, |_| {
        vec![
            Box::new(Page("first", |ctx| {
                ctx.text_with("home.count", &[("count", &2)])
            })),
            Box::new(Page("second", |ctx| {
                ctx.text_with("home.count", &[("other", &2)])
                    + &ctx.text_with("bag.keys", &[("n", &"1")])
                    + &ctx.fill_text("{who}", "en", &[])
            })),
        ]
    });
    assert_eq!(
        errors(&answer),
        [
            (
                "SH2015",
                "text key `home.count`: nothing fills {n}: the screen passes `count`, `other` \
                 (drawn by `first`, `second`)"
            ),
            (
                "SH2016",
                "text key `bag.keys`: the plural `n` has no number, so it always reads as \
                 `other`: the screen passes `n` (drawn by `second`)"
            ),
            (
                "SH2015",
                "the text \"{who}\": nothing fills {who}: the screen passes no value (drawn by \
                 `second`)"
            ),
        ]
    );
}

#[test]
fn a_number_in_a_plural_passes() {
    let answer = pages(TEXT, |_| {
        vec![Box::new(Page("bag", |ctx| {
            ctx.text_with("bag.keys", &[("n", &1)])
                + &ctx.text_with("bag.keys", &[("n", &u64::MAX)])
        }))]
    });
    assert!(answer.ok, "{answer:?}");
}

#[test]
fn a_screen_that_panics_is_a_warning_and_the_check_passes() {
    let answer = pages(TEXT, |_| {
        vec![
            Box::new(Page("run", |_| panic!("no run is open"))),
            Box::new(Page("options", options)),
        ]
    });
    assert!(answer.ok, "{answer:?}");
    let warnings = warnings(&answer);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].starts_with("the screen `run` panicked while it was drawn, at ")
            && warnings[0].contains("screens.rs:")
            && warnings[0].ends_with(": no run is open"),
        "{warnings:?}"
    );
}

#[test]
fn a_panic_as_the_screens_are_made_is_a_warning() {
    let answer = pages(TEXT, |ctx| {
        let _ = ctx.text("made.nope");
        panic!("no save")
    });
    assert_eq!(
        errors(&answer),
        [(
            "SH2014",
            "text key `made.nope` isn't in the source text (drawn by `as the screens are made`)"
        )]
    );
    assert!(
        warnings(&answer)[0].starts_with("the screen `as the screens are made` panicked"),
        "{answer:?}"
    );
}

#[test]
fn what_the_screens_ask_as_they_are_made_is_listed_once() {
    let answer = pages(TEXT, |ctx| {
        let _ = ctx.text("made.nope");
        vec![
            Box::new(Page("options", options)),
            Box::new(Page("again", options)),
        ]
    });
    assert_eq!(
        errors(&answer),
        [(
            "SH2014",
            "text key `made.nope` isn't in the source text (drawn by `as the screens are made`)"
        )]
    );
}

#[test]
fn a_game_that_lists_no_screen_gets_a_limit() {
    let answer = pages(TEXT, |_| Vec::new());
    assert!(answer.ok, "{answer:?}");
    assert!(
        answer
            .limits
            .iter()
            .any(|l| l.contains("no screen was drawn")),
        "{:?}",
        answer.limits
    );
}

#[test]
fn a_context_or_a_game_that_cant_be_made_stops_the_draw() {
    let no_ctx = crate::game::draw_each_screen::<BasicData<UiAction>>(
        &mut || Err("no files".to_owned()),
        &|_| Vec::new(),
        &|_, _| Err("unused".to_owned()),
        &mut |_| {},
    );
    assert_eq!(no_ctx, Err("no files".to_owned()));
    let tools = tools(GOOD);
    let no_game = crate::game::draw_each_screen(
        &mut || tools.game.ctx(),
        &|_| vec![Box::new(Page("options", options))],
        &|_, _| Err("no module".to_owned()),
        &mut |_| {},
    );
    assert_eq!(no_game, Err("no module".to_owned()));
}

#[test]
fn screens_wait_for_content_that_loads() {
    let answer = check(&tools(BROKEN), &CheckInput::default());
    assert!(
        answer
            .limits
            .iter()
            .any(|l| l.contains("screens are drawn once")),
        "{:?}",
        answer.limits
    );
}

#[test]
fn outside_check_a_missing_key_still_panics() {
    let c = tools(BARE).game.ctx().expect("loads");
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = c.text("home.help");
    }));
    assert_eq!(panicked.is_err(), cfg!(debug_assertions));
}

/// A screen of proportional text in `fonts/title`, which has `C`, `a` and
/// `f` only: "Café" in the frame, and in a scene behind it.
fn cafe(name: &'static str, behind: bool) -> Box<dyn Screen<BasicData<UiAction>>> {
    Box::new(Proportional(name, behind))
}

struct Proportional(&'static str, bool);

impl Screen<BasicData<UiAction>> for Proportional {
    fn name(&self) -> &'static str {
        self.0
    }

    fn actions(&self) -> Option<Vec<UiAction>> {
        Some(Vec::new())
    }

    fn update(&mut self, _: &mut Toy, _: &FrameInput<UiAction>) -> Transition<BasicData<UiAction>> {
        Transition::None
    }

    fn draw(&self, _: &Toy, buf: &mut GlyphBuffer) {
        let images = ImageTable::new([("fonts/cells.png", ImageInfo::new(32, 16))].into());
        let page = images.id("fonts/cells.png").expect("the page");
        let title = FontAtlasDef::new(8, 16, [('C', 0), ('a', 1), ('f', 2)].into(), 4);
        let mut fonts = FontTable::new();
        let id = fonts.insert_cells("fonts/title", &title, page);
        let face = fonts.get(id).expect("the font");
        if self.1 {
            let black = Rgb::new(0, 0, 0);
            let mut scene = GlyphBuffer::new(10, 2, Cell::new(' ', black, black));
            scene.add_text(face, "Café", (0, 0), &TextStyle::new(id));
            buf.set_backdrop(Rc::new(scene), Rect::new(0, 4, 10, 2), (0.0, 0.0), 1);
        } else {
            buf.add_text(face, "Café", (0, 0), &TextStyle::new(id));
        }
    }
}

#[test]
fn a_character_no_font_can_draw_warns_once_naming_its_screens() {
    let answer = pages(TEXT, |_| {
        vec![cafe("menu", false), cafe("menu", false), cafe("shop", true)]
    });
    assert!(answer.ok, "{answer:?}");
    assert_eq!(
        warnings(&answer),
        [
            "the font `fonts/title` and its fallbacks can't draw 'é' (U+00E9) of the text \
          \"Café\" (drawn by `menu`, `shop`)"
        ]
    );
    let output = answer.result.as_ref().expect("an output");
    assert_eq!(output.warnings[0].code.as_deref(), Some("SH2017"));
}
