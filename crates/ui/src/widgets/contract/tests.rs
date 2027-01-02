//! The widget contract on every widget of the engine: sizes and cells as
//! their own painters give them, answers, sounds, hits under the key, a
//! whole frame's input, and a game's own kinds.

use proptest::prelude::*;
use shuyi_assets::keymap::Key;

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::frame::hit::{Hit, grid_item};
use crate::text::Label;
use crate::toy::{self, Action, Toy, ToyCtx, ctx};
use crate::widgets::text_field::{self, Filter, TextField};
use crate::widgets::{
    Ask, Count, Menu, MenuItem, NameBox, NameEntry, NameRules, PopupMenu, Scroll, Titled, ask,
    menu, name_entry, popup,
};
use Action::{Cancel, Confirm, CursorDown, CursorLeft, CursorRight, CursorUp, Info};
use WidgetEvent::{Cancelled, Changed, Chosen, Done};

const KEY: WidgetKey = WidgetKey(7);
const ROOM: Size = Size { w: 60, h: 20 };
const RULES: NameRules = NameRules::new(8);

/// Hoe, a disabled Seeds and Can, wrapping.
fn tools() -> Menu<u8> {
    Menu::new(vec![
        MenuItem::new("Hoe").with_value(10),
        MenuItem::disabled("Seeds").with_value(20),
        MenuItem::new("Can").with_value(30),
    ])
    .keyed(KEY)
}

/// Keep, Discard or Back, which Cancel answers too.
fn question() -> Ask<char> {
    let answers = [
        ('k', "options.leave.keep"),
        ('d', "options.leave.discard"),
        ('b', "options.leave.back"),
    ];
    Ask::new("options.question.keep", answers)
        .cancelled_by('b')
        .keyed(KEY)
}

fn yes_no() -> Ask<bool> {
    Ask::yes_no("options.question.restore", "options.question.answers").keyed(KEY)
}

fn title() -> Label {
    Label::Text("Name".to_owned())
}

fn name_box(name: &str) -> Titled<NameBox> {
    NameBox::new(name, RULES).titled(title())
}

fn text_field(text: &str) -> TextField {
    TextField::new(text, Filter::new(8))
}

fn name_entry(name: &str) -> Titled<NameEntry> {
    NameEntry::new(name, RULES).keyed(KEY).titled(title())
}

/// A pop-up of [`tools`]' rows, open at the frame's top left.
fn open_popup() -> PopupMenu<u8> {
    let mut popup = PopupMenu::new(tools().items().to_vec()).keyed(KEY);
    popup.open_at(Rect::new(0, 0, 8, 16));
    popup
}

/// Every widget of the engine, as a screen would hold them.
fn all() -> Vec<Box<dyn Widget<Toy>>> {
    vec![
        Box::new(tools()),
        Box::new(Menu::new(vec![MenuItem::new("One")]).keyed(KEY)),
        Box::new(question()),
        Box::new(yes_no()),
        Box::new(name_box("Ana")),
        Box::new(name_entry("Ana")),
        Box::new(open_popup()),
        Box::new(Count::new("options.question.keep", 5).keyed(KEY)),
        Box::new(text_field("Ana")),
    ]
}

fn frame(c: &ToyCtx) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    GlyphBuffer::with_spec(ConsoleSpec::text(60, 20), Cell::new('x', black, black))
}

/// `widget` measured, and painted at `(x, y)` in a rectangle of that size.
fn painted(widget: &dyn Widget<Toy>, c: &ToyCtx, (x, y): (i32, i32)) -> (Rect, GlyphBuffer) {
    let Size { w, h } = widget.measure(c, ROOM);
    let rect = Rect::new(x, y, w, h);
    let mut buf = frame(c);
    widget.paint(&PaintCtx::new(c, rect), &mut buf);
    (rect, buf)
}

/// Asserts that `widget` paints at `at` the cells and the hits `own` does.
fn same_as(widget: &dyn Widget<Toy>, at: (i32, i32), own: impl FnOnce(&mut GlyphBuffer, Rect)) {
    same_but(widget, at, own, None);
}

