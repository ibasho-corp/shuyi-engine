//! The editing core: every edit on its own, the filter, the undo history,
//! what a frame does, and the glyph look.

use alloc::collections::BTreeSet;

use proptest::prelude::*;
use shuyi_assets::keymap::Key;

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::toy::{Action, ToyCtx, ctx};
use crate::widgets::name_entry;
use FieldEvent::{Cancel, Done, Open, Refused};

const PROFILE: NameRules = NameRules::new(12).with_digits(true);
const LEFT: EditKey = EditKey::Left { select: false };
const RIGHT: EditKey = EditKey::Right { select: false };
const HOME: EditKey = EditKey::Home { select: false };
const END: EditKey = EditKey::End { select: false };
const SELECT_LEFT: EditKey = EditKey::Left { select: true };
const SELECT_HOME: EditKey = EditKey::Home { select: true };
const WORD_LEFT: EditKey = EditKey::WordLeft { select: false };
const WORD_RIGHT: EditKey = EditKey::WordRight { select: false };

/// A field of a name by [`PROFILE`].
fn name(text: &str) -> TextField {
    TextField::new(text, Filter::name(PROFILE))
}

/// A field of any text, up to 80 cells.
fn free(text: &str) -> TextField {
    TextField::new(text, Filter::new(80))
}

/// Types `text` and then presses `keys`, in one frame.
fn frame(f: &mut TextField, c: &mut ToyCtx, text: &str, keys: &[Key]) -> FieldEvent {
    let chords = keys.iter().map(|&key| Chord::plain(key)).collect();
    let typed = text.chars().collect();
    let input = FrameInput::<Action>::new(vec![], 0.0, vec![]).with_typing(chords, typed);
    f.handle(&input, c)
}

fn edits(f: &mut TextField, c: &mut ToyCtx, keys: &[EditKey]) -> FieldEvent {
    keys.iter().fold(Open, |_, &key| f.edit(key, c))
}

/// The text with a `|` at the caret and the selection in brackets.
fn shown(f: &TextField) -> String {
    let mut shown = String::new();
    let selected = f.selection().unwrap_or(usize::MAX..usize::MAX);
    for (at, c) in f.text().chars().map(Some).chain([None]).enumerate() {
        let marks = [
            (at == selected.end, ']'),
            (at == f.caret(), '|'),
            (at == selected.start, '['),
        ];
        shown.extend(marks.iter().filter(|(on, _)| *on).map(|(_, c)| c));
        shown.extend(c);
    }
    shown
}

/// The sounds asked for since the last call.
fn sounds(c: &mut ToyCtx) -> Vec<String> {
    let cue = |r: crate::audio::AudioRequest<crate::toy::Voice>| r.cue().map(str::to_owned);
    c.audio.take().into_iter().filter_map(cue).collect()
}

#[test]
fn a_letter_goes_where_the_caret_is() {
    let (mut f, mut c) = (name(""), ctx());
    assert_eq!(frame(&mut f, &mut c, "Jon", &[Key::Left]), Open);
    assert_eq!(frame(&mut f, &mut c, "h", &[]), Open);
    assert_eq!(shown(&f), "Joh|n");
    assert_eq!(f.caret(), 3);
    assert!(sounds(&mut c).is_empty(), "typing is silent");
}

#[test]
fn a_selection_is_typed_over_and_an_arrow_goes_to_its_end() {
    let (mut f, mut c) = (name("John"), ctx());
    f.edit(SELECT_HOME, &mut c);
    assert_eq!((f.selection(), f.selected()), (Some(0..4), Some("John")));
    frame(&mut f, &mut c, "K", &[]);
    assert_eq!(shown(&f), "K|");
    let mut f = name("John");
    edits(&mut f, &mut c, &[LEFT, SELECT_LEFT, SELECT_LEFT]);
    assert_eq!(shown(&f), "J|[oh]n");
    let mut right = f.clone();
    f.edit(LEFT, &mut c);
    assert_eq!(shown(&f), "J|ohn");
    right.edit(RIGHT, &mut c);
    assert_eq!(shown(&right), "Joh|n");
    // Selecting back to where it began selects nothing.
    let back = EditKey::Right { select: true };
    edits(&mut right, &mut c, &[SELECT_LEFT, back]);
    assert_eq!(shown(&right), "Joh|n");
    // Select all, and each end.
    f.edit(EditKey::SelectAll, &mut c);
    assert_eq!(shown(&f), "[John]|");
    edits(&mut f, &mut c, &[HOME, LEFT]);
    assert_eq!(shown(&f), "|John");
    edits(&mut f, &mut c, &[END, RIGHT]);
    assert_eq!(shown(&f), "John|");
}

