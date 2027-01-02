//! The save slots screen on the toy game: its rows in both modes, loading
//! and saving, the questions, damaged and foreign saves, more slots than
//! fit, the pointer alone and the text a game gives.

use super::*;
use crate::frame::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, Rect};
use crate::profiles::ProfileId;
use crate::screen::ScreenResult;
use crate::storage::FaultyStorage;
use crate::toy::{Action, Toy, ToyCtx, ctx};
use serde::Deserialize;
use shuyi_assets::lang::Lang;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Run {
    version: u32,
    gold: u32,
}

impl SaveFormat for Run {
    const NAME: &'static str = "Run";
    const VERSION: u32 = 1;
}

type Slots = SaveSlotsScreen<Toy, Run>;

const ONE: Slot = Slot::Numbered(1);
/// 2026-12-31, at noon.
const NOON: WallTime = WallTime(1_798_718_400_000);
const PC: ConsoleSpec = ConsoleSpec::text(60, 16);

fn run(gold: u32) -> Run {
    Run { version: 1, gold }
}

fn header() -> SlotHeader {
    SlotHeader::new(LogLine::new("menu.title"), 60 * 60 * 125)
}

fn saving(count: u8) -> Slots {
    Slots::save(count, run(9), header())
}

fn kept(c: &mut ToyCtx) -> SaveSlots<'_, Run> {
    SaveSlots::of(&mut c.storage, 3)
}

/// A context with `Run { gold: 1 }` in slot 1.
fn one_saved() -> ToyCtx {
    let mut c = ctx();
    let header = header().with_saved_at(Some(NOON));
    kept(&mut c).write(ONE, &run(1), header).unwrap();
    c
}

fn press(s: &mut Slots, c: &mut ToyCtx, actions: &[Action]) -> Transition<Toy> {
    let mut frame = |actions| s.update(c, &FrameInput::new(actions, 0.0, vec![]));
    // No actions: one frame still, which lists the slots.
    let mut last = frame(vec![]);
    for &action in actions {
        last = frame(vec![action]);
    }
    last
}

fn popped<T: 'static>(t: Transition<Toy>) -> T {
    match t {
        Transition::PopWith(result) => ScreenResult::take(result).unwrap(),
        t => panic!("{t:?}"),
    }
}

const UP: Action = Action::CursorUp;
const DOWN: Action = Action::CursorDown;
const OK: Action = Action::Confirm;
const BACK: Action = Action::Cancel;

/// The question open, and the answer in focus.
fn question(s: &Slots, c: &ToyCtx) -> (String, Option<SlotAnswer>) {
    let view = s.view(c).question.unwrap_or_else(|| panic!("no question"));
    let focused = view.focused();
    (view.text, focused)
}

fn rows(s: &Slots, c: &ToyCtx) -> Vec<(String, String)> {
    let view = s.view(c);
    let rows = view.rows.into_iter();
    rows.map(|r| (r.slot_name, r.label)).collect()
}

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    let rows = rows.iter();
    rows.map(|&(a, b)| (a.to_owned(), b.to_owned())).collect()
}

#[test]
fn load_mode_shows_the_autosave_and_every_slot() {
    let mut c = one_saved();
    let mut s = Slots::load(2);
    press(&mut s, &mut c, &[DOWN]);
    let view = s.view(&c);
    assert_eq!(view.title, "Load game");
    let title = c.text("menu.title").to_owned();
    let expected = pairs(&[
        ("Autosave", "Empty"),
        ("Slot 1", &title),
        ("Slot 2", "Empty"),
        ("Back", ""),
    ]);
    assert_eq!(rows(&s, &c), expected);
    let one = &view.rows[1];
    assert_eq!(
        (one.slot, one.focused, one.enabled),
        (Some(ONE), true, true)
    );
    assert_eq!((&*one.played, &*one.saved), ("2:05", "2026-12-31"));
    assert!(!view.rows[0].enabled && view.rows[3].slot.is_none());
    assert_eq!(view.help.plain(), "f choose · d back");
}