/// [`same_as`], but for the hits of `own` on the item `without`.
fn same_but(
    widget: &dyn Widget<Toy>,
    at: (i32, i32),
    own: impl FnOnce(&mut GlyphBuffer, Rect),
    without: Option<u32>,
) {
    let c = ctx();
    let (rect, buf) = painted(widget, &c, at);
    let mut expected = frame(&c);
    own(&mut expected, rect);
    let snapshot = |b: &GlyphBuffer| b.to_snapshot(&c.palette);
    assert_eq!(snapshot(&buf), snapshot(&expected), "{}", widget.kind());
    let mut hits = expected.hits().to_vec();
    hits.retain(|h| Some(h.item) != without);
    assert_eq!(buf.hits(), hits, "{}", widget.kind());
}

fn act(widget: &mut dyn Widget<Toy>, c: &mut ToyCtx, action: Action) -> Handled {
    widget.handle(c, &WidgetInput::new(Some(action), None))
}

fn point(widget: &mut dyn Widget<Toy>, c: &mut ToyCtx, pointer: PointerInput) -> Handled {
    widget.handle(c, &WidgetInput::new(None, Some(&pointer)))
}

/// A pointer that moved over `item` of the widget keyed `key`.
fn hover(key: WidgetKey, item: u32) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    p.moved = true;
    p.over = Some(Hit::new(Rect::new(0, 0, 8, 16), key, item));
    p
}

/// A click on `item` of the widget keyed `key`.
fn click(key: WidgetKey, item: u32) -> PointerInput {
    let mut p = hover(key, item);
    p.moved = false;
    p.released = true;
    p.clicked = p.over;
    p
}

/// The sounds asked for since the last call.
fn sounds(c: &mut ToyCtx) -> Vec<String> {
    let cue = |r: crate::audio::AudioRequest<toy::Voice>| r.cue().map(str::to_owned);
    c.audio.take().into_iter().filter_map(cue).collect()
}

/// A frame of `actions`.
fn pressed(actions: &[Action]) -> FrameInput<Action> {
    FrameInput::new(actions.to_vec(), 0.0, vec![])
}

#[test]
fn each_widget_says_its_kind() {
    let widgets = all();
    let mut kinds: Vec<_> = widgets.iter().map(|w| w.kind()).collect();
    kinds.dedup();
    let expected = [
        "menu",
        "question",
        "name_box",
        "name_entry",
        "popup_menu",
        "count",
        "text_field",
    ];
    assert_eq!(kinds, expected);
}

#[test]
fn a_menu_measures_and_paints_as_its_glyph_look() {
    let c = ctx();
    let menu = tools();
    let (w, h) = menu::glyph::size(&c, &menu.view());
    assert_eq!(menu.measure(&c, ROOM), Size { w, h });
    same_as(&menu, (4, 3), |buf, _| {
        menu::glyph::paint(&c, &menu.view(), buf, 4, 3);
    });
}

#[test]
fn a_question_measures_and_paints_as_its_glyph_look() {
    let c = ctx();
    // Among other widgets it leaves them their clicks.
    let among = Some(Hit::OUTSIDE);
    let view = question().view(&c);
    let middle = ask::glyph::rect(&view, &frame(&c));
    let size = question().measure(&c, ROOM);
    assert_eq!((size.w, size.h), (middle.w, middle.h));
    same_but(
        &question(),
        (middle.x, middle.y),
        |buf, _| {
            ask::glyph::paint_in(&c, &view, buf);
        },
        among,
    );
    let view = yes_no().view(&c);
    let middle = ask::glyph::rect(&view, &frame(&c));
    same_but(
        &yes_no(),
        (middle.x, middle.y),
        |buf, _| {
            ask::glyph::paint_in(&c, &view, buf);
        },
        among,
    );
}

