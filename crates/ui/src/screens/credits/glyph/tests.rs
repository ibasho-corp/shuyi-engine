use shuyi_assets::credits::{CreditEntry, CreditGroup, Credits};

use super::*;
use crate::ScreenColor;
use crate::frame::color::Rgb;
use crate::screen::Screen;
use crate::screens::credits::tests::{ToyCredits, entry, input, long_list};
use crate::screens::credits::{CreditRowKind, CreditRowView, CreditsScreen};
use crate::toy::{Action, ToyCtx, ctx};

fn draw(s: &ToyCredits, c: &ToyCtx, spec: ConsoleSpec) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new('·', black, black));
    s.draw(c, &mut buf);
    buf
}

fn on(spec: ConsoleSpec) -> (ToyCtx, ToyCredits) {
    let mut c = ctx();
    c.console = spec;
    let mut credits = long_list();
    credits.entries.push(entry(CreditGroup::Fonts, "Font"));
    let s = CreditsScreen::new(&c, &credits);
    (c, s)
}

#[test]
fn a_hundred_by_thirty_two_snapshot() {
    let (mut c, mut s) = on(ConsoleSpec::text(100, 32));
    s.update(&mut c, &input(&[Action::CursorDown]));
    insta::assert_snapshot!(draw(&s, &c, ConsoleSpec::text(100, 32)).to_snapshot(&c.palette));
}

#[test]
fn a_fifty_by_fifteen_snapshot() {
    let spec = ConsoleSpec::text(50, 15);
    let (mut c, s) = on(spec);
    c.platform.screen = ScreenColor::OneBit;
    insta::assert_snapshot!(draw(&s, &c, spec).to_snapshot(&c.palette));
}

#[test]
fn a_title_wider_than_the_screen_stays_inside_the_panel() {
    let spec = ConsoleSpec::text(20, 10);
    let mut c = ctx();
    c.console = spec;
    let long = CreditEntry::new(
        CreditGroup::Art,
        "x".repeat(60),
        "y".repeat(60),
        "MIT",
        "z".repeat(60),
    );
    let s = CreditsScreen::new(&c, &Credits::new(vec![long]));
    let buf = draw(&s, &c, spec);
    let right = i32::from(spec.cols) - 3;
    for y in 2..i32::from(spec.rows) - 3 {
        assert_eq!(buf.get(right, y).map(|c| c.glyph), Some('│'), "row {y}");
        assert_eq!(buf.get(right + 1, y).map(|c| c.glyph), Some(' '));
    }
}

#[test]
fn a_console_too_small_for_the_panel_does_not_panic() {
    for (cols, rows) in [(1, 1), (4, 3), (8, 6)] {
        let spec = ConsoleSpec::text(cols, rows);
        let (c, s) = on(spec);
        draw(&s, &c, spec);
    }
}

#[test]
fn a_games_painter_and_layout_replace_the_glyph_look() {
    fn paint(_: &ToyCtx, view: &CreditsView, buf: &mut GlyphBuffer) {
        let count = view.rows.len().to_string();
        buf.print(0, 0, &count, Rgb::new(1, 1, 1), Rgb::new(0, 0, 0));
    }
    fn three(_: ConsoleSpec) -> CreditsLayout {
        CreditsLayout::new(3, [10, 8, 6])
    }
    let (c, s) = on(ConsoleSpec::text(100, 32));
    let s = s.painted_by(paint, three);
    assert_eq!(s.view(&c).rows.len(), 3);
    let buf = draw(&s, &c, ConsoleSpec::text(100, 32));
    assert_eq!(buf.get(0, 0).map(|c| c.glyph), Some('3'));
    assert!(
        s.view(&c)
            .rows
            .iter()
            .all(|r: &CreditRowView| r.text.chars().count() <= 10)
    );
}

#[test]
fn a_row_wider_than_the_panel_is_cut_before_the_marks() {
    let spec = ConsoleSpec::text(30, 12);
    let mut c = ctx();
    c.console = spec;
    let help = c.text_styled("credits.help.rolling", &[]);
    let mut view = CreditsView::new("Credits", help);
    view.rows = vec![CreditRowView::new(CreditRowKind::Entry, "x".repeat(80))];
    view.more_above = true;
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new('·', black, black));
    paint(&c, &view, &mut buf);
    let glyph = |x| buf.get(x, 3).map(|c| c.glyph);
    // Headings start on column 4, an entry two further; the panel's marks
    // are on column 25 and its border on column 27.
    assert_eq!((glyph(5), glyph(6)), (Some(' '), Some('x')));
    assert_eq!(
        (glyph(25), glyph(26), glyph(27)),
        (Some('▲'), Some(' '), Some('│'))
    );
    assert_ne!(glyph(24), Some(' '));
}
