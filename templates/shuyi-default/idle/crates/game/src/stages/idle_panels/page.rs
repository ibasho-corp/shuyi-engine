//! A page of things to buy, each a card with a button: both of the idle
//! game's pages are one [`Page`], over another list of rows.
//!
//! The keys move the focus from row to row and Confirm presses the focused
//! row's button; a click on a card focuses it, and a click on its button
//! buys. What a page shows is its [`RowView`]s, plain data, which [`paint`]
//! draws.

use std::cell::RefCell;
use std::rc::Rc;

use rules::{Command, Source};
use shuyi::core::prelude::{BigNum, TurnRules};
use shuyi::prelude::audio::MenuSound;
use shuyi::prelude::*;
use shuyi::ui::frame::hit::WidgetKey;
use shuyi::ui::widgets::{Button, ButtonView, Card, CardView, ListCursor, button, card};

use super::Run;
use crate::Data;
use crate::stages::Action;

/// A row of a page: what its button does, and the text key of its name.
pub type Offer = (Command, &'static str);

/// The first page: honey by hand, then what makes it.
pub const SOURCES_PAGE: &[Offer] = &[
    (Command::Gather, "idle.gather"),
    (Command::Buy(Source::Bee), "idle.bee"),
    (Command::Buy(Source::Hive), "idle.hive"),
    (Command::Buy(Source::Meadow), "idle.meadow"),
];

/// The second page: what makes each source better.
pub const IMPROVE_PAGE: &[Offer] = &[
    (Command::Improve(Source::Bee), "idle.better.bee"),
    (Command::Improve(Source::Hive), "idle.better.hive"),
    (Command::Improve(Source::Meadow), "idle.better.meadow"),
];

/// The text key of an offer's button: its own name when it is free, and so
/// has no card that says it.
const fn button_key((command, name): Offer) -> &'static str {
    match command {
        Command::Buy(_) | Command::Improve(_) => "idle.buy",
        Command::Gather | Command::Advance(_) => name,
    }
}

/// The rows of a card, its border's two among them.
const CARD: i32 = 5;
/// The rows of a button alone, and the gap under it.
const ALONE: i32 = 2;
/// The cells of a card's bar.
const BAR: u32 = 10;

/// One row as it is held: the card and the button keep the pointer's hover
/// and press from a frame to the next.
#[derive(Debug)]
struct Row {
    offer: Offer,
    card: Card,
    button: Button<Command>,
}

/// What a row shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowView {
    /// Its button, which says what it does.
    pub button: ButtonView,
    /// The card it is on; none for a button alone.
    pub card: Option<CardPanel>,
}

/// What a card shows round its button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPanel {
    /// Its state.
    pub card: CardView,
    /// Its name.
    pub title: String,
    /// How many were bought.
    pub count: String,
    /// What each does.
    pub note: String,
    /// How near the honey is to the price, in cells of its bar.
    pub near: u32,
}

/// A page of rows.
#[derive(Debug)]
pub struct Page {
    run: Rc<RefCell<Run>>,
    rows: Vec<Row>,
    cursor: ListCursor,
}

impl Page {
    /// A page of `offers` over the game `run`.
    pub fn new(run: Rc<RefCell<Run>>, offers: &[Offer]) -> Self {
        let keys = (0..).step_by(2).map(WidgetKey);
        let rows: Vec<Row> = offers
            .iter()
            .zip(keys)
            .map(|(&offer, key)| Row {
                offer,
                card: Card::new(()).keyed(key),
                button: Button::text_key(button_key(offer))
                    .with_value(offer.0)
                    .keyed(WidgetKey(key.0 + 1)),
            })
            .collect();
        Self {
            run,
            cursor: ListCursor::new(rows.len()),
            rows,
        }
    }

    /// Each row's focus and whether the rules take its command now.
    fn refresh(&mut self) {
        let run = self.run.borrow();
        let focus = run.in_page.then_some(self.cursor.focus());
        for (at, row) in self.rows.iter_mut().enumerate() {
            row.card.set_focus(focus == Some(at));
            row.button.set_focus(focus == Some(at));
            row.button
                .set_enabled(run.apiary.check(&row.offer.0).is_ok());
        }
    }

