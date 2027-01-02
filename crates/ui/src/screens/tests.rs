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