#[test]
fn a_question_is_painted_where_it_is_told() {
    let c = ctx();
    let (rect, buf) = painted(&question(), &c, (1, 2));
    assert_eq!(buf.get(1, 2).map(|c| c.glyph), Some('╔'));
    let end = (rect.x + rect.w - 1, rect.y + rect.h - 1);
    assert_eq!(buf.get(end.0, end.1).map(|c| c.glyph), Some('╝'));
}

#[test]
fn the_name_boxes_paint_as_their_glyph_looks() {
    let c = ctx();
    let typing = NameBox::new("Ana", RULES).view(&c, "Name");
    same_as(&name_box("Ana"), (2, 3), |buf, rect| {
        name_entry::glyph::paint_typing_in(&c, buf, rect, &typing);
    });
    let grid = name_entry("Ana").widget.view(&c, "Name");
    same_as(&name_entry("Ana"), (2, 3), |buf, rect| {
        name_entry::glyph::paint_grid_in(&c, buf, rect, &grid);
    });
}

#[test]
fn a_name_box_measures_its_longest_line_and_does_not_grow_as_it_is_typed_in() {
    let c = ctx();
    let hint = c.text(name_entry::TYPE_HINT).chars().count();
    let size = name_box("").measure(&c, ROOM);
    let cells = i32::try_from(hint).unwrap();
    assert_eq!(
        (size.w, size.h),
        (cells + 4, name_entry::glyph::TYPING_HEIGHT)
    );
    assert_eq!(name_box("Anabelle").measure(&c, ROOM), size);
    // A row of the grid is its labels, each with a space either side.
    let entry = name_entry("Ana");
    let view = entry.view(&c);
    let row = |labels: &Vec<String>| labels.iter().map(|l| l.chars().count() + 2).sum::<usize>();
    let widest = i32::try_from(view.rows.iter().map(row).max().unwrap()).unwrap();
    let height = name_entry::glyph::grid_height(&view);
    let size = Size {
        w: widest + 4,
        h: height,
    };
    assert_eq!(entry.measure(&c, ROOM), size);
    // A longer title is whole in the border, and a longer name inside it.
    let long = "A name for the farm, and for the dog that guards it";
    let titled = NameBox::new("", RULES).titled(Label::Text(long.to_owned()));
    let (rect, buf) = painted(&titled, &c, (0, 0));
    let top: String = (0..rect.w)
        .map(|x| buf.get(x, 0).map_or(' ', |c| c.glyph))
        .collect();
    assert!(top.contains(long), "{top}");
    let wide = NameBox::new("", NameRules::new(50)).titled(title());
    assert_eq!(wide.measure(&c, ROOM).w, 55);
}

#[test]
fn a_popup_measures_its_box_and_places_itself() {
    let c = ctx();
    let popup = open_popup();
    let view = popup.view().unwrap();
    let (w, h) = menu::glyph::size(&c, &view.menu);
    assert_eq!(popup.measure(&c, ROOM), Size { w, h });
    same_as(&popup, (30, 9), |buf, _| {
        popup::glyph::paint(&c, &view, buf);
    });
    // Closed, it takes no room, paints nothing and leaves the input alone.
    let mut closed = PopupMenu::new(tools().items().to_vec());
    assert_eq!(closed.measure(&c, ROOM), Size::default());
    same_as(&closed, (0, 0), |_, _| {});
    assert_eq!(Widget::<Toy>::keeps(&closed), []);
    assert_eq!(act(&mut closed, &mut ctx(), Confirm), Handled::Unused);
}

