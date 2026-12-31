//! The profiles screen and the pointer (ticket 2418): the painter's hit
//! areas, hover and a click on the rows, and a box open over them that
//! takes the pointer alone.

use super::*;
use crate::frame::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, Rect as PxRect};
use crate::toy::{Action, Toy, ToyCtx, ctx};

type ProfilesScreen = super::ProfilesScreen<Toy>;
type FrameInput = crate::screen::FrameInput<Action>;

const PC: ConsoleSpec = ConsoleSpec::text(100, 32);

/// The toy's context with `Player 1` (in use) and seven more: the most.
fn full() -> ToyCtx {
    let mut c = ctx();
    for name in ["Mei", "Odo", "Ana", "Bo", "Cy", "Di", "Ed"] {
        c.add_profile(name).unwrap_or_else(|e| panic!("{e}"));
    }
    c
}

/// `s` painted on [`PC`].
fn painted(s: &ProfilesScreen, c: &ToyCtx) -> GlyphBuffer {
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf
}

/// The hit at the centre of the cell `(x, y)`.
fn hit_at(buf: &GlyphBuffer, x: i32, y: i32) -> Option<Hit> {
    let (cw, ch) = PC.cell_px();
    buf.hit_at(x * cw + cw / 2, y * ch + ch / 2)
}

/// A frame of the pointer at the centre of the cell `(x, y)` of `buf`:
/// moved there, or (`click`) clicked there.
fn pointer_at(buf: &GlyphBuffer, (x, y): (i32, i32), click: bool) -> FrameInput {
    let (cw, ch) = PC.cell_px();
    let mut p = PointerInput::at(x * cw + cw / 2, y * ch + ch / 2);
    p.over = hit_at(buf, x, y);
    if click {
        p.released = true;
        p.clicked = p.over;
    } else {
        p.moved = true;
    }
    FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(p))
}

#[test]
fn each_row_and_each_item_of_the_open_menu_is_a_hit_area() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    // The panel from column 30, 40 wide: the rows from row 7, the row
    // that adds one after a blank row.
    let buf = painted(&s, &c);
    let row = |buf: &GlyphBuffer, x, y| hit_at(buf, x, y).map(|h| (h.widget, h.item()));
    assert_eq!(row(&buf, 31, 7), Some((ROWS_WIDGET, Some(0))));
    assert_eq!(row(&buf, 68, 8), Some((ROWS_WIDGET, Some(1))));
    assert_eq!(row(&buf, 50, 15), None, "the blank row");
    assert_eq!(row(&buf, 50, 16), Some((ROWS_WIDGET, Some(8))), "Add");
    assert_eq!(row(&buf, 30, 7), None, "the border");
    assert_eq!(row(&buf, 69, 7), None, "the right border");
    // Mei's actions: Switch, Rename and Delete, in a box from row 12.
    s.update(&mut c, &pointer_at(&buf, (50, 8), true));
    let buf = painted(&s, &c);
    assert_eq!(row(&buf, 50, 13), Some((ACTIONS_WIDGET, None)), "the box");
    assert_eq!(row(&buf, 50, 14), Some((ACTIONS_WIDGET, Some(0))));
    assert_eq!(row(&buf, 50, 16), Some((ACTIONS_WIDGET, Some(2))));
    // An item spans the box's inner width: its borders are the box's.
    let (cw, _) = PC.cell_px();
    let area = buf
        .hits()
        .iter()
        .find(|h| h.widget == ACTIONS_WIDGET && h.item == Hit::AREA);
    let area = area.unwrap_or_else(|| panic!("no box")).rect;
    let (x, y, right) = (area.x / cw, 14, (area.x + area.w) / cw - 1);
    assert_eq!(
        row(&buf, x, y),
        Some((ACTIONS_WIDGET, None)),
        "the left border"
    );
    assert_eq!(row(&buf, x + 1, y), Some((ACTIONS_WIDGET, Some(0))));
    assert_eq!(row(&buf, right - 1, y), Some((ACTIONS_WIDGET, Some(0))));
    assert_eq!(
        row(&buf, right, y),
        Some((ACTIONS_WIDGET, None)),
        "the right border"
    );
}

/// A pointer released over `hit` (or only moved over it), however no
/// painter records it.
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

#[test]
fn a_hit_past_the_last_row_does_nothing() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    let shown = s.view(&c);
    let n = u32::try_from(shown.rows.len()).unwrap_or(u32::MAX);
    let past = Hit::new(PxRect::new(0, 0, 1, 1), ROWS_WIDGET, n);
    for click in [false, true] {
        assert!(s.point(&mut c, Some(&over(past, click))).is_none());
        assert_eq!(s.view(&c), shown, "click: {click}");
    }
}

#[test]
fn a_click_that_opens_a_box_ends_the_frames_input() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    // Mei's row: her actions open.
    let mei = Hit::new(PxRect::new(0, 0, 1, 1), ROWS_WIDGET, 1);
    assert!(s.point(&mut c, Some(&over(mei, true))).is_some());
    assert!(s.view(&c).actions.is_some());
    // The row that adds one, with room: the name box opens.
    let mut c = ctx();
    let mut s = ProfilesScreen::new(&c);
    let add = Hit::new(PxRect::new(0, 0, 1, 1), ROWS_WIDGET, 1);
    assert_eq!(s.focused(&c), RowKind::Profile(c.profiles().all()[0].id));
    assert!(s.point(&mut c, Some(&over(add, true))).is_some());
    let view = s.view(&c);
    assert!(view.typing.is_some() || view.grid.is_some(), "the name box");
}

