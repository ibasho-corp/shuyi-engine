//! Every screen of the toy and of the engine fits both of the toy's text
//! sizes (ticket 4643): 80 × 40 cells, and 40 × 20 twice as big; and the
//! bigger consoles it grows to in another window (ticket 2376).

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use shuyi_core::save::SaveFormat;
use shuyi_platform::harness::{Harness, ScreenStop, check_text_sizes};
use shuyi_ui::frame::console::Aspect;
use shuyi_ui::message_log::{LogLine, MessageLog};
use shuyi_ui::platform_facts::StoragePlace;
use shuyi_ui::screens::key_bindings::KeyBindingsScreen;
use shuyi_ui::screens::language::LanguageScreen;
use shuyi_ui::screens::layout_picker::LayoutPickerScreen;
use shuyi_ui::screens::levels::LevelSelect;
use shuyi_ui::screens::log_history::LogHistory;
use shuyi_ui::screens::options::OptionsScreen;
use shuyi_ui::screens::pages::{PageHost, PageLayout};
use shuyi_ui::screens::profiles::ProfilesScreen;
use shuyi_ui::screens::question::QuestionScreen;
use shuyi_ui::screens::run::{PauseMenu, RunOver};
use shuyi_ui::screens::save_slots::SaveSlotsScreen;
use shuyi_ui::text::Label;
use shuyi_ui::toy::grid::Field;
use shuyi_ui::toy::plasma::PlasmaStage;
use shuyi_ui::toy::tick::DotStage;
use shuyi_ui::toy::{self, Home, Lobby, Toy, ToyCtx};
use shuyi_ui::{Game, Screen};

/// `ctx` with the toy offering its two text sizes, and its files in a
/// folder whose path is long.
fn two_sizes(mut ctx: ToyCtx) -> ToyCtx {
    ctx.game = Toy::default().with_two_text_sizes();
    ctx.console = ctx.game.console;
    let place = StoragePlace::Folder("C:/Users/odo/Documents/My Games/farm".to_owned());
    ctx.platform = ctx.platform.clone().with_storage_place(place);
    ctx
}

/// The toy at `screen`, with its hooks, offering its two sizes.
fn at(ctx: ToyCtx, screen: impl Screen<Toy> + 'static) -> Harness<Toy> {
    Harness::new(Game::new(two_sizes(ctx), Box::new(screen), toy::hooks()))
}

/// Opens the screen `make` makes over the one on top.
fn push<S: Screen<Toy> + 'static>(h: &mut Harness<Toy>, make: impl FnOnce(&ToyCtx) -> S) {
    let game = h.app_mut().game_mut();
    let game = game.unwrap_or_else(|| panic!("the toy isn't running"));
    let screen = make(game.ctx());
    game.push(Box::new(screen));
}

/// Fails with each problem the check finds from `start`.
#[track_caller]
fn assert_fits(start: impl Fn() -> Harness<Toy>, stops: &[ScreenStop<Toy>]) {
    let problems = check_text_sizes(start, stops);
    let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_toys_own_screens_fit_both_sizes() {
    let stops = [
        ScreenStop::new("home", |_| {}),
        ScreenStop::new("menu", |h| {
            h.keys("f");
        }),
        ScreenStop::new("gallery", |h| {
            h.keys("F2");
        }),
    ];
    assert_fits(|| at(toy::ctx(), Home::default()), &stops);
    let picker = ScreenStop::new("picker", |h| {
        h.keys("f");
    });
    assert_fits(|| at(toy::first_launch(), Home::default()), &[picker]);
    let lobby = [
        ScreenStop::new("lobby", |_| {}),
        ScreenStop::new("talk", |h| {
            h.keys("Down Down f");
        }),
    ];
    assert_fits(|| at(toy::ctx(), Lobby::new()), &lobby);
    let field = [ScreenStop::new("field", |_| {})];
    assert_fits(|| at(toy::ctx(), Field::glyphs()), &field);
    let dot = [ScreenStop::new("dot", |_| {})];
    assert_fits(|| at(toy::ctx(), DotStage::new()), &dot);
    let plasma = [ScreenStop::new("plasma", |_| {})];
    assert_fits(|| at(toy::ctx(), PlasmaStage::default()), &plasma);
}

/// What the slots hold.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Run {
    version: u32,
}