#[test]
fn a_field_made_end_only_goes_to_its_end_and_forgets_where_it_was() {
    let mut c = ctx();
    let mut f = free("ab");
    edits(&mut f, &mut c, &[EditKey::Home { select: true }]);
    let mut f = f.end_only();
    assert_eq!((f.caret(), f.selection()), (2, None));
    edits(&mut f, &mut c, &[EditKey::Undo]);
    assert_eq!(f.insert("X", &mut c), FieldEvent::Open);
    assert_eq!(f.text(), "abX");
}

#[test]
fn words_part_at_anything_but_a_letter_or_a_digit() {
    let mut c = ctx();
    let mut f = free("go to O'Neil-7b, ok");
    let mut stops = vec![];
    while f.caret() > 0 {
        f.edit(WORD_LEFT, &mut c);
        stops.push(f.caret());
    }
    assert_eq!(stops, [17, 13, 8, 6, 3, 0]);
    stops.clear();
    while f.caret() < 19 {
        f.edit(WORD_RIGHT, &mut c);
        stops.push(f.caret());
    }
    assert_eq!(stops, [2, 5, 7, 12, 15, 19]);
    f.edit(EditKey::WordLeft { select: true }, &mut c);
    assert_eq!(f.selected(), Some("ok"));
    edits(&mut f, &mut c, &[HOME, EditKey::WordRight { select: true }]);
    assert_eq!(f.selected(), Some("go"));
}

#[test]
fn deletes_take_a_character_a_word_or_the_selection() {
    let (mut f, mut c) = (name("Ann Lee"), ctx());
    f.edit(EditKey::DeleteWordBack, &mut c);
    assert_eq!(f.text(), "Ann ");
    f.edit(EditKey::DeleteWordBack, &mut c);
    assert_eq!(f.text(), "");
    assert_eq!(sounds(&mut c), ["ui_cancel", "ui_cancel"]);
    // With nothing to delete, nothing sounds.
    let none = frame(&mut f, &mut c, "", &[Key::Backspace, Key::Delete]);
    assert_eq!((none, sounds(&mut c)), (Open, vec![]));
    let mut f = name("Ébène");
    f.edit(HOME, &mut c);
    frame(
        &mut f,
        &mut c,
        "",
        &[Key::Delete, Key::Right, Key::Backspace],
    );
    assert_eq!(shown(&f), "|ène");
    edits(&mut f, &mut c, &[END, SELECT_LEFT, EditKey::DeleteForward]);
    assert_eq!(shown(&f), "èn|");
}

#[test]
fn what_the_filter_refuses_changes_nothing_and_sounds_denied() {
    let (mut f, mut c) = (name("Ann"), ctx());
    f.edit(HOME, &mut c);
    assert_eq!(frame(&mut f, &mut c, " ", &[]), Refused);
    assert_eq!(shown(&f), "|Ann");
    assert_eq!(sounds(&mut c), ["ui_cancel"]);
    // A space after the space.
    let mut f = name("Ann Lee");
    f.edit(WORD_LEFT, &mut c);
    assert_eq!(frame(&mut f, &mut c, " ", &[]), Refused);
    assert_eq!(shown(&f), "Ann |Lee");
    // The letter between two spaces.
    let mut f = name("A b C");
    edits(&mut f, &mut c, &[LEFT, LEFT]);
    assert_eq!(f.edit(EditKey::DeleteWordBack, &mut c), Refused);
    assert_eq!(shown(&f), "A b| C");
    // A key refused is told though the next one is taken.
    assert_eq!(
        frame(&mut f, &mut c, "", &[Key::Backspace, Key::Left]),
        Refused
    );
    assert_eq!(shown(&f), "A |b C");
    f.edit(RIGHT, &mut c);
    // A letter refused is no reason to drop the next.
    assert_eq!(frame(&mut f, &mut c, "!e", &[]), Refused);
    assert_eq!(shown(&f), "A be| C");
}

#[test]
fn a_text_goes_in_whole_or_not_at_all() {
    let mut c = ctx();
    let mut f = name("");
    assert_eq!(f.insert("Abcdefghijklm", &mut c), Refused);
    assert_eq!(f.text(), "");
    assert_eq!(f.insert("Abcdefghijkl", &mut c), Open);
    assert_eq!(shown(&f), "Abcdefghijkl|");
    f.edit(EditKey::SelectAll, &mut c);
    assert_eq!(f.insert("Kai!", &mut c), Refused);
    assert_eq!(f.insert("", &mut c), Open);
    assert_eq!(shown(&f), "[Abcdefghijkl]|");
    f.insert("Kai", &mut c);
    assert_eq!(shown(&f), "Kai|");
    // It is a step of its own, apart from what is typed on either side.
    frame(&mut f, &mut c, "a", &[]);
    f.insert("bc", &mut c);
    frame(&mut f, &mut c, "d", &[]);
    for text in ["Kaiabc", "Kaia", "Kai", "Abcdefghijkl", ""] {
        f.edit(EditKey::Undo, &mut c);
        assert_eq!(f.text(), text);
    }
}

