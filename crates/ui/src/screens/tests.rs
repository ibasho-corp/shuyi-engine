//! The screens' shared text helpers. That their logic says what it shows,
//! never how it looks, is `lint`'s screen split (`SH2105`), run on this
//! folder by a test in `shuyi-cli`.

#[test]
fn text_is_centred_rounding_left() {
    use crate::frame::color::{EngineColor, tests::engine_palette};
    use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
    let p = engine_palette();
    let (fg, bg) = (p.engine(EngineColor::Text), p.engine(EngineColor::Panel));
    let mut buf = GlyphBuffer::new(10, 2, Cell::new(' ', fg, bg));
    assert_eq!(super::center_x(&buf, 4), 3);
    assert_eq!(super::center_x(&buf, 3), 3);
    assert_eq!(super::center_x(&buf, 10), 0);
    assert_eq!(super::center_x(&buf, 12), -1);
    super::print_centered(&mut buf, 1, "abcd", fg, bg);
    let row: alloc::string::String = (0..10).map(|x| buf.get(x, 1).unwrap().glyph).collect();
    assert_eq!(row, "   abcd   ");
}

#[test]
fn a_text_wider_than_the_buffer_starts_at_column_0_cut_with_an_ellipsis() {
    use crate::frame::color::{EngineColor, tests::engine_palette};
    use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
    let p = engine_palette();
    let (fg, bg) = (p.engine(EngineColor::Text), p.engine(EngineColor::Panel));
    let mut buf = GlyphBuffer::new(10, 1, Cell::new(' ', fg, bg));
    super::print_centered(&mut buf, 0, "abcdefghijklmn", fg, bg);
    let row: alloc::string::String = (0..10).map(|x| buf.get(x, 0).unwrap().glyph).collect();
    assert_eq!(row, "abcdefghi…");
}

/// The helpers that cut a text say so to a buffer that watches.
#[test]
fn a_helper_that_cuts_a_text_notes_it() {
    use crate::frame::Rgb;
    use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
    use crate::text::StyledText;
    let (fg, bg) = (Rgb::new(200, 200, 200), Rgb::new(0, 0, 0));
    let colors = |_| (fg, Some(bg));
    let long = StyledText::from("abcdef".to_owned());
    let room = Rect::new(0, 2, 5, 1);
    let mut buf = GlyphBuffer::new(5, 4, Cell::new(' ', fg, bg));
    buf.watch_lost_text(true);
    super::print_centered(&mut buf, 0, "abcde", fg, bg);
    super::print_in(&mut buf, room, "abcde", fg, bg);
    assert_eq!(buf.lost_text(), []);
    super::print_centered(&mut buf, 0, "abcdef", fg, bg);
    super::print_centered_styled(&mut buf, 1, &long, colors);
    super::print_in(&mut buf, room, "abcdef", fg, bg);
    super::print_in_styled(&mut buf, Rect::new(0, 3, 5, 1), &long, colors);
    let lost = buf.lost_text().iter();
    let lost: alloc::vec::Vec<_> = lost.map(|l| (l.text.as_str(), l.y)).collect();
    assert_eq!(
        lost,
        [("abcdef", 0), ("abcdef", 1), ("abcdef", 2), ("abcdef", 3)]
    );
}

/// A help line keeps its row while it fits, and breaks between its hints.
#[test]
fn a_help_line_breaks_between_its_hints() {
    use crate::text::StyledText;
    use shuyi_assets::font::CellWidths;
    let mut help = StyledText::new();
    help.push_key("f")
        .push_plain(" choose · ")
        .push_key("d")
        .push_plain(" back");
    let rows = |width| {
        let rows = super::help_rows(&help, width, &CellWidths::NARROW);
        rows.iter()
            .map(StyledText::plain)
            .collect::<alloc::vec::Vec<_>>()
    };
    assert_eq!(rows(17), ["f choose · d back"]);
    assert_eq!(rows(16), ["f choose", "d back"]);
    assert_eq!(rows(3), ["f choose", "d back"], "a hint is never broken");
    let back = &super::help_rows(&help, 16, &CellWidths::NARROW)[1];
    let mut expected = StyledText::new();
    expected.push_key("d").push_plain(" back");
    assert_eq!(*back, expected, "a key keeps its colour");
}

#[test]
fn cut_keeps_a_text_that_fits_and_ends_a_longer_one_with_an_ellipsis() {
    assert_eq!(
        super::cut("abc", 3, &shuyi_assets::font::CellWidths::NARROW),
        "abc"
    );
    assert_eq!(
        super::cut("abcd", 3, &shuyi_assets::font::CellWidths::NARROW),
        "ab…"
    );
    assert_eq!(
        super::cut("abcd", 1, &shuyi_assets::font::CellWidths::NARROW),
        "…"
    );
    assert_eq!(
        super::cut("abcd", 0, &shuyi_assets::font::CellWidths::NARROW),
        ""
    );
}

/// What each engine screen declares (ADR-0025), with the toy's actions:
/// the layout picker its menu's, the others the cursor, Confirm and
/// Cancel.
#[test]
fn every_screen_declares_its_actions() {
    use crate::prelude::*;
    use crate::screen::Screen;
    use crate::toy::{self, Action, Toy};
    use Action::{Cancel, Confirm, CursorDown, CursorLeft, CursorRight, CursorUp};
    let c = toy::ctx();
    let navigation = Some(vec![
        CursorLeft,
        CursorDown,
        CursorUp,
        CursorRight,
        Confirm,
        Cancel,
    ]);
    let screens: [(Box<dyn Screen<Toy>>, _); 4] = [
        (
            Box::new(super::options::OptionsScreen::new(toy::option_rows)),
            navigation.clone(),
        ),
        (
            Box::new(super::key_bindings::KeyBindingsScreen::new(
                &c,
                &toy::KEY_ROWS,
            )),
            navigation.clone(),
        ),
        (
            Box::new(super::profiles::ProfilesScreen::new(&c)),
            navigation,
        ),
        (
            Box::new(super::layout_picker::LayoutPickerScreen::new(
                &c,
                &toy::LEGEND,
            )),
            Some(vec![CursorDown, CursorUp, Confirm, Cancel]),
        ),
    ];
    for (screen, declared) in screens {
        assert_eq!(screen.actions(), declared, "{}", screen.name());
    }
}