#[test]
fn save_mode_has_no_autosave_row() {
    let mut c = ctx();
    let mut s = saving(2);
    press(&mut s, &mut c, &[]);
    press(&mut s, &mut c, &[UP]);
    let expected = pairs(&[("Slot 1", "Empty"), ("Slot 2", "Empty"), ("Back", "")]);
    assert_eq!(rows(&s, &c), expected);
    assert_eq!(s.view(&c).title, "Save game");
    assert!(s.view(&c).rows[2].focused, "the focus goes round");
}

#[test]
fn a_saved_slot_loads_and_an_empty_one_does_nothing() {
    let mut c = one_saved();
    let mut s = Slots::load(2);
    let t = press(&mut s, &mut c, &[OK]);
    assert!(matches!(t, Transition::None));
    assert!(s.view(&c).question.is_none(), "the autosave is empty");
    press(&mut s, &mut c, &[DOWN, OK]);
    let asked = ("Slot 1".to_owned(), Some(SlotAnswer::Load));
    assert_eq!(question(&s, &c), asked);
    let loaded: SlotLoaded<Run> = popped(press(&mut s, &mut c, &[OK]));
    assert_eq!(loaded, SlotLoaded::new(ONE, run(1)));
    let mut s = Slots::load(2);
    assert!(matches!(press(&mut s, &mut c, &[BACK]), Transition::Pop));
}

#[test]
fn an_empty_slot_saves_at_once_with_the_time_of_the_platform() {
    let mut c = ctx();
    c.set_wall_time(Some(NOON));
    let mut s = saving(2);
    let saved: SlotSaved = popped(press(&mut s, &mut c, &[OK]));
    assert_eq!(saved, SlotSaved::new(ONE));
    let read = kept(&mut c).read(ONE);
    assert_eq!(read.save, Kept::Save(run(9)));
    assert_eq!(read.header.unwrap().saved_at, Some(NOON));
}

#[test]
fn overwriting_and_deleting_ask_first() {
    let mut c = one_saved();
    let mut s = saving(2);
    press(&mut s, &mut c, &[OK]);
    let asked = ("Overwrite Slot 1?".to_owned(), Some(SlotAnswer::Back));
    assert_eq!(question(&s, &c), asked);
    press(&mut s, &mut c, &[OK]);
    assert_eq!(kept(&mut c).read(ONE).save, Kept::Save(run(1)));
    press(&mut s, &mut c, &[OK, BACK]);
    assert!(s.view(&c).question.is_none());

    // Overwrite, Delete, Back: up from Back is Delete.
    press(&mut s, &mut c, &[OK, UP, OK]);
    let asked = ("Delete Slot 1?".to_owned(), Some(SlotAnswer::No));
    assert_eq!(question(&s, &c), asked);
    press(&mut s, &mut c, &[OK]);
    assert_eq!(kept(&mut c).read(ONE).save, Kept::Save(run(1)));
    press(&mut s, &mut c, &[OK, UP, OK, UP, OK]);
    assert_eq!(kept(&mut c).read(ONE).save, Kept::Nothing);
    assert_eq!(rows(&s, &c)[0].1, "Empty");

    let mut c = one_saved();
    let mut s = saving(2);
    let saved: SlotSaved = popped(press(&mut s, &mut c, &[OK, DOWN, OK]));
    assert_eq!(saved.slot, ONE);
    assert_eq!(kept(&mut c).read(ONE).save, Kept::Save(run(9)));
}

/// A context whose slot 1 holds `text` over what was there, with `header`
/// for its header if given.
fn broken(text: &str, header: Option<&str>) -> ToyCtx {
    let mut c = one_saved();
    let store = c.storage.computer_mut();
    let key = ProfileId::FIRST.key("save-1");
    store.write(&key, "").unwrap();
    store.write(&key, text).unwrap();
    if let Some(header) = header {
        store.write(&format!("{key}-header"), header).unwrap();
    }
    c
}