#[test]
fn a_menu_uses_up_and_down_and_gives_left_and_right_away() {
    let mut c = ctx();
    let mut menu = tools();
    for action in [CursorDown, CursorUp] {
        assert_eq!(act(&mut menu, &mut c, action), Handled::Used, "{action:?}");
    }
    for action in [CursorLeft, CursorRight, Info] {
        let handled = act(&mut menu, &mut c, action);
        assert_eq!(handled, Handled::Unused, "{action:?}");
    }
    assert_eq!(sounds(&mut c), ["ui_move", "ui_move"]);
    act(&mut menu, &mut c, CursorDown);
    let chosen = act(&mut menu, &mut c, Confirm);
    assert_eq!(chosen, Handled::Event(Chosen(2)));
    assert_eq!(menu.value(2), Some(&30));
    let cancelled = act(&mut menu, &mut c, Cancel);
    assert_eq!(cancelled, Handled::Event(Cancelled));
    assert_eq!(Widget::<Toy>::keeps(&menu), [Dir::Up, Dir::Down]);
    // A menu with nothing to back out of leaves Cancel to the screen.
    let mut menu = tools().without_cancel();
    assert_eq!(act(&mut menu, &mut c, Cancel), Handled::Unused);
}

#[test]
fn a_confirm_a_menu_refuses_is_used_and_an_empty_menus_is_not() {
    let mut c = ctx();
    let mut menu = tools().browsing_disabled().focused(1);
    assert_eq!(act(&mut menu, &mut c, Confirm), Handled::Used);
    assert_eq!(sounds(&mut c), ["ui_cancel"], "the denied sound");
    let mut empty = Menu::<u8>::new(vec![]);
    assert_eq!(act(&mut empty, &mut c, Confirm), Handled::Unused);
}

#[test]
fn a_click_on_a_menus_row_chooses_it_and_hover_and_the_wheel_are_used() {
    let mut c = ctx();
    let mut menu = tools();
    let clicked = point(&mut menu, &mut c, click(KEY, 2));
    assert_eq!(clicked, Handled::Event(Chosen(2)));
    assert_eq!(sounds(&mut c), ["ui_select"]);
    assert_eq!(point(&mut menu, &mut c, hover(KEY, 0)), Handled::Used);
    assert_eq!(point(&mut menu, &mut c, hover(KEY, 0)), Handled::Unused);
    assert_eq!(point(&mut menu, &mut c, click(KEY, 1)), Handled::Used);
    let other = click(WidgetKey(1), 2);
    assert_eq!(point(&mut menu, &mut c, other), Handled::Unused);
    // A notch of the wheel over a menu that scrolls.
    let rows = (0..9).map(|i| MenuItem::new(i.to_string())).collect();
    let mut long = Menu::new(rows).keyed(KEY).showing(3, Scroll::KeepInView);
    let mut wheel = hover(KEY, Hit::AREA);
    wheel.wheel = -1;
    assert_eq!(point(&mut long, &mut c, wheel), Handled::Used);
    assert_eq!(long.view().first_shown, 1);
}

#[test]
fn a_question_gives_its_answers_index_and_cancelled() {
    let mut c = ctx();
    let mut ask = question();
    assert_eq!(act(&mut ask, &mut c, CursorRight), Handled::Used);
    let chosen = act(&mut ask, &mut c, Confirm);
    assert_eq!(chosen, Handled::Event(Chosen(1)));
    let cancelled = act(&mut ask, &mut c, Cancel);
    assert_eq!(cancelled, Handled::Event(Cancelled));
    assert_eq!(act(&mut ask, &mut c, Info), Handled::Unused);
    assert_eq!(point(&mut ask, &mut c, hover(KEY, 0)), Handled::Used);
    let clicked = point(&mut ask, &mut c, click(KEY, 2));
    assert_eq!(clicked, Handled::Event(Chosen(2)));
    // A yes/no: yes is Confirm's, and no is Cancel's.
    let mut ask = yes_no();
    assert_eq!(act(&mut ask, &mut c, Confirm), Handled::Event(Chosen(0)));
    assert_eq!(act(&mut ask, &mut c, Cancel), Handled::Event(Cancelled));
    // By clicks too, on its no and outside its box.
    let clicks = [(0, Chosen(0)), (1, Cancelled), (Hit::OUTSIDE, Cancelled)];
    for (item, event) in clicks {
        let clicked = point(&mut ask, &mut c, click(KEY, item));
        assert_eq!(clicked, Handled::Event(event), "{item}");
    }
    assert_eq!(point(&mut ask, &mut c, hover(KEY, 1)), Handled::Used);
    assert_eq!(point(&mut ask, &mut c, hover(KEY, 1)), Handled::Unused);
    // A question Cancel answers nothing on leaves it to the screen.
    let mut ask = Ask::new("options.question.keep", [('k', "options.leave.keep")]);
    assert_eq!(act(&mut ask, &mut c, Cancel), Handled::Unused);
}