impl SaveFormat for Run {
    const NAME: &'static str = "Run";
    const VERSION: u32 = 1;
}

/// Each engine screen's type, and its stops on the toy.
fn engine_stops() -> Vec<(&'static str, ScreenStop<Toy>)> {
    let mut stops = settings_stops();
    stops.extend(play_stops());
    stops
}

/// The screens a player sets the game up with.
fn settings_stops() -> Vec<(&'static str, ScreenStop<Toy>)> {
    let options = |h: &mut Harness<Toy>| push(h, |_| OptionsScreen::new(toy::option_rows));
    vec![
        ("OptionsScreen", ScreenStop::new("options", options)),
        // Its last rows, and the question on leaving with a change.
        (
            "OptionsScreen",
            ScreenStop::new("options", |h| {
                push(h, |_| OptionsScreen::new(toy::option_rows));
                h.keys("Up");
            }),
        ),
        (
            "OptionsScreen",
            ScreenStop::new("options", |h| {
                push(h, |_| OptionsScreen::new(toy::option_rows));
                h.keys("Down Right d");
            }),
        ),
        (
            "KeyBindingsScreen",
            ScreenStop::new("key_bindings", |h| {
                push(h, |ctx| KeyBindingsScreen::new(ctx, &toy::KEY_ROWS));
            }),
        ),
        // Its last rows, what a slot's key asks, and the controller's side.
        (
            "KeyBindingsScreen",
            ScreenStop::new("key_bindings", |h| {
                push(h, |ctx| KeyBindingsScreen::new(ctx, &toy::KEY_ROWS));
                h.keys("Up Up");
            }),
        ),
        (
            "KeyBindingsScreen",
            ScreenStop::new("key_bindings", |h| {
                push(h, |ctx| KeyBindingsScreen::new(ctx, &toy::KEY_ROWS));
                h.keys("f");
            }),
        ),
        (
            "KeyBindingsScreen",
            ScreenStop::new("key_bindings", |h| {
                push(h, |ctx| KeyBindingsScreen::new(ctx, &toy::KEY_ROWS));
                h.keys("Up Right");
            }),
        ),
        (
            "LayoutPickerScreen",
            ScreenStop::new("layout_picker", |h| {
                push(h, |ctx| LayoutPickerScreen::change(ctx, &toy::LEGEND));
            }),
        ),
        (
            "LayoutPickerScreen",
            ScreenStop::new("layout_picker", |h| {
                push(h, |ctx| LayoutPickerScreen::change(ctx, &toy::LEGEND));
                h.keys("Down");
            }),
        ),
        (
            "ProfilesScreen",
            ScreenStop::new("profiles", |h| {
                push(h, |ctx| ProfilesScreen::new(ctx).with_place());
            }),
        ),
        // What can be done to a profile.
        (
            "ProfilesScreen",
            ScreenStop::new("profiles", |h| {
                push(h, |ctx| ProfilesScreen::new(ctx).with_place());
                h.keys("f");
            }),
        ),
    ]
}

/// The screens of a play.
fn play_stops() -> Vec<(&'static str, ScreenStop<Toy>)> {
    vec![
        (
            "LevelSelect",
            ScreenStop::new("levels", |h| {
                push(h, |_| {
                    let levels = LevelSelect::<Toy>::new(
                        |_| 30,
                        |ctx, _| Box::new(ProfilesScreen::new(ctx)),
                    );
                    levels.with_options(toy::option_rows)
                });
            }),
        ),
        (
            "PauseMenu",
            ScreenStop::new("pause", |h| push(h, |_| PauseMenu::new())),
        ),
        (
            "RunOver",
            ScreenStop::new("over", |h| {
                push(h, |_| {
                    let score = Label::key("over.score").with_arg("score", 3);
                    RunOver::new(Label::key("over.died")).with_line(score)
                });
            }),
        ),
        (
            "LogHistory",
            ScreenStop::new("log_history", |h| {
                let mut log = MessageLog::new();
                for n in 1..=30 {
                    log.push(LogLine::new("toy.log.turn").with_arg("n", n));
                }
                push(h, |_| LogHistory::new(log));
            }),
        ),
        (
            "LanguageScreen",
            ScreenStop::new("language", |h| push(h, LanguageScreen::new)),
        ),
        (
            "QuestionScreen",
            ScreenStop::new("question", |h| {
                let answers = [(true, "profile.answer.yes"), (false, "profile.answer.no")];
                push(h, |_| QuestionScreen::new("pause.title", answers));
            }),
        ),
        (
            "SaveSlotsScreen",
            ScreenStop::new("save_slots", |h| {
                push(h, |_| SaveSlotsScreen::<Toy, Run>::load(2));
            }),
        ),
        (
            "PageHost",
            ScreenStop::new("page_host", |h| {
                push(h, |_| {
                    let beside: fn(_) -> PageLayout = |console| {
                        use shuyi_ui::frame::{ConsoleSpec, Rect};
                        let ConsoleSpec { cols, rows, .. } = console;
                        let (w, h) = (i32::from(cols) - 17, i32::from(rows) - 3);
                        PageLayout::new((0, 2), Rect::new(16, 2, w, h))
                    };
                    PageHost::new(beside, "menu.title", Box::new(Home::default()))
                });
            }),
        ),
    ]
}