    /// What it shows, its rows from the top.
    pub fn view(&self, ctx: &Ctx<Data>) -> Vec<RowView> {
        let run = self.run.borrow();
        let apiary = &run.apiary;
        let row = |row: &Row| {
            let (command, name) = row.offer;
            let price = apiary.price(command);
            let (source, count, note) = match command {
                Command::Buy(source) => (source, apiary.count, "idle.each"),
                Command::Improve(source) => (source, apiary.improved, "idle.twice"),
                Command::Gather | Command::Advance(_) => {
                    let button = row.button.clone().with_arg("honey", apiary.handful());
                    let button = button.view();
                    return RowView { button, card: None };
                }
            };
            let button = row.button.clone().with_arg("price", price).view();
            let near = (apiary.honey * BigNum::new(BAR.into())).checked_div(price);
            let near = near.and_then(BigNum::to_i64).unwrap_or_default();
            let card = CardPanel {
                card: row.card.view(),
                title: ctx.text(name).to_owned(),
                count: ctx.text_with("idle.count", &[("count", &count[source as usize])]),
                note: ctx.text_with(note, &[("each", &apiary.each(source))]),
                near: u32::try_from(near).unwrap_or(BAR).min(BAR),
            };
            RowView {
                button,
                card: Some(card),
            }
        };
        self.rows.iter().map(row).collect()
    }
}

impl Screen<Data> for Page {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "page"
    }

    /// No Cancel: the host of the pages takes it, to go back.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Up, Action::Down, Action::Confirm])
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<Action>) -> Transition<Data> {
        for &action in &input.actions {
            self.refresh();
            if matches!(action, Action::Up | Action::Down) {
                self.cursor.step(action == Action::Down, true, |_| true);
                ctx.audio.menu(MenuSound::Move);
                continue;
            }
            let row = &mut self.rows[self.cursor.focus()];
            if let Some(press) = row.button.handle_with_sound(action, &mut ctx.audio) {
                self.run.borrow_mut().send(press.value);
            }
        }
        // Then the pointer. What a key bought, a click can't spend.
        self.refresh();
        for (at, row) in self.rows.iter_mut().enumerate() {
            if row.card.point(input.pointer()).is_some() {
                self.cursor = self.cursor.clone().at(at);
            }
            if let Some(press) = (row.button).point_with_sound(input.pointer(), &mut ctx.audio) {
                self.cursor = self.cursor.clone().at(at);
                self.run.borrow_mut().send(press.value);
            }
        }
        self.refresh();
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        paint(ctx, &self.view(ctx), buf);
    }
}

/// Paints `rows` from the top of `buf`, which is as large as the page.
fn paint(ctx: &Ctx<Data>, rows: &[RowView], buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let (panel, width) = (c(EngineColor::Panel), i32::from(buf.width()));
    let mut y = 0;
    for row in rows {
        let Some(shown) = &row.card else {
            let x = (width - button::glyph::size(ctx, &row.button).0) / 2;
            button::glyph::paint(ctx, &row.button, buf, x, y);
            y += ALONE;
            continue;
        };
        card::glyph::paint(ctx, &shown.card, buf, Rect::new(0, y, width, CARD));
        buf.print(2, y + 1, &shown.title, c(EngineColor::Text), panel);
        let count = width - 2 - buf.text_cells(&shown.count);
        buf.print(count, y + 1, &shown.count, c(EngineColor::Highlight), panel);
        buf.print(2, y + 2, &shown.note, c(EngineColor::TextDim), panel);
        button::glyph::paint(ctx, &row.button, buf, 2, y + 3);
        // The bar fills as the honey nears the price.
        let cell = |glyph, color| Cell::new(glyph, c(color), panel);
        let cells = Rect::new(width - 2 - BAR.cast_signed(), y + 3, BAR.cast_signed(), 1);
        let full = cell('█', EngineColor::Accent);
        let empty = cell('░', EngineColor::Border);
        buf.meter(cells, shown.near, BAR, full, empty);
        y += CARD;
    }
}