#[test]
fn a_name_is_spelled_by_actions_and_clicks() {
    let mut c = ctx();
    let mut entry = name_entry("");
    assert_eq!(act(&mut entry, &mut c, Confirm), Handled::Event(Changed));
    let clicked = point(&mut entry, &mut c, click(KEY, grid_item(0, 1)));
    assert_eq!(clicked, Handled::Event(Changed));
    assert_eq!(entry.widget.name().chars().count(), 2);
    let hovered = point(&mut entry, &mut c, hover(KEY, grid_item(1, 1)));
    assert_eq!(hovered, Handled::Used);
    // A click on its box, or on another widget's cell, is not its.
    let beside = point(&mut entry, &mut c, click(KEY, Hit::AREA));
    assert_eq!(beside, Handled::Unused);
    let other = WidgetKey(KEY.0 + 1);
    let elsewhere = point(&mut entry, &mut c, click(other, grid_item(0, 1)));
    assert_eq!(elsewhere, Handled::Unused);
    assert_eq!(act(&mut entry, &mut c, Info), Handled::Unused);
    assert_eq!(act(&mut entry, &mut c, Cancel), Handled::Event(Changed));
    // Done is the last cell of the last row.
    let last = entry.view(&c).rows.len() - 1;
    let done = grid_item(last, entry.view(&c).rows[last].len() - 1);
    let finished = point(&mut entry, &mut c, click(KEY, done));
    assert_eq!(finished, Handled::Event(Done));
    act(&mut entry, &mut c, Cancel);
    // On an empty name: Done is refused, and Cancel closes.
    assert_eq!(point(&mut entry, &mut c, click(KEY, done)), Handled::Used);
    let cancelled = act(&mut entry, &mut c, Cancel);
    assert_eq!(cancelled, Handled::Event(Cancelled));
}

#[test]
fn a_name_box_takes_what_is_typed_and_keeps_every_action() {
    let mut c = ctx();
    let mut typed = name_box("");
    let input = pressed(&[CursorUp]).with_typing(vec![], vec!['a', 'b']);
    assert_eq!(typed.update(&mut c, &input), Handled::Event(Changed));
    assert_eq!(typed.widget.name(), "ab");
    assert_eq!(act(&mut typed, &mut c, Confirm), Handled::Used);
    assert_eq!(typed.update(&mut c, &pressed(&[])), Handled::Unused);
    // A letter it refuses and a key it has no use for are its too.
    let refused = pressed(&[]).with_typing(vec![], vec!['\n']);
    assert_eq!(typed.update(&mut c, &refused), Handled::Used);
    let idle = pressed(&[]).with_typing(vec![Chord::plain(Key::Up)], vec![]);
    assert_eq!(typed.update(&mut c, &idle), Handled::Used);
    assert_eq!(typed.widget.name(), "ab");
    let enter = pressed(&[Confirm]).with_typing(vec![Chord::plain(Key::Enter)], vec![]);
    assert_eq!(typed.update(&mut c, &enter), Handled::Event(Done));
}