#[test]
fn a_filter_takes_drawn_characters_its_check_allows_up_to_its_cells() {
    let mut c = ctx();
    let short = Filter::new(4);
    assert!(short.allows("a ! ", &c));
    assert!(!short.allows("abcde", &c));
    assert!(!short.allows("a\tb", &c));
    let even = Filter::new(4).with_check(|text| text.len().is_multiple_of(2));
    assert!(even.allows("ab", &c) && !even.allows("abc", &c));
    assert!(!even.allows("abcdef", &c));
    c.font_chars = Some(('a'..='z').collect::<BTreeSet<_>>());
    assert!(short.allows("a b", &c), "a space needs no glyph");
    assert!(!short.allows("é", &c));
    c.font_chars = None;
    c.set_widths(CellWidths::wide(['ゆ', 'き']));
    assert!(short.allows("ゆき", &c) && !short.allows("ゆきa", &c));
    // Equal by its most and its check.
    assert_eq!(Filter::name(PROFILE), Filter::name(PROFILE));
    assert_ne!(Filter::name(PROFILE), Filter::new(12));
    assert_ne!(Filter::new(12), Filter::name(PROFILE));
    let mut longer = short;
    assert_eq!(short, longer);
    longer.max_chars = 5;
    assert_ne!(short, longer);
    assert_eq!(format!("{short:?}"), "Filter { max_chars: 4, .. }");
}

#[test]
fn a_text_the_filter_refuses_from_the_start_can_be_deleted_from() {
    let mut c = ctx();
    let mut f = name("Ann  Lee");
    assert_eq!(frame(&mut f, &mut c, "a", &[]), Refused);
    assert_eq!(frame(&mut f, &mut c, "", &[Key::Backspace]), Open);
    edits(&mut f, &mut c, &[WORD_LEFT, EditKey::DeleteWordBack]);
    assert_eq!(f.text(), "Le", "through a text refused for another reason");
    assert_eq!(frame(&mut f, &mut c, "o", &[]), Open);
}

#[test]
fn undo_takes_back_a_run_and_redo_gives_it_again() {
    let (mut f, mut c) = (name(""), ctx());
    frame(&mut f, &mut c, "Jo", &[]);
    frame(&mut f, &mut c, "n", &[]);
    f.edit(EditKey::Undo, &mut c);
    assert_eq!(shown(&f), "|");
    f.edit(EditKey::Redo, &mut c);
    assert_eq!(shown(&f), "Jon|");
    frame(&mut f, &mut c, "", &[Key::Left]);
    frame(&mut f, &mut c, "h", &[]);
    f.edit(EditKey::Undo, &mut c);
    assert_eq!(shown(&f), "Jo|n");
    // An edit after an undo leaves nothing to redo.
    frame(&mut f, &mut c, "a", &[]);
    f.edit(EditKey::Redo, &mut c);
    assert_eq!(shown(&f), "Joa|n");
    // Deletes are a run apart from typing, and a selection's is its own.
    frame(&mut f, &mut c, "", &[Key::Backspace, Key::Delete]);
    assert_eq!(shown(&f), "Jo|");
    edits(&mut f, &mut c, &[SELECT_LEFT, EditKey::DeleteForward]);
    for text in ["J|[o]", "Joa|n", "Jo|n"] {
        f.edit(EditKey::Undo, &mut c);
        assert_eq!(shown(&f), text);
    }
}

#[test]
fn undo_goes_back_64_steps_and_no_more() {
    let (mut f, mut c) = (free(""), ctx());
    for _ in 0..65 {
        frame(&mut f, &mut c, "a", &[Key::End]);
    }
    edits(&mut f, &mut c, &[EditKey::Undo; 64]);
    assert_eq!(f.text(), "a");
    f.edit(EditKey::Undo, &mut c);
    assert_eq!(f.text(), "a");
    edits(&mut f, &mut c, &[EditKey::Redo; 65]);
    assert_eq!(f.text().len(), 65);
}