#[test]
fn every_engine_screen_fits_both_sizes() {
    let stops: Vec<ScreenStop<Toy>> = engine_stops().into_iter().map(|(_, stop)| stop).collect();
    assert_fits(|| at(toy::ctx(), Home::default()), &stops);
}

/// On the widest, the tallest and the largest console too, where the
/// console grows by half.
#[test]
fn every_engine_screen_fits_a_console_that_grows() {
    let stops = engine_stops().into_iter();
    // Key bindings cuts key names between its narrow and its wide layout:
    // ticket 4659.
    let stops = stops.filter(|(screen, _)| *screen != "KeyBindingsScreen");
    let stops: Vec<ScreenStop<Toy>> = stops.map(|(_, stop)| stop).collect();
    let start = || {
        let mut ctx = two_sizes(toy::ctx());
        ctx.game.aspect = Aspect::expand(120, 60);
        Harness::new(Game::new(ctx, Box::new(Home::default()), toy::hooks()))
    };
    assert_fits(start, &stops);
}

/// A new engine screen fails here until it has a stop.
#[test]
fn every_engine_screen_has_a_stop() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/screens");
    let files = std::fs::read_dir(&folder).unwrap_or_else(|e| panic!("{folder:?}: {e}"));
    let mut screens = BTreeSet::new();
    for file in files {
        let path = file.unwrap_or_else(|e| panic!("{folder:?}: {e}")).path();
        if path.extension().is_none_or(|e| e != "rs") || path.ends_with("tests.rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        for line in source.lines().filter(|line| line.starts_with("impl<G")) {
            if let Some((_, screen)) = line.split_once("> Screen<G> for ") {
                let name: String = screen.chars().take_while(|c| c.is_alphanumeric()).collect();
                screens.insert(name);
            }
        }
    }
    assert!(screens.len() > 10, "{screens:?}");
    let looked_at = engine_stops().into_iter().map(|(name, _)| name.to_owned());
    assert_eq!(looked_at.collect::<BTreeSet<_>>(), screens);
}

/// A painter cuts a text through its buffer, which notes it: the check
/// can't see one cut by hand.
#[test]
fn no_painter_cuts_a_text_by_hand() {
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut by_hand = Vec::new();
    while let Some(folder) = folders.pop() {
        let files = std::fs::read_dir(&folder).unwrap_or_else(|e| panic!("{folder:?}: {e}"));
        for file in files {
            let path = file.unwrap_or_else(|e| panic!("{folder:?}: {e}")).path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let name = path.to_string_lossy().replace('\\', "/");
            // Where the cut itself is, and the buffer's own.
            let home = [
                "/frame/draw.rs",
                "/frame/glyph_buffer/lost.rs",
                "/src/text.rs",
            ];
            if name.ends_with("tests.rs") || home.iter().any(|h| name.ends_with(h)) {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            let uses = |line: &&str| {
                let code = line.split("//").next().unwrap_or("");
                !code.starts_with("pub use") && code.contains("draw::cut")
                    || code.contains("screens::cut")
                    || { code.contains(".cut(") && code.contains("widths") }
            };
            by_hand.extend(source.lines().filter(uses).map(|l| format!("{name}: {l}")));
        }
    }
    assert!(by_hand.is_empty(), "{}", by_hand.join("\n"));
}