#[test]
fn hover_focuses_a_row_and_a_click_confirms_it() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    let buf = painted(&s, &c);
    c.audio.take();
    s.update(&mut c, &pointer_at(&buf, (40, 9), false));
    assert_eq!(s.focused(&c), RowKind::Profile(id_of(&c, "Odo")));
    s.update(&mut c, &pointer_at(&buf, (40, 9), false));
    let sounds: Vec<_> = c
        .audio
        .take()
        .iter()
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect();
    assert_eq!(sounds, ["ui_move"], "once");
    // The keys move it on, and the still pointer leaves it there.
    let down = FrameInput::new(vec![crate::toy::Action::CursorDown], 0.0, vec![]);
    s.update(&mut c, &down);
    let moved = pointer_at(&buf, (40, 9), false).pointer().copied();
    let still = moved.map(|p| PointerInput { moved: false, ..p });
    s.update(
        &mut c,
        &FrameInput::new(vec![], 0.0, vec![]).with_pointer(still),
    );
    assert_eq!(s.focused(&c), RowKind::Profile(id_of(&c, "Ana")));
    // A click on Add, with the most profiles: refused, as Confirm is.
    s.update(&mut c, &pointer_at(&buf, (40, 16), true));
    assert_eq!(s.message(), Some(TOO_MANY_MESSAGE));
}

#[test]
fn with_a_box_open_a_click_outside_it_closes_it_and_reaches_no_row_under_it() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    let buf = painted(&s, &c);
    s.update(&mut c, &pointer_at(&buf, (50, 8), true));
    let open = s.view(&c);
    assert!(open.actions.is_some());
    let buf = painted(&s, &c);
    // On the box, over Di's row (row 13): nothing.
    s.update(&mut c, &pointer_at(&buf, (50, 13), false));
    s.update(&mut c, &pointer_at(&buf, (50, 13), true));
    assert_eq!(s.view(&c), open);
    // Outside every box, then beside it on Di's row and on the row that
    // adds one: it closes, and the focus stays on Mei.
    for at in [(1, 1), (32, 13), (32, 16)] {
        s.update(&mut c, &pointer_at(&buf, at, false));
        assert_eq!(s.view(&c), open, "{at:?}");
        c.audio.take();
        s.update(&mut c, &pointer_at(&buf, at, true));
        let closed = s.view(&c);
        assert_eq!(closed.actions, None, "{at:?}");
        assert!(closed.rows[1].focused && closed.typing.is_none(), "{at:?}");
        assert_eq!(c.audio.take().len(), 1, "the cancel sound");
        s.update(&mut c, &FrameInput::new(vec![Action::Confirm], 0.0, vec![]));
        assert_eq!(s.view(&c), open);
    }
    // A click on Delete opens the question; one on Yes deletes Mei.
    s.update(&mut c, &pointer_at(&buf, (50, 16), true));
    let buf = painted(&s, &c);
    let yes = (0..100)
        .find(|&x| {
            hit_at(&buf, x, 16).is_some_and(|h| h.widget == DELETE_WIDGET && h.item() == Some(0))
        })
        .unwrap_or_else(|| panic!("no Yes"));
    s.update(&mut c, &pointer_at(&buf, (yes, 16), true));
    assert!(c.profiles().all().iter().all(|p| p.name != "Mei"));
}

fn id_of(c: &ToyCtx, name: &str) -> ProfileId {
    let profile = c.profiles().all().iter().find(|p| p.name == name);
    profile.map_or_else(|| panic!("no {name}"), |p| p.id)
}

#[test]
fn a_click_outside_a_name_box_backs_out_and_asks_about_a_typed_name() {
    let mut c = ctx();
    let mut s = ProfilesScreen::new(&c);
    let click = |s: &mut ProfilesScreen, c: &mut ToyCtx, at| {
        let buf = painted(s, c);
        s.update(c, &pointer_at(&buf, at, true));
    };
    // The row that adds one, clicked, opens the typing box.
    let add = (50, 9);
    click(&mut s, &mut c, add);
    assert_eq!(s.naming(), Some(NamePurpose::Add));
    // On the box: nothing. Outside it: closed.
    click(&mut s, &mut c, (50, 16));
    assert!(s.naming().is_some());
    click(&mut s, &mut c, (1, 1));
    assert_eq!(s.naming(), None);
    // With a name typed it asks, and a click outside the question goes
    // back to the box.
    click(&mut s, &mut c, add);
    s.update(
        &mut c,
        &FrameInput::new(vec![], 0.0, vec![]).with_typing(vec![], vec!['M']),
    );
    click(&mut s, &mut c, (1, 1));
    assert!(s.view(&c).leaving.is_some());
    click(&mut s, &mut c, (1, 1));
    assert!(s.view(&c).leaving.is_none());
    assert_eq!(s.typed(), Some("M"));
}

#[test]
fn the_back_mark_closes_the_screen_as_cancel_does() {
    let mut c = ctx();
    let mut s = ProfilesScreen::new(&c);
    let buf = painted(&s, &c);
    let mark = (33, 6);
    let on = hit_at(&buf, mark.0, mark.1).map(|h| h.widget);
    assert_eq!(on, Some(crate::screens::BACK_WIDGET));
    s.update(&mut c, &pointer_at(&buf, mark, false));
    assert!(s.view(&c).back.is_some_and(|b| b.hovered));
    let t = s.update(&mut c, &pointer_at(&buf, mark, true));
    assert_eq!(format!("{t:?}"), "Pop");
    // Not while a box is open over it.
    s.update(&mut c, &pointer_at(&buf, (50, 7), true));
    assert!(s.view(&c).actions.is_some());
    let t = s.update(&mut c, &pointer_at(&buf, mark, true));
    assert_eq!(format!("{t:?}"), "None");
}