#[test]
fn a_field_of_digits_edits_at_its_end_alone() {
    let (mut f, mut c) = (TextField::digits("", 3), ctx());
    assert_eq!(f.insert("3a", &mut c), Refused);
    assert_eq!(f.insert("1000", &mut c), Refused);
    assert_eq!(f.insert("37", &mut c), Open);
    frame(&mut f, &mut c, "", &[Key::Left, Key::Home, Key::Delete]);
    edits(
        &mut f,
        &mut c,
        &[EditKey::SelectAll, WORD_LEFT, SELECT_HOME],
    );
    assert_eq!(shown(&f), "37|");
    frame(&mut f, &mut c, "5", &[Key::Backspace, Key::Backspace]);
    assert_eq!(shown(&f), "3|");
    f.edit(EditKey::Undo, &mut c);
    assert_eq!(shown(&f), "375|");
}

#[test]
fn a_frame_stops_at_the_key_that_ends_it_and_marks_typing_until_then() {
    let (mut f, mut c) = (name("Jo"), ctx());
    assert_eq!(frame(&mut f, &mut c, "!", &[]), Refused);
    assert!(c.is_taking_text());
    c.clear_taking_text();
    sounds(&mut c);
    let keys = [Key::Up, Key::Enter, Key::Backspace];
    assert_eq!(frame(&mut f, &mut c, "n", &keys), Done);
    assert_eq!(f.text(), "Jon");
    assert_eq!(frame(&mut f, &mut c, "", &[Key::Escape]), Cancel);
    assert!(!c.is_taking_text());
    assert!(sounds(&mut c).is_empty(), "those sounds are the screen's");
}

/// `view` painted on a row of `cells` cells, between two rows of dots.
fn painted(c: &ToyCtx, cells: u16, view: &TextFieldView) -> GlyphBuffer {
    let ink = c.palette.engine(EngineColor::Text);
    let spec = ConsoleSpec::text(cells + 4, 3);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new('.', ink, ink));
    let rect = Rect::new(2, 1, i32::from(cells), 1);
    glyph::paint(&c.palette, &mut buf, rect, view);
    buf
}

/// The cells of the painted row in the focused colours.
fn lit(c: &ToyCtx, buf: &GlyphBuffer) -> Vec<i32> {
    let bar = c.palette.engine(EngineColor::Focus);
    let on = |x: &i32| buf.get(*x, 1).is_some_and(|cell| cell.bg == bar);
    (0..i32::from(buf.width())).filter(on).collect()
}

#[test]
fn the_caret_is_after_the_text_or_on_the_character_it_is_before() {
    let mut c = ctx();
    let mut f = name("John");
    let buf = painted(&c, 8, &f.view(&c, 8));
    assert_eq!(buf.row_text(1), "..John_   ..");
    assert_eq!((buf.text_caret(), lit(&c, &buf)), (Some((6, 1)), vec![]));
    f.edit(LEFT, &mut c);
    let buf = painted(&c, 8, &f.view(&c, 8));
    assert_eq!(buf.row_text(1), "..John    ..");
    assert_eq!((buf.text_caret(), lit(&c, &buf)), (Some((5, 1)), vec![5]));
    edits(&mut f, &mut c, &[SELECT_LEFT, SELECT_LEFT]);
    let buf = painted(&c, 8, &f.view(&c, 8));
    let caret = Some((3, 1));
    assert_eq!((buf.text_caret(), lit(&c, &buf)), (caret, vec![3, 4]));
    f.edit(EditKey::SelectAll, &mut c);
    let buf = painted(&c, 8, &f.view(&c, 8));
    assert_eq!(buf.row_text(1), "..John_   ..");
    assert_eq!(lit(&c, &buf), [2, 3, 4, 5]);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

#[test]
fn a_wide_letter_before_the_caret_counts_two_cells() {
    let mut c = ctx();
    let widths = CellWidths::wide(['ゆ', 'き']);
    c.set_widths(widths.clone());
    let mut f = free("ゆき");
    f.edit(LEFT, &mut c);
    let ink = c.palette.engine(EngineColor::Text);
    let blank = Cell::new('.', ink, ink);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(8, 1), blank);
    buf.set_widths(widths);
    let rect = Rect::new(1, 0, 6, 1);
    glyph::paint(&c.palette, &mut buf, rect, &f.view(&c, 6));
    assert_eq!(buf.text_caret(), Some((3, 0)));
    // In four cells the caret's letter fits whole, and in three it is alone.
    assert_eq!(f.view(&c, 4).first, 0);
    assert_eq!(f.view(&c, 3).first, 1);
}