#[test]
fn a_text_field_takes_the_keys_it_has_a_use_for_and_gives_up_and_down_away() {
    let mut c = ctx();
    let mut field = text_field("");
    // A letter bound to an action is a letter, and the action goes nowhere.
    let input = pressed(&[CursorUp]).with_typing(vec![Chord::plain(Key::K)], vec!['k']);
    assert_eq!(field.update(&mut c, &input), Handled::Event(Changed));
    assert_eq!(field.text(), "k");
    let key =
        |key, actions: &[Action]| pressed(actions).with_typing(vec![Chord::plain(key)], vec![]);
    for (input, handled) in [
        (key(Key::Left, &[CursorLeft]), Handled::Used),
        (key(Key::Delete, &[Cancel]), Handled::Event(Changed)),
        (key(Key::Backspace, &[Cancel]), Handled::Used),
        (key(Key::Down, &[CursorDown]), Handled::Unused),
        (pressed(&[CursorLeft]), Handled::Used),
        (pressed(&[Confirm]), Handled::Unused),
        (pressed(&[]).with_typing(vec![], vec!['\n']), Handled::Used),
        (key(Key::Escape, &[]), Handled::Event(Cancelled)),
        (key(Key::Enter, &[Confirm]), Handled::Event(Done)),
    ] {
        assert_eq!(field.update(&mut c, &input), handled, "{input:?}");
    }
    assert_eq!(Widget::<Toy>::keeps(&field), [Dir::Left, Dir::Right]);
    let mut digits = text_field("").end_only();
    assert_eq!(Widget::<Toy>::keeps(&digits), []);
    assert_eq!(act(&mut digits, &mut c, CursorLeft), Handled::Unused);
}

#[test]
fn a_text_field_is_a_row_of_its_most_cells_and_its_caret() {
    let c = ctx();
    let field = text_field("Anabelle");
    assert_eq!(field.measure(&c, ROOM), Size { w: 9, h: 1 });
    same_as(&field, (2, 3), |buf, rect| {
        text_field::glyph::paint(&c.palette, buf, rect, &field.view(&c, 9));
    });
    // In less room it takes what there is, and scrolls in it.
    let size = field.measure(&c, Size { w: 5, h: 1 });
    assert_eq!(size, Size { w: 5, h: 1 });
    let mut buf = frame(&c);
    field.paint(&PaintCtx::new(&c, Rect::new(0, 0, 5, 1)), &mut buf);
    assert!(buf.row_text(0).starts_with("elle_x"), "{}", buf.row_text(0));
}

#[test]
fn an_open_popup_uses_everything_and_closes_on_an_answer() {
    let mut c = ctx();
    let mut popup = open_popup();
    for action in [CursorLeft, Info, CursorDown] {
        assert_eq!(act(&mut popup, &mut c, action), Handled::Used, "{action:?}");
    }
    let still = PointerInput::at(1, 1);
    assert_eq!(point(&mut popup, &mut c, still), Handled::Used);
    let chosen = act(&mut popup, &mut c, Confirm);
    assert_eq!(
        (chosen, popup.is_open()),
        (Handled::Event(Chosen(2)), false)
    );
    let mut popup = open_popup();
    sounds(&mut c);
    let outside = point(&mut popup, &mut c, click(KEY, PopupMenu::<u8>::OUTSIDE));
    assert_eq!(
        (outside, popup.is_open()),
        (Handled::Event(Cancelled), false)
    );
    assert_eq!(sounds(&mut c), ["ui_cancel"]);
}

#[test]
fn a_direction_a_widget_keeps_is_never_given_away() {
    let keys = [
        (Dir::Up, CursorUp),
        (Dir::Down, CursorDown),
        (Dir::Left, CursorLeft),
        (Dir::Right, CursorRight),
    ];
    for mut widget in all() {
        for (dir, action) in keys {
            let kept = widget.keeps().contains(&dir);
            let handled = act(widget.as_mut(), &mut ctx(), action);
            let kind = widget.kind();
            assert_eq!(handled != Handled::Unused, kept, "{kind}: {dir:?}");
        }
    }
}

