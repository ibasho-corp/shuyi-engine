//! Names in any language (ticket 2346): letters the font draws, a wide
//! letter's two cells, the grid's pages from the language's pack, cells
//! the font lacks left out, the typing mark and the text caret.

use alloc::collections::BTreeSet;

use proptest::prelude::*;
use shuyi_assets::font::CellWidths;
use shuyi_assets::keymap::Key;
use shuyi_assets::lang::{LangCode, text_width};

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::grid_item;
use crate::toy::{Action, DEBUG_LANG, ToyCtx, ctx};
use Action::{Confirm, CursorDown, CursorLeft, CursorRight, CursorUp};

type FrameInput = crate::screen::FrameInput<Action>;

const PROFILE: NameRules = NameRules {
    max_chars: 12,
    digits: true,
};

/// A frame where `text` is typed and the keys `keys` are pressed.
fn typed(text: &str, keys: &[Key]) -> FrameInput {
    use shuyi_assets::keymap::Chord;
    let chords = keys.iter().map(|&k| Chord::plain(k)).collect();
    FrameInput::new(vec![], 0.0, vec![]).with_typing(chords, text.chars().collect())
}

/// The sounds asked for since the last call.
fn sounds(c: &mut ToyCtx) -> Vec<String> {
    let cue = |r: crate::audio::AudioRequest<crate::toy::Voice>| r.cue().map(str::to_owned);
    c.audio.take().into_iter().filter_map(cue).collect()
}

/// The name a box keeps after `text` is typed into it from nothing, and
/// whether anything was refused.
fn type_into(c: &mut ToyCtx, rules: NameRules, text: &str) -> (String, bool) {
    sounds(c);
    let mut b = NameBox::new("", rules);
    b.handle(&typed(text, &[]), c);
    let denied = sounds(c).iter().any(|s| s == "ui_cancel");
    (b.name().to_owned(), denied)
}

/// The toy in its debug language (pages `Latin` and `Accented`), with
/// debug tools on so the language counts.
fn in_debug_lang() -> ToyCtx {
    let mut c = ctx();
    c.debug_tools = true;
    c.lang = LangCode::new(DEBUG_LANG).unwrap();
    c
}

#[test]
fn accented_names_are_kept_and_symbols_refused() {
    let mut c = ctx();
    for name in ["Zoë", "José", "Jürgen", "Ægir", "Łucja", "Ñandú"] {
        assert_eq!(type_into(&mut c, PROFILE, name), (name.to_owned(), false));
    }
    assert_eq!(type_into(&mut c, PROFILE, "a×b"), ("ab".to_owned(), true));
    assert_eq!(type_into(&mut c, PROFILE, "a÷b"), ("ab".to_owned(), true));
    assert_eq!(
        type_into(&mut c, PROFILE, "a!?.,b"),
        ("ab".to_owned(), true)
    );
}

#[test]
fn a_letter_the_font_doesnt_draw_is_refused() {
    let mut c = ctx();
    let ascii: BTreeSet<char> = (' '..='~').collect();
    c.font_chars = Some(ascii.clone());
    let mut b = NameBox::new("Zo", PROFILE);
    b.handle(&typed("ë", &[]), &mut c);
    assert_eq!(b.name(), "Zo", "left as it was");
    assert_eq!(sounds(&mut c), ["ui_cancel"]);
    // A set holding the kana keeps them; one without refuses them.
    let mut kana = ascii;
    kana.extend(['ゆ', 'き']);
    c.font_chars = Some(kana);
    assert_eq!(
        type_into(&mut c, PROFILE, "ゆき"),
        ("ゆき".to_owned(), false)
    );
    c.font_chars = Some((' '..='~').collect());
    assert_eq!(type_into(&mut c, PROFILE, "ゆき"), (String::new(), true));
}

#[test]
fn a_wide_letter_counts_two_cells_of_the_length() {
    let mut c = ctx();
    c.set_widths(CellWidths::wide(['ゆ', 'き', 'の']));
    let four = NameRules {
        max_chars: 4,
        digits: false,
    };
    assert_eq!(type_into(&mut c, four, "ゆきの"), ("ゆき".to_owned(), true));
    assert_eq!(type_into(&mut c, four, "ゆab"), ("ゆab".to_owned(), false));
}

#[test]
fn a_name_already_saved_is_kept_as_it_is() {
    let mut c = ctx();
    c.font_chars = Some((' '..='~').collect());
    let mut b = NameBox::new("Zoë", PROFILE);
    b.handle(&typed("", &[Key::Enter]), &mut c);
    assert_eq!(b.name(), "Zoë");
}

#[test]
fn the_box_marks_that_it_takes_text_while_it_stays_open() {
    let mut c = ctx();
    let mut b = NameBox::new("", PROFILE);
    assert!(!c.is_taking_text());
    assert_eq!(b.handle(&typed("Mei", &[]), &mut c), NameEvent::Open);
    assert!(c.is_taking_text());
    c.clear_taking_text();
    assert_eq!(b.handle(&typed("", &[Key::Enter]), &mut c), NameEvent::Done);
    assert!(!c.is_taking_text(), "done: it takes no more");
    let mut b = NameBox::new("", PROFILE);
    b.handle(&typed("", &[Key::Escape]), &mut c);
    assert!(!c.is_taking_text(), "cancelled: it takes no more");
}