#[test]
fn a_damaged_save_says_so_and_is_written_over_only_after_a_yes() {
    let mut c = broken("(ver", None);
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[DOWN, OK, OK]);
    assert_eq!(s.view(&c).message.as_deref(), Some("This slot is damaged."));

    let mut s = saving(1);
    press(&mut s, &mut c, &[OK]);
    assert_eq!(question(&s, &c).0, "Slot 1 is damaged. Overwrite it?");
    press(&mut s, &mut c, &[OK]);
    assert!(matches!(kept(&mut c).read(ONE).save, Kept::Damaged(_)));
    let _: SlotSaved = popped(press(&mut s, &mut c, &[OK, DOWN, OK]));
    assert_eq!(kept(&mut c).read(ONE).save, Kept::Save(run(9)));
}

#[test]
fn a_save_with_a_good_copy_offers_it() {
    let mut c = one_saved();
    kept(&mut c).write(ONE, &run(2), header()).unwrap();
    let key = ProfileId::FIRST.key("save-1");
    c.storage.computer_mut().write(&key, "(ver").unwrap();
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[DOWN, OK, OK]);
    let asked = "Slot 1 is damaged. Load the copy from before?";
    assert_eq!(question(&s, &c), (asked.to_owned(), Some(SlotAnswer::Yes)));
    press(&mut s, &mut c, &[DOWN, OK]);
    assert!(s.view(&c).question.is_none());
    let loaded: SlotLoaded<Run> = popped(press(&mut s, &mut c, &[OK, OK, OK]));
    assert_eq!(loaded.save, run(2), "the copy before the damage");
}

#[test]
fn a_damaged_header_still_loads_and_another_versions_save_does_not() {
    let mut c = broken("(version:1,gold:4)", Some("?"));
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[DOWN]);
    assert_eq!(rows(&s, &c)[1].1, "Damaged");
    let loaded: SlotLoaded<Run> = popped(press(&mut s, &mut c, &[OK, OK]));
    assert_eq!(loaded.save, run(4));

    let header = "(version:7,label:(key:\"x\",args:[],color:None),\
                  played_steps:0,saved_at:None,written:3,save:0)";
    let mut c = broken("(version:7)", Some(header));
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[DOWN]);
    assert_eq!(rows(&s, &c)[1].1, "Made by another version");
    press(&mut s, &mut c, &[OK]);
    let asked = "Slot 1 was made by another version of the game.";
    assert_eq!(question(&s, &c), (asked.to_owned(), Some(SlotAnswer::Back)));
    let answers = s.view(&c).question.unwrap().answers;
    assert!(answers.iter().all(|a| a.answer != SlotAnswer::Load));
    press(&mut s, &mut c, &[OK]);
    let mut s = saving(1);
    press(&mut s, &mut c, &[OK]);
    let asked = "Slot 1 was made by another version. Overwrite it?";
    assert_eq!(question(&s, &c).0, asked);
}

#[test]
fn a_write_delete_or_read_that_fails_is_said() {
    let storage = FaultyStorage::new();
    let failing = |storage: FaultyStorage| {
        let mut c = ctx();
        c.storage = crate::profiles::ProfileStore::new(Box::new(storage), ProfileId::FIRST);
        c
    };
    let message = |s: &Slots, c: &ToyCtx| s.view(c).message.unwrap_or_default();
    let mut c = failing(storage.clone().failing_writes());
    let mut s = saving(1);
    press(&mut s, &mut c, &[OK]);
    assert_eq!(message(&s, &c), "The game couldn't be saved.");

    kept(&mut failing(storage.clone()))
        .write(ONE, &run(1), header())
        .unwrap();
    let mut c = failing(storage.clone().failing_deletes());
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[DOWN, OK, DOWN, OK, UP, OK]);
    assert_eq!(message(&s, &c), "The slot couldn't be deleted.");

    let mut c = failing(storage.clone().failing_reads());
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[DOWN, OK, OK]);
    assert_eq!(message(&s, &c), "The saves couldn't be read.");
    let mut s = saving(1);
    press(&mut s, &mut c, &[OK]);
    assert_eq!(message(&s, &c), "The saves couldn't be read.");

    let mut c = failing(storage.clone().failing_lists());
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[]);
    press(&mut s, &mut c, &[UP]);
    assert_eq!(rows(&s, &c), pairs(&[("Back", "")]));
}