#[test]
fn every_widget_records_its_hits_in_its_rectangle_under_its_key() {
    let c = ctx();
    for widget in all() {
        let (rect, buf) = painted(widget.as_ref(), &c, (0, 1));
        let kind = widget.kind();
        if matches!(kind, "name_box" | "text_field") {
            assert_eq!(buf.hits(), [], "a typing box takes no pointer");
            continue;
        }
        let middle = ((rect.x + rect.w / 2) * 8, (rect.y + 1) * 16);
        let hit = buf.hit_at(middle.0, middle.1).unwrap();
        assert_eq!(hit.widget, widget.key(), "{kind}");
        assert_eq!(widget.key(), KEY, "{kind}");
        for hit in buf.hits() {
            assert_eq!(hit.widget, KEY, "{kind}");
            // The pop-up places itself, and it and the how-many question take
            // the clicks outside them.
            let px = Rect::new(rect.x * 8, rect.y * 16, rect.w * 8, rect.h * 16);
            let inside = hit.rect.intersect(&px) == Some(hit.rect);
            let outside = matches!(kind, "popup_menu" | "count");
            assert!(inside || outside, "{kind}: {hit:?}");
        }
    }
}

#[test]
fn a_frame_takes_the_pointer_first_and_stops_at_a_choice() {
    let mut c = ctx();
    let mut menu = tools();
    // The click chooses, so the Down and the Cancel never reach the menu.
    let input = pressed(&[CursorDown, Cancel]).with_pointer(Some(click(KEY, 0)));
    assert_eq!(menu.update(&mut c, &input), Handled::Event(Chosen(0)));
    assert_eq!(menu.focus(), 0);
    // With no choice by the pointer, each action in turn, to the first event.
    let input =
        pressed(&[CursorDown, Confirm, CursorDown]).with_pointer(Some(PointerInput::at(1, 1)));
    assert_eq!(menu.update(&mut c, &input), Handled::Event(Chosen(2)));
    assert_eq!(menu.focus(), 2);
    let moved = menu.update(&mut c, &pressed(&[CursorDown, CursorLeft]));
    assert_eq!(moved, Handled::Used);
}

#[test]
fn a_frame_goes_on_after_a_change() {
    let mut c = ctx();
    let mut entry = name_entry("");
    let input = pressed(&[Confirm, Confirm, CursorRight]);
    assert_eq!(entry.update(&mut c, &input), Handled::Event(Changed));
    assert_eq!(entry.widget.name().chars().count(), 2);
    assert_eq!(entry.widget.focus(), (0, 1));
}

#[test]
fn an_answer_joined_to_the_next_says_the_more_of_the_two() {
    use Handled::{Event, Unused, Used};
    let cases = [
        (Unused, Unused, Unused),
        (Unused, Used, Used),
        (Used, Unused, Used),
        (Used, Event(Changed), Event(Changed)),
        (Event(Changed), Used, Event(Changed)),
        (Event(Changed), Unused, Event(Changed)),
        (Event(Changed), Event(Done), Event(Done)),
        (Event(Chosen(1)), Event(Chosen(2)), Event(Chosen(1))),
        (Event(Cancelled), Used, Event(Cancelled)),
    ];
    for (first, second, joined) in cases {
        assert_eq!(first.then(|| second), joined, "{first:?}, {second:?}");
    }
    assert_eq!(Event(Done).event(), Some(Done));
    assert_eq!((Used.event(), Unused.event()), (None, None));
}

/// The arguments of the test kind.
#[derive(serde::Deserialize)]
struct Rows {
    rows: Vec<String>,
}

fn build_rows(args: &WidgetArgs) -> Result<Box<dyn Widget<Toy>>, String> {
    let Rows { rows } = args.read()?;
    if rows.is_empty() {
        return Err("a list needs a row".to_owned());
    }
    let items = rows.into_iter().map(MenuItem::new).collect();
    Ok(Box::new(Menu::new(items)))
}

