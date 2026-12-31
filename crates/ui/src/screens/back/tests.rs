//! The Back mark alone: when it shows, its hover, its click and its look.
//! Each screen's own tests click it there.

use super::*;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::message_log::MessageLog;
use crate::screen::{FrameInput, Screen};
use crate::screens::key_bindings::KeyBindingsScreen;
use crate::screens::layout_picker::LayoutPickerScreen;
use crate::screens::levels::LevelSelect;
use crate::screens::log_history::LogHistory;
use crate::screens::options::OptionsScreen;
use crate::screens::profiles::ProfilesScreen;
use crate::toy::{Action, KEY_ROWS, LEGEND, Toy, ToyCtx, ctx, ctx_without, option_rows};

/// A pointer over the mark (`on`) or elsewhere, that moved or clicked.
fn pointer(on: bool, clicked: bool) -> PointerInput {
    let hit = on.then(|| Hit::new(Rect::new(0, 0, 8, 16), BACK_WIDGET, 0));
    let mut p = PointerInput::at(1, 1);
    p.moved = !clicked;
    p.over = hit;
    p.clicked = hit.filter(|_| clicked);
    p
}

#[test]
fn it_shows_where_a_click_can_reach_it() {
    let shows = |pointer, touch, takes| {
        let mut c = ctx();
        c.platform.pointer = pointer;
        c.platform.touch = touch;
        c.game.pointer = takes;
        BackMark::default().view(&c).is_some()
    };
    assert!(shows(true, false, true));
    assert!(shows(false, true, true));
    assert!(!shows(false, false, true));
    assert!(!shows(true, true, false), "a game that takes no pointer");
}

#[test]
fn a_hover_lights_it_and_a_click_is_taken_once() {
    let c = ctx();
    let mut mark = BackMark::default();
    let lit = |mark: BackMark| mark.view(&c).is_some_and(|v| v.hovered);
    assert!(!mark.clicked(None));
    assert!(!mark.clicked(Some(&pointer(true, false))));
    assert!(lit(mark));
    // A still pointer leaves it lit, one that moved off doesn't.
    assert!(!mark.clicked(Some(&PointerInput::at(1, 1))));
    assert!(lit(mark));
    assert!(!mark.clicked(Some(&pointer(false, false))));
    assert!(!lit(mark));
    mark.clicked(Some(&pointer(true, false)));
    assert!(mark.clicked(Some(&pointer(true, true))));
    assert!(!lit(mark), "not lit under what the click opened");
    assert!(!mark.clicked(Some(&pointer(false, true))));
}

/// The first row of a console with `view`'s mark on it, and the cells it
/// is hit on.
fn painted(c: &ToyCtx, view: &BackView) -> (String, i32) {
    let bg = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(20, 2), Cell::new('.', bg, bg));
    let on = (PanelKind::Menu, bg);
    paint_back_mark(c, view, &mut buf, (1, 0), on, &c.widget_look());
    let row = (0..12).filter_map(|x| buf.get(x, 0)).map(|c| c.glyph);
    let hit = |x| {
        buf.hit_at(x * 8 + 4, 8)
            .is_some_and(|h| h.widget == BACK_WIDGET)
    };
    (row.collect(), (0..20).filter(|&x| hit(x)).count() as i32)
}

#[test]
fn it_is_an_arrow_and_its_name_and_the_arrow_alone_without_its_text() {
    let c = ctx();
    let mut view = BackMark::default().view(&c).unwrap();
    assert_eq!(view, BackView::new("Back"));
    assert_eq!(painted(&c, &view), ("..◄ Back....".to_owned(), 8));
    // A bar has its edges painted.
    view.hovered = true;
    assert_eq!(painted(&c, &view), (". ◄ Back ...".to_owned(), 8));

    let old = ctx_without(&[BACK_KEY]);
    let view = BackMark::default().view(&old).unwrap();
    assert_eq!(painted(&old, &view), ("..◄.........".to_owned(), 3));
}

#[test]
fn a_click_outside_is_told_by_the_box_it_is_outside_of() {
    let on = |widget, item| {
        let mut p = PointerInput::at(0, 0);
        p.clicked = Some(Hit::new(Rect::new(0, 0, 8, 16), WidgetKey(widget), item));
        clicked_outside(Some(&p), WidgetKey(3))
    };
    assert!(on(3, Hit::OUTSIDE));
    assert!(!on(2, Hit::OUTSIDE));
    assert!(!on(3, Hit::AREA));
    assert!(!clicked_outside(None, WidgetKey(3)));
}

/// Every screen of the engine that Cancel leaves and no row does.
fn screens(c: &ToyCtx) -> Vec<Box<dyn Screen<Toy>>> {
    vec![
        Box::new(OptionsScreen::new(option_rows)),
        Box::new(KeyBindingsScreen::new(c, &KEY_ROWS)),
        Box::new(ProfilesScreen::new(c)),
        Box::new(LayoutPickerScreen::change(c, &LEGEND)),
        Box::new(LevelSelect::<Toy>::new(
            |_| 3,
            |c, _| Box::new(ProfilesScreen::new(c)),
        )),
        Box::new(LogHistory::new(MessageLog::default())),
    ]
}

/// The marks' areas on `screen` drawn on a console of `cols` by `rows`.
fn marks(screen: &dyn Screen<Toy>, c: &ToyCtx, (cols, rows): (u16, u16)) -> Vec<Hit> {
    let bg = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(cols, rows);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', bg, bg));
    screen.draw(c, &mut buf);
    let marks = buf.hits().iter().filter(|h| h.widget == BACK_WIDGET);
    // On top of what is under it, and whole.
    let mark = |h: &Hit| {
        let (x, y) = (h.rect.x + h.rect.w / 2, h.rect.y + h.rect.h / 2);
        assert_eq!(buf.hit_at(x, y), Some(*h), "{}", screen.name());
        *h
    };
    marks.map(mark).collect()
}

#[test]
fn a_click_on_its_back_mark_leaves_every_screen_that_cancel_leaves() {
    let mut c = ctx();
    for mut screen in screens(&c) {
        let name = screen.name();
        let mark = marks(screen.as_ref(), &c, (100, 32));
        assert_eq!(mark.len(), 1, "{name}");
        assert_eq!(marks(screen.as_ref(), &c, (40, 15)).len(), 1, "{name}");
        // A hover lights it and leaves nothing.
        let mut over = PointerInput::at(1, 1);
        over.moved = true;
        over.over = Some(mark[0]);
        let mut click = over;
        click.released = true;
        click.clicked = Some(mark[0]);
        let mut frame = |pointer| {
            let input = FrameInput::<Action>::new(vec![], 0.0, vec![]);
            let t = screen.update(&mut c, &input.with_pointer(Some(pointer)));
            format!("{t:?}")
        };
        assert_eq!(frame(over), "None", "{name}");
        assert_eq!(frame(click), "Pop", "{name}");
    }
}

#[test]
fn no_screen_shows_the_mark_without_a_pointer_or_a_touch_screen() {
    let mut c = ctx();
    c.platform.pointer = false;
    c.platform.touch = false;
    for screen in screens(&c) {
        assert_eq!(
            marks(screen.as_ref(), &c, (100, 32)),
            [],
            "{}",
            screen.name()
        );
    }
}

#[test]
fn a_picker_that_must_be_answered_has_no_back_mark() {
    let c = ctx();
    let picker = LayoutPickerScreen::new(&c, &LEGEND);
    assert_eq!(picker.view(&c).back, None);
    assert_eq!(marks(&picker, &c, (100, 32)), []);
}