#[test]
fn a_label_the_games_text_lost_shows_nothing_and_its_values_fill_it() {
    let c = ctx();
    assert_eq!(label_text(&c, &LogLine::new("gone.key")), "");
    let line = LogLine::new("menu.title")
        .with_arg("n", 3)
        .with_arg("who", "Mei")
        .with_key("what", "menu.title")
        .with_key("lost", "gone.key");
    assert_eq!(label_text(&c, &line), c.text("menu.title"));
    assert_eq!(played_text(0, 60), "");
    assert_eq!(played_text(3 * 3600 * 30 + 90 * 30, 30), "3:01");
    assert_eq!(date_text(WallTime(0)), "1970-01-01");
    assert_eq!(date_text(WallTime(951_782_400_000)), "2000-02-29");
}

/// The built-in English parses and has a text for every key the screen's
/// code names.
#[test]
fn every_key_of_the_screen_has_english() {
    let english = english();
    let code = include_str!("../save_slots.rs");
    let keys = code.split('"').filter(|part| part.starts_with("slots."));
    let keys: Vec<&str> = keys.filter(|k| !k.contains('*')).collect();
    assert!(keys.len() > 20, "{keys:?}");
    for key in keys {
        assert!(english.contains_key(key), "{key}");
    }
}

#[test]
fn a_games_own_text_replaces_the_english() {
    let toy = Toy::default().with_lang(|mut english| {
        english.insert("slots.title.load".into(), "Files".into());
        english.insert("slots.slot".into(), "File {n}".into());
        Lang::new(english, [].into())
    });
    let mut c = Ctx::new(toy).unwrap();
    c.use_layout(crate::toy::RIGHT_HANDED);
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[]);
    assert_eq!(s.view(&c).title, "Files");
    assert_eq!(rows(&s, &c)[1].0, "File 1");
}

fn painted(s: &Slots, c: &ToyCtx) -> GlyphBuffer {
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf
}

/// The first cell of the hit area of `widget`'s `item` as painted.
fn cell_of(buf: &GlyphBuffer, widget: WidgetKey, item: u32) -> (i32, i32) {
    let (cw, ch) = PC.cell_px();
    let hit = buf
        .hits()
        .iter()
        .find(|h| h.widget == widget && h.item == item);
    let area: Rect = hit.unwrap_or_else(|| panic!("no hit {item}")).rect;
    (area.x / cw, area.y / ch)
}

/// The pointer clicks `widget`'s `item` on `s` as painted, or (`click`
/// off) moves over it.
fn point(
    s: &mut Slots,
    c: &mut ToyCtx,
    (widget, item): (WidgetKey, u32),
    click: bool,
) -> Transition<Toy> {
    let buf = painted(s, c);
    let (x, y) = cell_of(&buf, widget, item);
    let (cw, ch) = PC.cell_px();
    let (px, py) = (x * cw + cw / 2, y * ch + ch / 2);
    let mut pointer = PointerInput::at(px, py);
    pointer.over = buf.hit_at(px, py);
    if click {
        pointer.released = true;
        pointer.clicked = pointer.over;
    } else {
        pointer.moved = true;
    }
    let input = FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(pointer));
    s.update(c, &input)
}

#[test]
fn the_pointer_alone_loads_deletes_and_leaves() {
    let mut c = one_saved();
    let mut s = Slots::load(2);
    press(&mut s, &mut c, &[]);
    point(&mut s, &mut c, (ROWS_WIDGET, 1), false);
    assert!(s.view(&c).rows[1].focused);
    point(&mut s, &mut c, (ROWS_WIDGET, 1), true);
    point(&mut s, &mut c, (QUESTION_WIDGET, 2), true);
    assert!(s.view(&c).question.is_none());
    point(&mut s, &mut c, (ROWS_WIDGET, 1), true);
    let loaded: SlotLoaded<Run> = popped(point(&mut s, &mut c, (QUESTION_WIDGET, 0), true));
    assert_eq!(loaded.save, run(1));

    let mut s = Slots::load(2);
    press(&mut s, &mut c, &[]);
    point(&mut s, &mut c, (ROWS_WIDGET, 1), true);
    point(&mut s, &mut c, (QUESTION_WIDGET, 1), true);
    point(&mut s, &mut c, (QUESTION_WIDGET, 0), true);
    assert_eq!(kept(&mut c).read(ONE).save, Kept::Nothing);
    let t = point(&mut s, &mut c, (ROWS_WIDGET, 3), true);
    assert!(matches!(t, Transition::Pop));
}