#[test]
fn a_text_wider_than_its_box_scrolls_to_its_caret() {
    let mut c = ctx();
    let mut f = free("abcdefghij");
    let view = f.view(&c, 5);
    assert_eq!(view.first, 6);
    let buf = painted(&c, 5, &view);
    assert_eq!(buf.row_text(1), "..ghij_..");
    edits(&mut f, &mut c, &[WORD_LEFT, RIGHT, RIGHT]);
    let buf = painted(&c, 5, &f.view(&c, 5));
    assert_eq!(buf.row_text(1), "..abcde..");
    assert_eq!(buf.text_caret(), Some((4, 1)));
    assert_eq!(free("abcd").view(&c, 5).first, 0, "it fits with its caret");
    assert_eq!(f.view(&c, 0).first, 2, "no room shows nothing before it");
    let mut fresh = TextFieldView::new("abcdefghij");
    fresh.first = 6;
    assert_eq!(fresh, view);
}

/// The name box shows its caret as the field does, its name in place.
#[test]
fn the_name_box_shows_the_caret_inside_the_name() {
    let mut c = ctx();
    let mut b = name_entry::NameBox::new("Jon", PROFILE);
    let input =
        |chords, text| FrameInput::<Action>::new(vec![], 0.0, vec![]).with_typing(chords, text);
    b.handle(&input(vec![Chord::plain(Key::Left)], vec![]), &mut c);
    b.handle(&input(vec![], vec!['h']), &mut c);
    let view = b.view(&c, "Name");
    assert_eq!((view.typed.as_str(), view.caret), ("John", 3));
    let ink = c.palette.engine(EngineColor::Background);
    let blank = Cell::new(' ', ink, ink);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(40, 9), blank);
    let rect = Rect::new(1, 1, 38, name_entry::glyph::TYPING_HEIGHT);
    name_entry::glyph::paint_typing(&c.palette, &mut buf, rect, &view);
    let (x, y) = buf.text_caret().unwrap();
    let glyph = |x| buf.get(x, y).unwrap().glyph;
    assert_eq!((glyph(x - 1), glyph(x), glyph(x + 1)), ('h', 'n', ' '));
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
    // The view a game builds itself has its caret after the name.
    let built = name_entry::TypingView::new("Name", "John", view.hint);
    assert_eq!((built.caret, built.selection), (4, None));
}

/// Any one thing a player does in a field.
#[derive(Debug, Clone)]
enum Step {
    Type(char),
    Insert(String),
    Backspace,
    Edit(EditKey),
}

fn step() -> impl Strategy<Value = Step> {
    let moves = (0..6, any::<bool>()).prop_map(|(key, select)| {
        Step::Edit(match key {
            0 => EditKey::Left { select },
            1 => EditKey::Right { select },
            2 => EditKey::Home { select },
            3 => EditKey::End { select },
            4 => EditKey::WordLeft { select },
            _ => EditKey::WordRight { select },
        })
    });
    let others = prop::sample::select(vec![
        EditKey::DeleteForward,
        EditKey::DeleteWordBack,
        EditKey::SelectAll,
    ]);
    let typed = prop::sample::select(vec!['a', 'b', ' ', 'ë', '!', '-', '\'']);
    prop_oneof![
        4 => typed.prop_map(Step::Type),
        1 => "[a-c ゆ]{0,5}".prop_map(Step::Insert),
        2 => Just(Step::Backspace),
        4 => moves,
        2 => others.prop_map(Step::Edit),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn any_edits_keep_the_caret_inside_and_the_text_allowed_and_undo_to_the_start(
        steps in prop::collection::vec(step(), 0..60),
    ) {
        let mut c = ctx();
        let mut f = name("Ann Lee");
        for step in steps {
            let before = f.clone();
            let event = match &step {
                Step::Type(one) => frame(&mut f, &mut c, &one.to_string(), &[]),
                Step::Insert(text) => f.insert(text, &mut c),
                Step::Backspace => frame(&mut f, &mut c, "", &[Key::Backspace]),
                Step::Edit(key) => f.edit(*key, &mut c),
            };
            if event == Refused {
                prop_assert_eq!(&f, &before);
            }
            let len = f.text().chars().count();
            prop_assert!(f.caret() <= len);
            prop_assert!(f.selection().is_none_or(|s| s.start < s.end && s.end <= len));
            prop_assert!(PROFILE.allows_text(&c, f.text()), "{:?}", f.text());
        }
        let last = f.text().to_owned();
        edits(&mut f, &mut c, &[EditKey::Undo; 64]);
        prop_assert_eq!(f.text(), "Ann Lee");
        edits(&mut f, &mut c, &[EditKey::Redo; 64]);
        prop_assert_eq!(f.text(), last);
    }
}
