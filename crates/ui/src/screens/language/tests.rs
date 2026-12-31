//! The language list on the toy game, with English, a pack a person made
//! (French) and one a machine made (German).

use super::*;
use crate::ctx::Ctx;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::input::pointer::PointerInput;
use crate::screens::options::{OptionRow, RowValue};
use crate::text::StyledText;
use crate::toy::{Action, DEBUG_LANG, RIGHT_HANDED, Toy, ToyCtx, ctx};
use Action::{Cancel, Confirm, CursorDown};
use shuyi_assets::lang::{Lang, LangPack};

type List = LanguageScreen<Toy>;

fn code(text: &str) -> LangCode {
    LangCode::new(text).unwrap_or_else(|| panic!("{text}"))
}

/// A pack named `name`, made by `by`, saying the machine note as `note`.
fn pack(name: &str, by: &str, note: &str) -> LangPack {
    let text = format!(
        r#"(
            info: (name: "{name}", made_by: {by}),
            ui: {{"language.machine_note": (key: "language.machine_note", source: "(machine translation)", text: "{note}")}},
            data: {{}},
            lines: {{}},
        )"#
    );
    ron::from_str(&text).unwrap_or_else(|e| panic!("{e}"))
}

/// The toy with the packs `packs`, debug tools off.
fn with(packs: Vec<(&str, LangPack)>) -> ToyCtx {
    let toy = Toy::default().with_lang(|english| {
        let packs = packs.into_iter().map(|(c, p)| (code(c), p));
        Lang::new(english, packs.collect())
    });
    let mut c = Ctx::new(toy).unwrap_or_else(|e| panic!("{e:?}"));
    c.debug_tools = false;
    c
}

fn two_packs() -> ToyCtx {
    with(vec![
        ("de", pack("Deutsch", "Machine", "(maschinell)")),
        (
            "fr",
            pack("Français", r#"Human("A. Translator")"#, "(automatique)"),
        ),
    ])
}

const NAMES: [&str; 3] = ["English", "Deutsch (maschinell)", "Français"];

fn shown(c: &ToyCtx, s: &List) -> Vec<String> {
    let view = s.view(c);
    view.menu.items.iter().map(|i| c.label(&i.label)).collect()
}

fn press(s: &mut List, c: &mut ToyCtx, actions: &[Action]) -> Transition<Toy> {
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    s.update(c, &input)
}

fn press_frame(s: &mut List, c: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
    s.update(c, input)
}

/// The screen painted on a 100 × 32 console.
fn painted(s: &List, c: &ToyCtx) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(100, 32);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf
}

#[test]
fn each_language_is_named_in_its_own_words_and_the_machines_marked() {
    let c = two_packs();
    let s = LanguageScreen::new(&c);
    assert_eq!(shown(&c, &s), NAMES);
    assert_eq!(s.focused(), Some(&LangCode::default()));
}

#[test]
fn the_options_row_shows_the_same_names() {
    let c = two_packs();
    let RowValue::Names { values, .. } = OptionRow::<Toy>::language().value else {
        panic!("a row of names");
    };
    assert_eq!(values(&c), NAMES);
}

#[test]
fn it_opens_on_the_language_in_use_saves_the_pick_and_pops() {
    let mut c = two_packs();
    c.lang = code("de");
    let mut s = LanguageScreen::new(&c);
    assert_eq!(s.focused(), Some(&code("de")));
    let t = press(&mut s, &mut c, &[Cancel]);
    assert!(matches!(t, Transition::None), "{t:?}");
    let t = press(&mut s, &mut c, &[CursorDown, Confirm]);
    assert!(matches!(t, Transition::Pop), "{t:?}");
    assert_eq!(c.settings().language, Some(code("fr")));
    assert_eq!(c.lang, code("fr"));
}

#[test]
fn without_a_note_in_the_games_text_the_name_is_alone() {
    let toy = Toy::default().with_lang(|mut english| {
        english.remove(MACHINE_NOTE);
        let pack = pack("Deutsch", "Machine", "(maschinell)");
        Lang::new(english, [(code("de"), pack)].into())
    });
    let c = Ctx::new(toy).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(names(&c), ["English", "Deutsch"]);
}

#[test]
fn the_help_line_and_a_games_painter() {
    fn helped(c: &ToyCtx, view: &QuestionView, buf: &mut GlyphBuffer) {
        let text = c.palette.engine(EngineColor::Text);
        let help = view
            .help
            .as_ref()
            .map_or_else(String::new, StyledText::plain);
        buf.print(0, 0, &help, text, text);
    }
    let c = two_packs();
    let s = LanguageScreen::new(&c);
    assert_eq!(s.view(&c).help, None);
    let s = s.with_help("log.help");
    let help = c.text_styled("log.help", &[]);
    assert_eq!(s.view(&c).help.as_ref(), Some(&help));
    let text = painted(&s, &c).to_snapshot(&c.palette);
    assert!(text.contains("back"), "{text}");
    let buf = painted(&s.painted_by(helped), &c);
    let first = buf.get(0, 0).map(|cell| cell.glyph);
    assert_eq!(first, help.plain().chars().next());
}

#[test]
fn it_asks_only_with_a_pack_to_pick_and_no_language_saved() {
    let mut c = two_packs();
    assert!(asks(&c));
    let mut s = LanguageScreen::new(&c);
    press(&mut s, &mut c, &[Confirm]);
    assert!(!asks(&c));
    assert!(!asks(&with(Vec::new())));
    let mut debug = with(vec![(DEBUG_LANG, pack("Debug", "Machine", "(dbg)"))]);
    debug.debug_tools = true;
    assert!(!asks(&debug));
    // The toy as it ships has the debug language alone.
    assert!(!asks(&ctx()));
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
    let c = two_packs();
    let s = LanguageScreen::new(&c).with_help("log.help");
    assert_eq!(s.name(), "language");
    let actions = s.actions().unwrap_or_default();
    for action in [Action::CursorUp, CursorDown, Confirm, Cancel] {
        assert!(actions.contains(&action), "{actions:?}");
    }
    let found = s.as_any().and_then(|any| any.downcast_ref::<List>());
    assert!(found.is_some());
    let debug = format!("{s:?}");
    assert!(
        debug.contains("LanguageScreen") && debug.contains("log.help"),
        "{debug}"
    );
}

#[test]
fn a_click_on_a_language_saves_it_and_pops() {
    let mut c = two_packs();
    let mut s = LanguageScreen::new(&c);
    let buf = painted(&s, &c);
    let t = press_frame(&mut s, &mut c, &click(&buf, 2));
    assert!(matches!(t, Transition::Pop), "{t:?}");
    assert_eq!(c.settings().language, Some(code("fr")));
}

#[test]
fn a_copy_of_the_screen_keeps_its_help_and_focus() {
    let mut c = two_packs();
    c.lang = code("fr");
    let s = LanguageScreen::new(&c).with_help("log.help");
    let copy = s.clone();
    assert_eq!(copy.view(&c), s.view(&c));
    assert_eq!(painted(&copy, &c), painted(&s, &c));
}

#[test]
fn language_screen_snapshot() {
    let mut c = two_packs();
    c.use_layout(RIGHT_HANDED);
    let s = LanguageScreen::new(&c).with_help("log.help");
    insta::assert_snapshot!(painted(&s, &c).to_snapshot(&c.palette));
}