#[test]
fn more_slots_than_fit_scroll_by_keys_marks_and_wheel() {
    let mut c = ctx();
    let mut s = Slots::load(40);
    press(&mut s, &mut c, &[]);
    let focus = |s: &Slots, c: &ToyCtx| s.view(c).rows.iter().position(|r| r.focused);
    let has = |buf: &GlyphBuffer, item| buf.hits().iter().any(|h| h.item == item);
    let buf = painted(&s, &c);
    assert!(has(&buf, 0) && !has(&buf, 12), "the first rows alone");
    point(&mut s, &mut c, (SCROLL_WIDGET, 1), true);
    assert_eq!(focus(&s, &c), Some(1));
    press(&mut s, &mut c, &[UP, UP]);
    assert_eq!(focus(&s, &c), Some(41), "round to Back");
    let buf = painted(&s, &c);
    assert!(has(&buf, 41) && !has(&buf, 1), "scrolled to the end");
    point(&mut s, &mut c, (SCROLL_WIDGET, 0), true);
    assert_eq!(focus(&s, &c), Some(40));
    let mut wheel = PointerInput::at(0, 0);
    wheel.wheel = 3;
    let input = FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(wheel));
    s.update(&mut c, &input);
    assert_eq!(focus(&s, &c), Some(37));
}

#[test]
fn another_painter_and_step_rate_are_taken() {
    let mut c = one_saved();
    let mut s = Slots::load(1)
        .at_steps_a_second(30)
        .painted_by(|_, view, buf| {
            let black = Rgb::new(0, 0, 0);
            buf.print(0, 0, &view.title, black, black);
        });
    press(&mut s, &mut c, &[]);
    assert_eq!(s.view(&c).rows[1].played, "4:10");
    assert_eq!(painted(&s, &c).hits(), []);
    s.uncovered(&mut c, None);
    assert_eq!(Screen::name(&s), "save_slots");
    let actions = Screen::actions(&s).unwrap();
    assert!(actions.contains(&OK) && actions.contains(&BACK));
    assert!(format!("{s:?}").contains("SaveSlotsScreen"));
}

#[test]
fn the_glyph_skin_draws_the_rows_and_a_question() {
    let mut c = one_saved();
    let mut s = Slots::load(2);
    press(&mut s, &mut c, &[DOWN]);
    let shot = painted(&s, &c).to_snapshot(&c.palette);
    insta::assert_snapshot!("load", shot);
    press(&mut s, &mut c, &[OK]);
    let shot = painted(&s, &c).to_snapshot(&c.palette);
    insta::assert_snapshot!("question", shot);
}

/// Each day from 1970 to 2500, against a calendar that counts them.
#[test]
fn every_date_is_the_calendars() {
    let mut days = 0_u64;
    for year in 1970_u64..2500 {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let months = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30];
        let rest = [31, 31, 30, 31, 30, 31];
        for (month, len) in (1..).zip(months.into_iter().chain(rest)) {
            for day in 1..=len {
                let at = WallTime(days * 86_400_000);
                assert_eq!(date_text(at), format!("{year}-{month:02}-{day:02}"));
                days += 1;
            }
        }
    }
}