#[test]
fn the_grid_has_one_page_and_no_page_cell_in_english() {
    let c = ctx();
    assert_eq!(c.name_grid(), [GridPage::Latin]);
    let e = NameEntry::new("", PROFILE).with_pages(c.name_grid().to_vec());
    let view = e.view(&c, "Name");
    assert_eq!(view.rows.len(), 6);
    let last: Vec<&str> = view.rows[5].iter().map(String::as_str).collect();
    assert_eq!(last, ["-", "'", "Blank", "Delete", "Done"]);
    assert_eq!(NameEntry::new("", PROFILE).with_pages(Vec::new()), e);
}

/// The grid of the debug language, its focus on its Page cell.
fn on_page_cell(c: &mut ToyCtx) -> NameEntry {
    let mut e = NameEntry::new("", PROFILE).with_pages(c.name_grid().to_vec());
    // Up round to the bottom row, then right to Page.
    e.handle(CursorUp, c);
    e.handle(CursorRight, c);
    e.handle(CursorRight, c);
    e.handle(CursorRight, c);
    e.handle(CursorRight, c);
    e
}

#[test]
fn the_page_cell_turns_to_the_accented_page_and_back_with_the_focus_on_it() {
    let mut c = in_debug_lang();
    assert_eq!(c.name_grid(), [GridPage::Latin, GridPage::Accented]);
    let mut e = on_page_cell(&mut c);
    let view = e.view(&c, "Name");
    let last: Vec<&str> = view.rows[5].iter().map(String::as_str).collect();
    assert_eq!(last, ["-", "'", "Blank", "Delete", "Page", "Done"]);
    assert_eq!(e.focus(), (5, 4));
    sounds(&mut c);
    assert_eq!(e.handle(Confirm, &mut c), NameEvent::Open);
    assert_eq!(sounds(&mut c), ["ui_select"]);
    assert_eq!(e.page(), 1);
    let view = e.view(&c, "Name");
    assert_eq!(view.rows[0].concat(), "ÀÁÂÃÄÅÆÇÈÉÊËÌ");
    assert_eq!(
        view.rows.len(),
        8,
        "six rows, the digits and the bottom row"
    );
    assert_eq!(e.focus(), (7, 4), "on the new page's Page cell");
    e.handle(Confirm, &mut c);
    assert_eq!(e.page(), 0, "after the last, the first");
    assert_eq!(e.focus(), (5, 4));
}

#[test]
fn zoe_is_spelled_across_the_pages() {
    let mut c = in_debug_lang();
    let mut e = NameEntry::new("", PROFILE).with_pages(c.name_grid().to_vec());
    let mut press = |actions: &[Action], c: &mut ToyCtx| {
        for &a in actions {
            e.handle(a, c);
        }
        e.clone()
    };
    // Z: the second row's last letter, left round from its first.
    press(&[CursorDown, CursorLeft, Confirm], &mut c);
    // o: the fourth row's second letter.
    let spelled = press(
        &[CursorRight, CursorDown, CursorDown, CursorRight, Confirm],
        &mut c,
    );
    assert_eq!(spelled.name(), "Zo");
    // Down to the bottom row, right to Page, and over.
    let paged = press(
        &[
            CursorDown,
            CursorDown,
            CursorRight,
            CursorRight,
            CursorRight,
        ],
        &mut c,
    );
    assert_eq!(paged.focus(), (5, 4));
    let paged = press(&[Confirm], &mut c);
    assert_eq!(paged.page(), 1);
    // ë: the accented page's fourth row's last letter, down then left
    // round from the short third row.
    let on_e = press(&[CursorDown; 4], &mut c);
    assert_eq!(on_e.focus(), (3, 3));
    let on_e = press(&[CursorLeft; 4], &mut c);
    let (row, col) = on_e.focus();
    assert_eq!(on_e.view(&c, "Name").rows[row][col], "ë");
    let done = press(&[Confirm], &mut c);
    assert_eq!(done.name(), "Zoë");
}

#[test]
fn a_click_on_page_turns_the_page_as_confirm_does() {
    let mut c = in_debug_lang();
    let mut e = NameEntry::new("", PROFILE).with_pages(c.name_grid().to_vec());
    let page = Hit::new(Rect::new(0, 0, 8, 16), e.widget(), grid_item(5, 4));
    let mut click = PointerInput::at(1, 1);
    click.released = true;
    click.clicked = Some(page);
    sounds(&mut c);
    assert_eq!(e.point(Some(&click), &mut c), NameEvent::Open);
    assert_eq!(e.page(), 1);
    assert_eq!(e.focus(), (7, 4));
    assert_eq!(sounds(&mut c), ["ui_select"]);
}

