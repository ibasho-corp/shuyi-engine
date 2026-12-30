//! The player's message log through the Harness (ticket 2766): the box of
//! its last lines on a screen, which pushes the history of every line, and
//! the history scrolled to its oldest one and popped back.

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::{Cell, Rect};
use shuyi_ui::message_log::{LogColor, LogLine, MessageLog};
use shuyi_ui::screens::log_history::LogHistory;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::{LogBox, PaintCtx, Size, Widget};
use shuyi_ui::{FrameInput, Game, GameHooks, Screen, Transition};

/// A map's screen: the last three rows of its log under it, the history on
/// `Info`.
struct Under {
    messages: LogBox,
}

impl Screen<Toy> for Under {
    fn name(&self) -> &'static str {
        "under"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.actions.contains(&Action::Info) {
            let log = self.messages.log().clone();
            return Transition::Push(Box::new(LogHistory::new(log)));
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let black = ctx.palette.engine(shuyi_ui::frame::EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', black, black));
        let below = Rect::new(0, i32::from(buf.height()) - 3, i32::from(buf.width()), 3);
        self.messages.paint(&PaintCtx::new(ctx, below), buf);
    }
}

/// Thirty turns, each a line, then the rat's bite three times and a long
/// line on the last one.
fn log() -> MessageLog {
    let mut log = MessageLog::new();
    for n in 1..=30 {
        log.set_turn(n);
        log.push(LogLine::new("toy.log.turn").with_arg("n", n));
    }
    log.set_turn(31);
    let bite = LogLine::new("toy.log.bites")
        .with_key("foe", "toy.log.rat")
        .with_color(LogColor::Engine(shuyi_ui::frame::EngineColor::Warning));
    for _ in 0..3 {
        log.push(bite.clone());
    }
    log.push(
        LogLine::new("toy.log.say")
            .with_arg("who", "A very old traveller")
            .with_arg("words", "the gate to the north is shut until spring"),
    );
    log
}

fn under() -> Harness<Toy> {
    let screen = Under {
        messages: LogBox::new(log(), Size { w: 40, h: 3 }),
    };
    Harness::new(Game::new(
        toy::ctx(),
        Box::new(screen),
        GameHooks::default(),
    ))
}

/// The history's rows on the frame shown, as their text.
fn rows(h: &Harness<Toy>) -> Vec<String> {
    let history = h
        .screen::<LogHistory>()
        .unwrap_or_else(|| panic!("no history: {:?}", h.screens()));
    let view = history.view(h.ctx());
    let text = |row: &shuyi_ui::message_log::LogRow| row.text.plain().replace('\u{a0}', " ");
    view.rows.iter().map(text).collect()
}

#[test]
fn the_box_shows_the_last_rows_under_the_screen() {
    let h = under();
    insta::assert_snapshot!(h.snapshot());
}

#[test]
fn the_history_opens_on_the_newest_scrolls_to_the_oldest_and_pops_back() {
    let mut h = under();
    h.act(Action::Info);
    assert_eq!(h.top_screen(), LogHistory::NAME);
    let newest = rows(&h);
    assert_eq!(newest.len(), 16);
    assert!(
        newest.iter().any(|r| r == "The rat bites you. ×3"),
        "{newest:?}"
    );
    insta::assert_snapshot!("history", h.snapshot());
    for _ in 0..40 {
        h.act(Action::CursorUp);
    }
    let oldest = rows(&h);
    assert_eq!(oldest.first().map(String::as_str), Some("Turn 1 passes."));
    assert_eq!(oldest.len(), 16);
    insta::assert_snapshot!("history_oldest", h.snapshot());
    h.act(Action::CursorDown);
    assert_eq!(rows(&h).first().map(String::as_str), Some("Turn 2 passes."));
    h.act(Action::Cancel);
    assert_eq!(h.top_screen(), "under");
}

#[test]
fn the_history_holds_its_log_and_is_a_screen_a_host_can_ask() {
    let mut history = LogHistory::new(log());
    assert_eq!(history.log(), &log());
    let actions = Screen::<Toy>::actions(&history).unwrap_or_default();
    assert!(actions.contains(&Action::CursorUp) && actions.contains(&Action::Cancel));
    assert!(Screen::<Toy>::as_any_mut(&mut history).is_some());
}

#[test]
fn an_empty_log_says_so_and_confirm_pops_too() {
    let screen = Under {
        messages: LogBox::new(MessageLog::new(), Size { w: 40, h: 3 }),
    };
    let game = Game::new(toy::ctx(), Box::new(screen), GameHooks::default());
    let mut h = Harness::new(game);
    h.act(Action::Info);
    assert_eq!(rows(&h), Vec::<String>::new());
    assert!(h.snapshot().contains("Nothing yet."));
    h.act(Action::CursorUp);
    h.act(Action::Confirm);
    assert_eq!(h.top_screen(), "under");
}