#[test]
fn a_damaged_header_or_a_foreign_save_under_one_is_said() {
    let mut c = broken("(version:1,gold:4)", Some("?"));
    let mut s = saving(1);
    press(&mut s, &mut c, &[OK]);
    assert_eq!(question(&s, &c).0, "Slot 1 is damaged. Overwrite it?");

    let mut c = broken("(version:7)", Some("?"));
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[DOWN, OK, OK]);
    let message = s.view(&c).message.unwrap();
    assert_eq!(message, "Made by another version of the game.");
}

/// A hit a row past the last, as a frame painted for more rows would leave.
#[test]
fn a_hit_past_the_rows_does_nothing() {
    let mut c = ctx();
    let mut s = Slots::load(2);
    press(&mut s, &mut c, &[]);
    let mut buf = painted(&s, &c);
    buf.hit_cells(Rect::new(0, 0, 1, 1), ROWS_WIDGET, 4);
    for click in [false, true] {
        let mut pointer = PointerInput::at(0, 0);
        pointer.over = buf.hit_at(0, 0);
        pointer.moved = !click;
        pointer.released = click;
        pointer.clicked = pointer.over.filter(|_| click);
        let input = FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(pointer));
        assert!(matches!(s.update(&mut c, &input), Transition::None));
        assert!(s.view(&c).rows[0].focused);
    }
}

/// The text of the row `y` of `s` painted `width` cells wide.
fn line(s: &Slots, c: &ToyCtx, width: u16, y: usize) -> String {
    let black = Rgb::new(0, 0, 0);
    let spec = ConsoleSpec::text(width, 16);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    let shot = buf.to_snapshot(&c.palette);
    shot.lines().nth(y).unwrap().to_owned()
}

#[test]
fn a_row_shows_its_date_only_where_its_name_leaves_room() {
    let mut c = one_saved();
    let mut s = Slots::load(1);
    press(&mut s, &mut c, &[]);
    assert!(line(&s, &c, 36, 4).contains("2026-12-31"));
    assert!(!line(&s, &c, 35, 4).contains("2026"));
}

#[test]
fn the_list_fills_the_rows_between_the_title_and_the_message() {
    let mut c = broken("(ver", None);
    let mut s = Slots::load(40);
    press(&mut s, &mut c, &[]);
    let buf = painted(&s, &c);
    let of = |buf: &GlyphBuffer, widget| {
        let hits = buf.hits().iter().filter(|h| h.widget == widget);
        hits.map(|h| h.item).collect::<Vec<_>>()
    };
    assert_eq!(of(&buf, ROWS_WIDGET), (0..9).collect::<Vec<_>>());
    assert_eq!(of(&buf, SCROLL_WIDGET), [1], "no way up from the top");
    assert_eq!(cell_of(&buf, SCROLL_WIDGET, 1).1, 12);
    press(&mut s, &mut c, &[UP]);
    let buf = painted(&s, &c);
    assert_eq!(of(&buf, SCROLL_WIDGET), [0]);
    assert_eq!(cell_of(&buf, SCROLL_WIDGET, 0).1, 2);
    press(&mut s, &mut c, &[DOWN, DOWN, OK, OK]);
    assert!(line(&s, &c, 60, 13).contains("This slot is damaged."));
}

#[test]
fn a_labels_key_value_is_shown_as_its_text() {
    let toy = Toy::default().with_lang(|mut english| {
        english.insert("run.label".into(), "At {place}".into());
        english.insert("run.place".into(), "the mill".into());
        Lang::new(english, [].into())
    });
    let c = Ctx::new(toy).unwrap();
    let label = LogLine::new("run.label").with_key("place", "run.place");
    assert_eq!(label_text(&c, &label), "At the mill");
}

/// A name too long for its row is cut, and the cut noted.
#[test]
fn a_name_with_no_room_is_noted() {
    let mut c = one_saved();
    let mut s = Slots::load(2);
    let _ = press(&mut s, &mut c, &[]);
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(12, 16), Cell::new(' ', black, black));
    buf.watch_lost_text(true);
    s.draw(&c, &mut buf);
    let lost = buf.lost_text().iter();
    assert!(
        lost.clone().any(|l| l.text.contains("Slot 1")),
        "{:?}",
        lost.collect::<Vec<_>>()
    );
}