#[test]
fn a_files_type_holds_a_widgets_arguments() {
    #[derive(serde::Deserialize)]
    struct Node {
        args: WidgetArgs,
    }
    let node: Node = ron::from_str(r#"(args: (rows: ["Turnip"]))"#).unwrap();
    let alone = WidgetArgs::from_ron(r#"(rows: ["Turnip"])"#);
    assert_eq!(alone.as_ref(), Ok(&node.args));
    assert_eq!(node.args.read::<Rows>().unwrap().rows, ["Turnip"]);
    assert!(WidgetArgs::from_ron("(rows: [").is_err());
}

#[test]
fn a_games_kinds_build_from_their_arguments_or_say_why_not() {
    let args = |text: &str| WidgetArgs::from_ron(text).unwrap();
    let mut kinds = WidgetKinds::<Toy>::default();
    kinds.register("rows", build_rows).unwrap();
    kinds.register("list", build_rows).unwrap();
    assert_eq!(kinds.kinds().collect::<Vec<_>>(), ["list", "rows"]);
    assert_eq!(format!("{kinds:?}"), r#"{"list", "rows"}"#);
    let built = kinds.build("rows", &args(r#"(rows: ["Turnip"])"#)).unwrap();
    // "Turnip", a space and a border each side.
    assert_eq!(built.measure(&ctx(), ROOM), Size { w: 10, h: 3 });

    let refused = |kind, text| kinds.build(kind, &args(text)).err().unwrap().to_string();
    assert_eq!(
        refused("ring", "()"),
        "there is no widget kind \"ring\" (the game's are: list, rows)"
    );
    let empty = refused("rows", "(rows: [])");
    assert_eq!(empty, "the widget \"rows\": a list needs a row");
    let wrong = refused("rows", "(rows: 3)");
    assert!(wrong.starts_with("the widget \"rows\": "), "{wrong}");
    let twice = kinds.register("rows", build_rows).unwrap_err();
    assert_eq!(twice, WidgetKindError::Twice("rows"));
    assert_eq!(kinds.kinds().count(), 2);
}

#[test]
fn a_game_with_no_widgets_of_its_own_has_no_kinds() {
    assert!(ctx().game.widget_kinds().is_none());
}

proptest! {
    /// The contract is the menu's own methods: the same focus, the same
    /// events and the same sounds, one action at a time.
    #[test]
    fn a_menu_through_the_contract_is_the_menu(
        enabled in proptest::collection::vec(any::<bool>(), 0..6),
        browse in any::<bool>(),
        rows in 1_usize..4,
        actions in proptest::collection::vec(0_usize..6, 0..20),
    ) {
        let items = (0_u32..).zip(&enabled).map(|(i, &on)| {
            MenuItem::new(i.to_string()).with_value(i).with_enabled(on)
        });
        let mut own = Menu::new(items.collect()).showing(rows, Scroll::KeepInView);
        if browse {
            own = own.browsing_disabled();
        }
        let mut widget = own.clone();
        let (mut a, mut b) = (ctx(), ctx());
        for i in actions {
            let action = [CursorUp, CursorDown, CursorLeft, CursorRight, Confirm, Cancel][i];
            let event = own.handle_with_sound(action, &mut a.audio);
            let told = act(&mut widget, &mut b, action).event();
            let expected = event.map(|e| match e {
                menu::MenuEvent::Chosen(value) => Chosen(value),
                menu::MenuEvent::Cancelled => Cancelled,
            });
            prop_assert_eq!(told, expected);
            prop_assert_eq!(&own, &widget);
            prop_assert_eq!(sounds(&mut a), sounds(&mut b));
        }
    }

    /// A menu that fits is never measured past the room it has, and one
    /// that can't fit says what it needs.
    #[test]
    fn a_menu_that_fits_is_measured_inside_its_room(
        labels in proptest::collection::vec("[a-z]{0,12}", 0..8),
        w in 0_i32..30,
        h in 0_i32..12,
    ) {
        let c = ctx();
        let menu = Menu::new(labels.into_iter().map(MenuItem::new).collect());
        let needs = menu::glyph::size(&c, &menu.view());
        let size = menu.measure(&c, Size { w, h });
        prop_assert_eq!((size.w, size.h), needs);
        if needs.0 <= w && needs.1 <= h {
            prop_assert!(size.w <= w && size.h <= h);
        }
    }
}