#[test]
fn a_cell_the_font_doesnt_draw_is_left_out_and_an_empty_row_too() {
    let mut c = in_debug_lang();
    // The font draws ASCII and the capitals of the accented page's first
    // row but its first.
    let mut drawn: BTreeSet<char> = (' '..='~').collect();
    drawn.extend("ÁÂÃÄÅÆÇÈÉÊËÌ".chars());
    c.font_chars = Some(drawn);
    let mut e = NameEntry::new("", PROFILE).with_pages(c.name_grid().to_vec());
    let latin = e.view(&c, "Name");
    assert_eq!(latin.rows.len(), 6, "the Latin page is whole");
    e = on_page_cell(&mut c);
    e.handle(Confirm, &mut c);
    let accented = e.view(&c, "Name");
    assert_eq!(accented.rows[0].concat(), "ÁÂÃÄÅÆÇÈÉÊËÌ", "À left out");
    // Only the first row drawn: the digits and the bottom row follow it.
    assert_eq!(accented.rows.len(), 3);
    assert_eq!(e.focus(), (2, 4));
}

#[test]
fn a_focus_the_font_left_out_keeps_to_the_rows_left_in_view_and_keys() {
    let mut c = ctx();
    let mut e = NameEntry::new("", PROFILE);
    // On `z`, the last small letter.
    e.handle(CursorUp, &mut c);
    e.handle(CursorUp, &mut c);
    e.handle(CursorUp, &mut c);
    e.handle(CursorLeft, &mut c);
    assert_eq!(e.focus(), (3, 12));
    // The font loses the small letters: their two rows are left out.
    c.font_chars = Some(('A'..='Z').chain('0'..='9').chain(" -'".chars()).collect());
    let view = e.view(&c, "Name");
    assert_eq!(view.rows.len(), 4);
    assert_eq!(view.focus, (3, 4), "the bottom row's last cell: Done");
    // The keys act where the view shows it.
    e.handle(CursorLeft, &mut c);
    assert_eq!(e.focus(), (3, 3));
    assert_eq!(e.view(&c, "Name").rows[3][3], "Delete");
    // A focus on a row past the rows left in keeps to the last row.
    let mut c = ctx();
    let mut e = NameEntry::new("", PROFILE);
    e.handle(CursorUp, &mut c);
    assert_eq!(e.focus(), (5, 0), "the bottom row of six");
    c.font_chars = Some(('A'..='Z').chain('0'..='9').chain(" -'".chars()).collect());
    assert_eq!(e.view(&c, "Name").focus, (3, 0), "the bottom row of four");
}

#[test]
fn the_accented_page_snapshot() {
    let mut c = in_debug_lang();
    let mut e = on_page_cell(&mut c);
    e.name = "Zo".to_owned();
    e.handle(Confirm, &mut c);
    let view = e.view(&c, "Name");
    let rows = u16::try_from(glyph::grid_height(&view) + 2).unwrap();
    assert_eq!(glyph::grid_height(&view), 20, "fits a 24-row console");
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(46, rows), Cell::new(' ', black, black));
    glyph::paint_grid(&c.palette, &mut buf, Rect::new(1, 1, 44, 0), &view);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

#[test]
fn the_typing_box_puts_the_text_caret_after_the_name_and_a_fill_clears_it() {
    let c = ctx();
    let ink = c.palette.engine(EngineColor::Background);
    let blank = Cell::new(' ', ink, ink);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(40, 9), blank);
    assert_eq!(buf.text_caret(), None);
    let view = NameBox::new("Mei", PROFILE).view(&c, "Name");
    glyph::paint_typing(
        &c.palette,
        &mut buf,
        Rect::new(1, 1, 38, glyph::TYPING_HEIGHT),
        &view,
    );
    let (x, y) = buf.text_caret().unwrap();
    assert_eq!(buf.get(x, y).map(|cell| cell.glyph), Some('_'));
    assert_eq!(buf.get(x - 1, y).map(|cell| cell.glyph), Some('i'));
    // Part of the frame filled keeps it; the whole of it clears it.
    buf.fill_rect(Rect::new(0, 0, 4, 4), blank);
    assert_eq!(buf.text_caret(), Some((x, y)));
    buf.fill_rect(buf.bounds(), blank);
    assert_eq!(buf.text_caret(), None);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn a_box_keeps_only_what_the_rules_allow_and_never_too_wide(
        text in "[a-zA-Z0-9 ëéüßゆき×÷!'\\-]{0,30}",
        max_chars in 1_usize..12,
        digits in any::<bool>(),
        font_has_e in any::<bool>(),
    ) {
        let mut c = ctx();
        c.set_widths(CellWidths::wide(['ゆ', 'き']));
        let mut drawn: BTreeSet<char> = (' '..='~').collect();
        drawn.extend(['é', 'ü', 'ß', 'ゆ', 'き']);
        if font_has_e {
            drawn.insert('ë');
        }
        c.font_chars = Some(drawn);
        let rules = NameRules { max_chars, digits };
        let (name, _) = type_into(&mut c, rules, &text);
        prop_assert!(text_width(&name, c.widths()) <= max_chars);
        let mut so_far = String::new();
        for ch in name.chars() {
            prop_assert!(rules.allows(&so_far, ch, &c), "{ch:?} after {so_far:?}");
            so_far.push(ch);
        }
    }
}
