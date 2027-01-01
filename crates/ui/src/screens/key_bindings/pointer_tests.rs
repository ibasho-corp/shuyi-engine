//! The key bindings screen's pointer from hits made by hand (ticket
//! 2418): each bound of the table's cells and of the choices, which no
//! painter reaches, and what a hover and a click leave focused.

use super::*;
use crate::frame::glyph_buffer::Rect;
use crate::frame::hit::grid_item;
use crate::toy::{KEY_ROWS, RIGHT_HANDED, Toy, ToyCtx, ctx};

type KeyBindingsScreen = super::KeyBindingsScreen<Toy>;
type LayoutBindings = crate::input::bindings::LayoutBindings<crate::toy::Action>;

/// The screen with the Debug key reserved whatever the build profile.
fn screen(c: &ToyCtx) -> KeyBindingsScreen {
    let reserved = LayoutBindings::from_def(c.game.keymap_def(), RIGHT_HANDED, true);
    KeyBindingsScreen::new(c, &KEY_ROWS).with_bindings(reserved)
}

/// The table's hit of `row` and `col`, as the painter records one.
fn table(row: usize, col: usize) -> Hit {
    Hit::new(
        Rect::new(0, 0, 1, 1),
        WidgetKey::default(),
        grid_item(row, col),
    )
}

/// A pointer released over `hit` (`click`), or only moved over it.
fn over(hit: Hit, click: bool) -> PointerInput {
    let mut p = PointerInput::at(0, 0);
    p.over = Some(hit);
    if click {
        p.released = true;
        p.clicked = Some(hit);
    } else {
        p.moved = true;
    }
    p
}

/// The cues played since the last call.
fn sounds(c: &mut ToyCtx) -> Vec<String> {
    let played = c.audio.take();
    played
        .iter()
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect()
}

/// The focused row and the slot chosen, which a row without slots keeps.
fn row_and_slot(s: &KeyBindingsScreen) -> (usize, usize) {
    (s.cursor.focus().0, s.cursor.goal())
}

#[test]
fn a_hit_past_the_tables_cells_does_nothing() {
    let mut c = ctx();
    let mut s = screen(&c);
    let n = s.rows.len();
    s.cursor.set_focus(1, 1);
    // A slot past the last, Restore defaults' second column, a third side
    // of the switch, and a row under the switch.
    for hit in [
        table(0, SLOTS),
        table(n, 1),
        table(n + 1, 2),
        table(n + 2, 0),
    ] {
        for click in [false, true] {
            sounds(&mut c);
            assert!(!s.point(&mut c, Some(&over(hit, click))), "{hit:?}");
            assert_eq!(row_and_slot(&s), (1, 1), "{hit:?}, click {click}");
            assert!(!s.capturing && s.restoring.is_none() && s.choice.is_none());
            assert_eq!(s.side(), Side::Keyboard);
            assert_eq!(sounds(&mut c), Vec::<String>::new(), "{hit:?}");
        }
    }
}

#[test]
fn hover_on_restore_keeps_the_slot_and_hover_on_a_slot_takes_it() {
    let mut c = ctx();
    let mut s = screen(&c);
    let n = s.rows.len();
    s.cursor.set_focus(1, 1);
    sounds(&mut c);
    assert!(!s.point(&mut c, Some(&over(table(n, 0), false))));
    assert_eq!(row_and_slot(&s), (n, 1), "Restore defaults, the slot kept");
    assert_eq!(sounds(&mut c), ["ui_move"]);
    // Still over it: nothing more.
    s.point(&mut c, Some(&over(table(n, 0), false)));
    assert_eq!(sounds(&mut c), Vec::<String>::new());
    // The first row's last slot.
    s.point(&mut c, Some(&over(table(0, 2), false)));
    assert_eq!(row_and_slot(&s), (0, 2));
    assert_eq!(sounds(&mut c), ["ui_move"]);
}

#[test]
fn a_click_on_a_slot_captures_there_and_one_on_restore_asks() {
    let mut c = ctx();
    let mut s = screen(&c);
    let n = s.rows.len();
    // No hover first: the click alone focuses the slot.
    assert!(s.point(&mut c, Some(&over(table(2, 1), true))), "a capture");
    assert_eq!(row_and_slot(&s), (2, 1));
    assert!(s.capturing);
    let mut s = screen(&c);
    s.cursor.set_focus(0, 1);
    assert!(
        s.point(&mut c, Some(&over(table(n, 0), true))),
        "the question"
    );
    assert!(s.restoring.is_some());
    assert_eq!(row_and_slot(&s), (n, 1), "Restore defaults, the slot kept");
}

#[test]
fn a_hit_past_the_last_choice_does_nothing() {
    let mut c = ctx();
    let mut s = screen(&c);
    s.choice = Some(0);
    let rect = Rect::new(0, 0, 1, 1);
    let len = u32::try_from(CHOICES.len()).unwrap_or(u32::MAX);
    let past = Hit::new(rect, CHOICES_WIDGET, len);
    for click in [false, true] {
        assert!(!s.point_choices(&mut c, Some(&over(past, click))));
        assert_eq!(s.choice, Some(0), "click {click}");
        assert!(!s.capturing);
    }
}

#[test]
fn a_click_outside_the_choices_closes_them() {
    let mut c = ctx();
    let mut s = screen(&c);
    s.choice = Some(1);
    let outside = Hit::new(Rect::new(0, 0, 1, 1), CHOICES_WIDGET, Hit::OUTSIDE);
    assert!(!s.point_choices(&mut c, Some(&over(outside, false))));
    assert_eq!(s.choice, Some(1), "a hover there does nothing");
    assert!(s.point_choices(&mut c, Some(&over(outside, true))));
    assert_eq!((s.choice, s.capturing), (None, false));
    assert_eq!(sounds(&mut c), ["ui_cancel"]);
}

#[test]
fn a_click_on_a_filled_slot_opens_the_choices_and_on_an_empty_one_captures() {
    let mut c = ctx();
    let mut s = screen(&c);
    let (action, _) = s.focus().unwrap_or_else(|| panic!("no action"));
    assert!(s.slot_names(&c, action)[0].is_some(), "the slot is filled");
    assert!(s.point(&mut c, Some(&over(table(0, 0), true))));
    assert_eq!((s.choice, s.capturing), (Some(0), false));
    s.choice = None;
    s.bindings.clear(action, 0);
    assert!(s.point(&mut c, Some(&over(table(0, 0), true))));
    assert_eq!((s.choice, s.capturing), (None, true));
}
