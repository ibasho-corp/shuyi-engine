//! The question screen on the toy game.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::input::pointer::PointerInput;
use crate::toy::{Action, Toy, ToyCtx, ctx};
use Action::{Cancel, Confirm, CursorDown};

type Question = QuestionScreen<Toy, bool>;

/// A yes/no on two of the toy's texts.
fn question() -> Question {
    QuestionScreen::new(
        "pause.title",
        [(true, "profile.answer.yes"), (false, "profile.answer.no")],
    )
}

fn press(s: &mut Question, c: &mut ToyCtx, actions: &[Action]) -> Transition<Toy> {
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    s.update(c, &input)
}

/// What `transition` popped with.
fn answer(transition: Transition<Toy>) -> Option<bool> {
    match transition {
        Transition::PopWith(result) => result.take(),
        _ => None,
    }
}

/// The screen painted on a 100 × 32 console.
fn painted(s: &Question, c: &ToyCtx) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(100, 32);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf
}

#[test]
fn confirm_pops_with_the_answer_in_focus() {
    let mut c = ctx();
    let mut s = question();
    assert_eq!(s.focused(), Some(&true));
    let t = press(&mut s, &mut c, &[CursorDown, Confirm]);
    assert_eq!(answer(t), Some(false));
    let t = press(&mut question(), &mut c, &[Confirm]);
    assert_eq!(answer(t), Some(true));
}

#[test]
fn cancel_pops_with_nothing_unless_it_is_turned_off() {
    let mut c = ctx();
    let t = press(&mut question(), &mut c, &[Cancel]);
    assert!(matches!(t, Transition::Pop), "{t:?}");
    let mut s = question().without_cancel();
    let t = press(&mut s, &mut c, &[Cancel]);
    assert!(matches!(t, Transition::None), "{t:?}");
}

#[test]
fn it_opens_focused_where_asked() {
    assert_eq!(question().focused_on(&false).focused(), Some(&false));
    let s = QuestionScreen::<Toy, u8>::new("pause.title", [(1, "profile.answer.yes")]);
    assert_eq!(s.focused_on(&9).focused(), Some(&1));
}

#[test]
fn the_view_has_the_help_line_only_when_given() {
    let c = ctx();
    assert_eq!(question().view(&c).help, None);
    let view = question().with_help("log.help").view(&c);
    assert_eq!(view.title, "Paused");
    assert_eq!(view.help, Some(c.text_styled("log.help", &[])));
}

#[test]
fn a_game_paints_the_view_its_own_way() {
    fn titled(c: &ToyCtx, view: &QuestionView, buf: &mut GlyphBuffer) {
        let text = c.palette.engine(EngineColor::Text);
        buf.print(0, 0, &view.title, text, text);
    }
    let buf = painted(&question().painted_by(titled), &ctx());
    assert_eq!(buf.get(0, 0).map(|c| c.glyph), Some('P'));
}

#[test]
fn a_list_too_long_for_the_screen_scrolls() {
    let c = ctx();
    let answers = (0..40).map(|i| (i, "profile.answer.yes"));
    let s = QuestionScreen::<Toy, i32>::new("pause.title", answers).with_help("log.help");
    let black = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(100, 32);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
    s.draw(&c, &mut buf);
    let text = buf.to_snapshot(&c.palette);
    assert!(text.contains('▼'), "{text}");
    // All but the title and help rows, their gaps and the border.
    let rows = text.lines().filter(|line| line.contains("│ Yes")).count();
    assert_eq!(rows, 26, "{text}");
    assert!(text.contains("Paused") && text.contains("back"), "{text}");
}

/// A frame of a click on the menu's row `item` as `buf` shows it.
fn click(buf: &GlyphBuffer, item: u32) -> FrameInput<Action> {
    let (cw, ch) = ConsoleSpec::text(100, 32).cell_px();
    let cells = (0..32).flat_map(|y| (0..100).map(move |x| (x * cw + cw / 2, y * ch + ch / 2)));
    let found = cells
        .filter_map(|(x, y)| Some((x, y, buf.hit_at(x, y)?)))
        .find(|(_, _, hit)| hit.item() == Some(item));
    let (x, y, hit) = found.unwrap_or_else(|| panic!("no row {item}"));
    let mut pointer = PointerInput::at(x, y);
    pointer.over = Some(hit);
    pointer.clicked = Some(hit);
    pointer.released = true;
    FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(pointer))
}

/// What the engine and a test's tools know the screen by.
#[test]
fn the_screen_is_named_and_declares_its_menus_actions() {
    let s = question().with_help("log.help");
    assert_eq!(s.name(), "question");
    let actions = s.actions().unwrap_or_default();
    for action in [Action::CursorUp, CursorDown, Confirm, Cancel] {
        assert!(actions.contains(&action), "{actions:?}");
    }
    let found = s.as_any().and_then(|any| any.downcast_ref::<Question>());
    assert!(found.is_some());
    let debug = format!("{s:?}");
    assert!(
        debug.contains("pause.title") && debug.contains("log.help"),
        "{debug}"
    );
}

#[test]
fn a_click_on_an_answer_pops_with_it() {
    let mut c = ctx();
    let mut s = question();
    let buf = painted(&s, &c);
    let t = s.update(&mut c, &click(&buf, 1));
    assert_eq!(answer(t), Some(false));
}

#[test]
fn a_copy_of_the_screen_keeps_its_help_focus_and_painter() {
    let c = ctx();
    let s = question().with_help("log.help").focused_on(&false);
    let copy = s.clone();
    assert_eq!(copy.view(&c), s.view(&c));
    assert_eq!(painted(&copy, &c), painted(&s, &c));
}

#[test]
fn without_a_help_line_the_bottom_row_is_blank() {
    let c = ctx();
    let buf = painted(&question(), &c);
    let bottom = (0..100)
        .filter_map(|x| buf.get(x, 31))
        .map(|cell| cell.glyph);
    assert_eq!(bottom.collect::<String>().trim(), "");
}

#[test]
fn question_screen_snapshot() {
    let c = ctx();
    let s = question().with_help("log.help");
    insta::assert_snapshot!(painted(&s, &c).to_snapshot(&c.palette));
}
