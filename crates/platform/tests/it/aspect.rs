//! A console that grows to the window ([`Aspect::Expand`], ticket 2376), on
//! the toy of 40 × 20 cells up to 80 × 40, and its check
//! ([`check_text_sizes`]).

use shuyi_platform::harness::{FRAME_DT, Harness, ScreenStop, check_text_sizes};
use shuyi_platform::headless::{HeadlessPlatform, Presented};
use shuyi_platform::session::{SessionRecord, Stamps};
use shuyi_platform::{App, Card, DisplayInfo, Look, Millis, Start};
use shuyi_ui::frame::console::{Aspect, ScaleMode};
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::frame::{ConsoleSpec, EngineColor};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks, KeyPrompt};

/// The toy's context, its console growing.
fn growing() -> ToyCtx {
    let mut ctx = toy::ctx();
    ctx.game.aspect = Aspect::expand(80, 40);
    ctx
}

/// The cells `h` shows, which the frame, the context and what the display
/// was shown agree on.
#[track_caller]
fn cells(h: &Harness<Toy>) -> (u16, u16) {
    let spec = h.game().buffer().spec();
    assert_eq!(h.ctx().console, spec);
    assert_eq!(spec, ConsoleSpec::text(spec.cols, spec.rows));
    if let Some(shown) = h.platform().last_frame().and_then(Presented::buffer) {
        assert_eq!(shown.spec(), spec);
    }
    (spec.cols, spec.rows)
}

#[test]
fn the_console_follows_the_window_from_the_first_frame() {
    let mut h = Harness::new(toy::game_on(growing()));
    assert_eq!(cells(&h), (71, 20), "before any frame, at 1280 × 720");
    h.wait(FRAME_DT);
    assert_eq!(cells(&h), (71, 20));
    h.resize(320, 640);
    assert_eq!(cells(&h), (40, 40));
    h.resize(320, 320);
    assert_eq!(cells(&h), (40, 20));
    assert_eq!(
        shuyi_platform::Platform::display(h.platform()),
        DisplayInfo::new(320, 320)
    );
}

#[test]
fn the_console_grows_at_the_scale_the_player_picked() {
    let mut h = Harness::new(toy::game_on(growing()));
    h.ctx_mut()
        .preview_settings(|s| s.scale = Some(ScaleMode::Integer));
    h.wait(FRAME_DT);
    // 2× in place of 2.25×.
    assert_eq!(cells(&h), (80, 22));
}

#[test]
fn a_game_that_keeps_its_console_is_the_same_in_every_window() {
    let mut h = Harness::new(toy::game());
    let before = h.snapshot();
    for (width, height) in [(320, 640), (3840, 1080), (0, 0)] {
        h.resize(width, height);
        assert_eq!(cells(&h), (40, 20));
    }
    assert_eq!(h.snapshot(), before);
}

/// The toy's start, its console growing.
fn start() -> Start<Toy> {
    use std::sync::LazyLock;
    static FONT: LazyLock<shuyi_assets::font::FontAtlasDef> = LazyLock::new(|| {
        shuyi_assets::font::FontAtlasDef::new(0, 0, std::collections::BTreeMap::new(), 0)
    });
    Start::new(
        Card::text("Toy"),
        |game: &Toy| Look::new(&FONT, &game.images),
        |setup| Ok(toy::game_on(setup.ctx(growing()))),
    )
    .before_load(|setup| setup.key_prompt = KeyPrompt::Off)
}

#[test]
fn a_loaded_games_first_frame_fits_and_a_record_plays_back_its_resizes() {
    let mut p = HeadlessPlatform::new().with_display(DisplayInfo::new(640, 320));
    let mut app = App::new(start());
    assert!(app.record());
    let mut shown = Vec::new();
    let displays = [(640, 320), (640, 320), (640, 320), (320, 640), (320, 640)];
    for (frame, (width, height)) in (0u64..).zip(displays) {
        p.set_display(DisplayInfo::new(width, height));
        let _ = app.frame(&mut p, Millis(frame * 16));
        let buffer = p.last_frame().and_then(Presented::buffer);
        shown.push(buffer.map(|b| (b.width(), b.height())));
    }
    // The card, the load's own frame, then the game's.
    let (wide, tall) = (Some((80, 20)), Some((40, 40)));
    assert_eq!(shown, [None, wide, wide, tall, tall]);

    let text = app.take_session().expect("recording").to_ron();
    let record = SessionRecord::from_ron(&text).expect("its own text");
    assert_eq!(record.display, DisplayInfo::new(640, 320));
    let noted: Vec<Option<DisplayInfo>> = record.frames.iter().map(|f| f.display).collect();
    let resized = Some(DisplayInfo::new(320, 640));
    assert_eq!(noted, [None, None, None, resized, None]);
    let mut h = Harness::from_session(start(), &record, Stamps::Check).expect("plays");
    h.play_to(3);
    assert_eq!(cells(&h), (80, 20));
    assert_eq!(h.play_all().first_difference, None);
    assert_eq!(cells(&h), (40, 40));
}

/// A screen that writes on row 30.
struct Row30;

impl Screen<Toy> for Row30 {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "row_30"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let ink = ctx.palette.engine(EngineColor::Text);
        buf.print_fg(0, 30, ctx.text("menu.title"), ink);
    }
}

/// What the check says of [`Row30`] at `stop`, the toy offering a second
/// text size twice as big.
fn found(stop: &ScreenStop<Toy>) -> Vec<String> {
    let start = || {
        let mut ctx = growing();
        ctx.game.text_sizes = Toy::default().with_two_text_sizes().text_sizes;
        Harness::new(Game::new(ctx, Box::new(Row30), GameHooks::default()))
    };
    let problems = check_text_sizes(start, std::slice::from_ref(stop));
    problems.iter().map(ToString::to_string).collect()
}

#[test]
fn a_growing_console_is_checked_at_its_four_corners_in_each_size() {
    let lost = |size, cells| {
        format!(
            "row_30 at toy.size.{size} on {cells} cells: no room for \"Menu\" at column 0, \
             row 30 (text key menu.title)"
        )
    };
    let expected = [
        lost("normal", "40 × 20"),
        lost("normal", "80 × 20"),
        lost("large", "40 × 20"),
        lost("large", "80 × 20"),
        lost("large", "40 × 40"),
        lost("large", "80 × 40"),
    ];
    assert_eq!(found(&ScreenStop::new("row_30", |_| {})), expected);
    // A script's frames leave the console as the check set it, and a stop
    // that missed names it too.
    let elsewhere = ScreenStop::new("menu", |h| {
        h.wait(FRAME_DT);
    });
    let missed = found(&elsewhere);
    assert_eq!(missed.len(), 8);
    assert_eq!(
        missed[3],
        "menu at toy.size.normal on 80 × 40 cells: its script ended on row_30"
    );
    let waiting = ScreenStop::new("row_30", |h| {
        h.wait(FRAME_DT);
    });
    assert_eq!(found(&waiting), expected);
}
