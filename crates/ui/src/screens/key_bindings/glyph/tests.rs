//! The Key bindings screen's glyph skin, painting views of the toy game's
//! rows.

use shuyi_assets::keymap::sample::KeyGroup;
use shuyi_assets::keymap::{Button, Chord, Key, SLOTS};

use super::*;
use crate::frame::console::ConsoleSpec;
use crate::frame::draw::cut;
use crate::input::help_keys::NOT_MAPPED;
use crate::input::pad::PadKind;
use crate::screens::key_bindings::view::RestoreView;
use crate::screens::key_bindings::{CAPTURE_BUTTON_PROMPT, CAPTURE_PROMPT, CHOICES};
use crate::toy::{Action, ToyCtx};
use crate::toy::{KEY_ROWS as ROWS, ctx};

type Ctx = ToyCtx;
type KeyBindingsView = super::KeyBindingsView<Action>;
type RowView = super::RowView<Action>;
type GroupView = crate::screens::key_bindings::view::GroupView<Action>;
type KeyRow = crate::screens::key_bindings::KeyRow<Action>;

/// The console the skin is laid out for.
const PC: ConsoleSpec = ConsoleSpec::text(100, 32);
/// A small console, which the skin fits.
const SMALL: ConsoleSpec = ConsoleSpec::text(48, 24);
/// Column of the action labels on [`PC`].
const LABEL_X: i32 = PANEL.x + LABEL_DX;
/// Column of the first slot's bar on [`PC`].
const SLOTS_X: i32 = LABEL_X + LABEL_W;
/// Row of the message on [`PC`].
const MESSAGE_ROW: i32 = PANEL.y + PANEL.h;

/// Left edge of slot `i`'s highlight bar on [`PC`].
fn slot_x(i: usize) -> i32 {
    Layout::new(&view(Side::Keyboard), PC.cols, PC.rows, &CellWidths::NARROW).slot_x(i)
}

/// The row of `view` for `action`, mutable.
fn row_mut(view: &mut KeyBindingsView, action: Action) -> &mut RowView {
    let mut rows = view.groups.iter_mut().flat_map(|g| g.rows.iter_mut());
    rows.find(|r| r.action == action).unwrap()
}

/// A view of every action in [`ROWS`], the first slot of each holding a
/// key and the others empty, nothing focused or open, on `side`.
fn view(side: Side) -> KeyBindingsView {
    let row = |&(action, label, _): &KeyRow| RowView {
        action,
        label: ctx().text(label).to_owned(),
        fixed: Vec::new(),
        slots: (0..SLOTS)
            .map(|j| {
                if j == 0 {
                    SlotView::Bound("f".to_owned())
                } else {
                    SlotView::Empty
                }
            })
            .collect(),
        focus: None,
        unmapped: false,
        blocks_leaving: false,
        lost_key: false,
    };
    let group = |heading: &str, required: bool, group: KeyGroup| GroupView {
        heading: heading.to_owned(),
        required,
        rows: ROWS
            .iter()
            .filter(|(a, ..)| a.is_required() == required && a.group() == group)
            .map(row)
            .collect(),
    };
    KeyBindingsView {
        back: None,
        title: "Key bindings".to_owned(),
        switch: Some(SwitchView {
            keyboard: "Keyboard · Left-handed".to_owned(),
            controller: "Controller".to_owned(),
            shown: side,
            focused: false,
        }),
        columns: (1..=SLOTS).map(|n| format!("Key {n}")).collect(),
        groups: vec![
            group("Must have a key", true, KeyGroup::General),
            group("Optional", false, KeyGroup::General),
            group("In the dialogue log", false, KeyGroup::DialogueLog),
        ],
        restore: RestoreView {
            label: "Restore defaults".to_owned(),
            focused: false,
        },
        not_mapped: NOT_MAPPED.to_owned(),
        message: None,
        question: None,
        choices: None,
        help: "help".into(),
    }
}

fn painted(c: &Ctx, view: &KeyBindingsView) -> GlyphBuffer {
    painted_on(c, view, PC)
}

fn painted_on(c: &Ctx, view: &KeyBindingsView, spec: ConsoleSpec) -> GlyphBuffer {
    let stale = Cell::new(
        'x',
        c.palette.engine(EngineColor::Warning),
        c.palette.engine(EngineColor::Warning),
    );
    let mut buf = GlyphBuffer::with_spec(spec, stale);
    paint(c, view, &mut buf);
    buf
}

/// The console row of `action` in `view`.
fn y_of(view: &KeyBindingsView, action: Action) -> i32 {
    let placed = place(view, 1);
    let at = view.rows().position(|r| r.action == action).unwrap();
    placed.actions[at]
}

/// The column `word` starts at in console row `y` (in cells).
fn x_of(buf: &GlyphBuffer, y: i32, word: &str) -> i32 {
    let row = buf.row_text(y);
    let cells = row[..row.find(word).unwrap()].chars().count();
    i32::try_from(cells).unwrap()
}

#[test]
fn the_title_switch_columns_and_groups_have_their_rows() {
    let c = ctx();
    let v = view(Side::Keyboard);
    let buf = painted(&c, &v);
    assert!(buf.row_text(1).contains("─ Key bindings ─"));
    assert!(
        buf.row_text(2)
            .contains("  Keyboard · Left-handed    Controller  ")
    );
    // The slot columns' headings are right under the switch.
    let columns = buf.row_text(3);
    assert!(columns.contains("Key 1") && columns.contains("Key 3"));
    assert!(buf.row_text(4).contains("Must have a key"));
    // Seven required actions, then a blank row and the optional ones, then
    // the dialogue log's group.
    let placed = place(&v, 1);
    assert_eq!(placed.headings, [4, 13, 25]);
    assert_eq!(placed.actions[0], 5);
    assert_eq!(placed.actions[6], 11);
    assert_eq!(placed.actions[7], 14);
    assert_eq!(placed.actions[16], 23);
    assert_eq!(placed.actions[17], 26);
    let blank = |y| {
        buf.row_text(y)
            .trim_matches(|ch| ch == ' ' || ch == '│')
            .is_empty()
    };
    assert!(blank(12) && blank(24));
    assert!(buf.row_text(13).contains("Optional"));
    assert!(buf.row_text(25).contains("In the dialogue log"));
    // Restore defaults is one blank row under the last action, on the
    // panel's last row.
    assert_eq!(placed.restore, 28);
    assert!(buf.row_text(28).contains("Restore defaults"));
    assert!(buf.row_text(29).contains('└'));
    assert_eq!(buf.row_text(i32::from(PC.rows) - 1).trim(), "help");
}

#[test]
fn it_covers_the_whole_buffer() {
    let c = ctx();
    let stale = c.palette.engine(EngineColor::Warning);
    let buf = painted(&c, &view(Side::Keyboard));
    let left = (0..i32::from(PC.rows))
        .flat_map(|y| (0..i32::from(PC.cols)).map(move |x| (x, y)))
        .filter(|&(x, y)| buf.get(x, y).is_some_and(|c| c.bg == stale))
        .count();
    assert_eq!(left, 0, "an opaque screen covers the whole buffer");
}

#[test]
fn a_row_shows_its_slots_fixed_keys_and_not_mapped_note() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    row_mut(&mut v, Action::Cancel).fixed = vec!["Escape".to_owned()];
    row_mut(&mut v, Action::EndTurn).fixed = vec!["Space".to_owned(), "x".to_owned()];
    let buf = painted(&c, &v);
    let cancel = buf.row_text(y_of(&v, Action::Cancel));
    assert!(cancel.contains(" Cancel  + Escape "), "{cancel}");
    let end = buf.row_text(y_of(&v, Action::EndTurn));
    assert!(end.contains(" End turn  + Space/x "), "{end}");
    // The first slot's key sits one cell into its column; the empty ones
    // show a dot in the same place.
    let y = y_of(&v, Action::Confirm);
    let at = |x| *buf.get(x, y).unwrap();
    assert_eq!(at(slot_x(0) + 1).glyph, 'f');
    assert_eq!(at(slot_x(1) + 1).glyph, '·');
    assert_eq!(at(slot_x(2) + 1).glyph, '·');
    assert_eq!(at(slot_x(0) + 1).fg, c.palette.engine(EngineColor::Text));
    assert_eq!(at(slot_x(1) + 1).fg, c.palette.engine(EngineColor::TextDim));
    // The fixed keys are dim.
    let x = x_of(&buf, y_of(&v, Action::Cancel), "+ Escape");
    assert_eq!(
        buf.get(x, y_of(&v, Action::Cancel)).unwrap().fg,
        c.palette.engine(EngineColor::TextDim)
    );
}

/// Optional and unmapped: dim. Required and unmapped: the warning colour.
#[test]
fn the_not_mapped_note_is_dim_unless_it_blocks_leaving() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    let optional = row_mut(&mut v, Action::Select);
    optional.unmapped = true;
    let required = row_mut(&mut v, Action::Confirm);
    required.unmapped = true;
    required.blocks_leaving = true;
    let buf = painted(&c, &v);
    let note_fg = |action| {
        let y = y_of(&v, action);
        assert!(buf.row_text(y).contains(NOT_MAPPED), "{action:?}");
        let x = x_of(&buf, y, NOT_MAPPED);
        assert_eq!(x, slot_x(SLOTS) + 1);
        buf.get(x, y).unwrap().fg
    };
    assert_eq!(
        note_fg(Action::Select),
        c.palette.engine(EngineColor::TextDim)
    );
    assert_eq!(
        note_fg(Action::Confirm),
        c.palette.engine(EngineColor::Warning)
    );
    // No note on a row that has a key.
    assert!(!buf.row_text(y_of(&v, Action::Cancel)).contains(NOT_MAPPED));
}

#[test]
fn the_focused_slot_is_a_bar_and_while_capturing_it_shows_the_prompt() {
    let c = ctx();
    let bar = c.palette.engine(EngineColor::Focus);
    let mut v = view(Side::Keyboard);
    let confirm = row_mut(&mut v, Action::Confirm);
    confirm.focus = Some(0);
    let y = y_of(&v, Action::Confirm);
    let buf = painted(&c, &v);
    let bg = |x| buf.get(x, y).unwrap().bg;
    assert_eq!(bg(slot_x(0)), bar);
    assert_eq!(bg(slot_x(0) + 15), bar);
    assert_ne!(bg(slot_x(0) + 16), bar);
    assert_ne!(bg(slot_x(1)), bar);
    assert!(buf.row_text(y).contains(" f    "));
    // The focused row's label takes the highlight colour.
    assert_eq!(
        buf.get(LABEL_X, y).unwrap().fg,
        c.palette.engine(EngineColor::Highlight)
    );
    // Capturing: the same bar, with the prompt in it. An empty focused slot
    // is an empty bar.
    let confirm = row_mut(&mut v, Action::Confirm);
    confirm.focus = Some(1);
    confirm.slots[1] = SlotView::Capturing("Press a key…".to_owned());
    let buf = painted(&c, &v);
    assert!(buf.row_text(y).contains("Press a key…"));
    assert_eq!(buf.get(slot_x(1), y).unwrap().bg, bar);
    assert_ne!(buf.get(slot_x(0), y).unwrap().bg, bar);
    let confirm = row_mut(&mut v, Action::Confirm);
    confirm.slots[1] = SlotView::Empty;
    let buf = painted(&c, &v);
    assert_eq!(buf.get(slot_x(1), y).unwrap().bg, bar);
    assert_eq!(buf.get(slot_x(1) + 1, y).unwrap().glyph, ' ');
}

#[test]
fn a_row_that_lost_its_key_is_white_unless_the_cursor_is_on_it() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    row_mut(&mut v, Action::Info).lost_key = true;
    let y = y_of(&v, Action::Info);
    let buf = painted(&c, &v);
    assert_eq!(
        buf.get(LABEL_X, y).unwrap().fg,
        c.palette.engine(EngineColor::Bright)
    );
    let other = y_of(&v, Action::Rewind);
    assert_eq!(
        buf.get(LABEL_X, other).unwrap().fg,
        c.palette.engine(EngineColor::Text)
    );
    // Its own row, when focused, keeps the focus colour.
    row_mut(&mut v, Action::Info).focus = Some(0);
    let buf = painted(&c, &v);
    assert_eq!(
        buf.get(LABEL_X, y).unwrap().fg,
        c.palette.engine(EngineColor::Highlight)
    );
}

/// `v`'s switch.
fn switch(v: &mut KeyBindingsView) -> &mut SwitchView {
    v.switch.as_mut().unwrap()
}

#[test]
fn the_switch_highlights_the_shown_side_and_is_a_bar_when_focused() {
    let c = ctx();
    let mut v = view(Side::Controller);
    let buf = painted(&c, &v);
    let fg = |buf: &GlyphBuffer, word: &str| buf.get(x_of(buf, 2, word), 2).unwrap().fg;
    assert_eq!(
        fg(&buf, "Controller"),
        c.palette.engine(EngineColor::Highlight)
    );
    assert_eq!(fg(&buf, "Keyboard"), c.palette.engine(EngineColor::TextDim));
    // On the switch, the shown side is a bar.
    switch(&mut v).focused = true;
    let buf = painted(&c, &v);
    let bar = c.palette.engine(EngineColor::Focus);
    let x = x_of(&buf, 2, "Controller");
    let bg = |x| buf.get(x, 2).unwrap().bg;
    assert_eq!(bg(x - 1), bar);
    assert_eq!(bg(x + 10), bar);
    assert_ne!(bg(x + 11), bar);
    assert_ne!(bg(x - 2), bar);
    switch(&mut v).shown = Side::Keyboard;
    let buf = painted(&c, &v);
    assert_eq!(buf.get(LABEL_X - 1, 2).unwrap().bg, bar);
    assert_ne!(buf.get(x, 2).unwrap().bg, bar);
}

#[test]
fn the_controller_side_headings_and_buttons_are_painted_as_given() {
    let c = ctx();
    let mut v = view(Side::Controller);
    v.columns = (1..=SLOTS).map(|n| format!("Button {n}")).collect();
    v.groups[0].heading = "Must have a button".to_owned();
    row_mut(&mut v, Action::EndTurn).slots[0] = SlotView::Bound("Start".to_owned());
    let buf = painted(&c, &v);
    assert!(buf.row_text(3).contains("Button 1") && buf.row_text(3).contains("Button 3"));
    assert!(!buf.row_text(3).contains("Key 1"));
    assert!(buf.row_text(4).contains("Must have a button"));
    assert!(buf.row_text(y_of(&v, Action::EndTurn)).contains(" Start "));
}

#[test]
fn the_restore_row_is_a_bar_when_focused() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    let y = place(&v, 1).restore;
    let buf = painted(&c, &v);
    let bar = c.palette.engine(EngineColor::Focus);
    assert_eq!(buf.get(LABEL_X, y).unwrap().glyph, 'R');
    assert_ne!(buf.get(LABEL_X, y).unwrap().bg, bar);
    v.restore.focused = true;
    let buf = painted(&c, &v);
    assert_eq!(buf.get(LABEL_X - 1, y).unwrap().bg, bar);
    assert_eq!(buf.get(LABEL_X, y).unwrap().glyph, 'R');
    assert!(buf.row_text(y).contains(" Restore defaults "));
}

/// The message sits one blank row under the panel's bottom border, in the
/// warning colour.
#[test]
fn the_message_is_painted_under_the_panel_in_the_warning_colour() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    v.message = Some("Give Cancel a key first".to_owned());
    let buf = painted(&c, &v);
    let bottom = PANEL.y + PANEL.h - 1;
    assert!(buf.row_text(bottom).contains('└'));
    assert_eq!(MESSAGE_ROW, bottom + 1);
    assert_eq!(MESSAGE_ROW, i32::from(PC.rows) - 2, "over the help line");
    let message = buf.row_text(MESSAGE_ROW);
    assert_eq!(message.trim(), "Give Cancel a key first");
    let x = x_of(&buf, MESSAGE_ROW, "Give");
    assert_eq!(
        buf.get(x, MESSAGE_ROW).unwrap().fg,
        c.palette.engine(EngineColor::Warning)
    );
}

#[test]
fn the_question_is_a_box_in_the_middle_with_its_answers_under_it() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    v.question = Some(crate::widgets::AskView {
        text: "Restore the default keys for Right-handed?".to_owned(),
        answers: Vec::new(),
        keys: Some("f yes / d no".into()),
        widget: crate::frame::hit::WidgetKey::default(),
    });
    let buf = painted(&c, &v);
    let top = (i32::from(PC.rows) - ask::glyph::HEIGHT) / 2;
    let border = format!("╔{}╗", "═".repeat(44));
    assert!(buf.row_text(top).contains(&border), "{}", buf.row_text(top));
    assert!(
        buf.row_text(top + 2)
            .contains("║ Restore the default keys for Right-handed? ║")
    );
    assert!(buf.row_text(top + 3).contains("║ f yes / d no "));
    assert!(buf.row_text(top + 5).contains('╚'));
    // No question, no box.
    v.question = None;
    let buf = painted(&c, &v);
    assert!(!(0..i32::from(PC.rows)).any(|y| buf.row_text(y).contains('║')));
}

/// The choices go under the slot, or over it on the last rows.
#[test]
fn the_choices_are_drawn_under_the_slot_or_over_it_on_the_last_rows() {
    let c = ctx();
    let bar = c.palette.engine(EngineColor::Focus);
    let choices = |focused| ChoicesView {
        lines: CHOICES.map(|key| c.text(key).to_owned()).to_vec(),
        focused,
        slot: 1,
    };
    let mut v = view(Side::Controller);
    row_mut(&mut v, Action::Info).focus = Some(1);
    v.choices = Some(choices(0));
    let (x, y) = (slot_x(1), y_of(&v, Action::Info));
    let buf = painted(&c, &v);
    assert_eq!(buf.get(x, y + 1).unwrap().glyph, '╔');
    assert_eq!(buf.get(x + CHOICE_W - 1, y + CHOICE_H).unwrap().glyph, '╝');
    assert!(buf.row_text(y + 2).contains("║ Change   ║"));
    assert!(buf.row_text(y + 3).contains("║ Clear    ║"));
    assert_eq!(buf.get(x + 1, y + 2).unwrap().bg, bar);
    assert_eq!(buf.get(x + CHOICE_W - 2, y + 2).unwrap().bg, bar);
    assert_ne!(buf.get(x + 1, y + 3).unwrap().bg, bar);
    v.choices = Some(choices(1));
    let buf = painted(&c, &v);
    assert_eq!(buf.get(x + 1, y + 3).unwrap().bg, bar);
    assert_ne!(buf.get(x + 1, y + 2).unwrap().bg, bar);
    assert!(buf.row_text(y + 2).contains("║ Change   ║"));
    // Only under the last row it doesn't fit.
    for (row, over) in [(15, false), (16, false), (17, true)] {
        let mut v = view(Side::Controller);
        let action = ROWS[row].0;
        row_mut(&mut v, action).focus = Some(0);
        v.choices = Some(ChoicesView {
            slot: 0,
            ..choices(0)
        });
        let buf = painted(&c, &v);
        let y = y_of(&v, action);
        let top = if over { y - CHOICE_H } else { y + 1 };
        assert_eq!(buf.get(slot_x(0), top).unwrap().glyph, '╔', "row {row}");
        let bottom = top + CHOICE_H - 1;
        assert_eq!(buf.get(slot_x(0), bottom).unwrap().glyph, '╚', "row {row}");
        assert!(bottom < PANEL.y + PANEL.h - 1, "inside the panel");
        // The slot itself stays visible.
        assert_eq!(buf.get(slot_x(0), y).unwrap().bg, bar);
    }
}

#[test]
fn choices_with_no_focused_row_are_not_painted() {
    let c = ctx();
    let mut v = view(Side::Controller);
    v.choices = Some(ChoicesView {
        lines: vec!["Change".to_owned(), "Clear".to_owned()],
        focused: 0,
        slot: 0,
    });
    let buf = painted(&c, &v);
    assert!(!(0..i32::from(PC.rows)).any(|y| buf.row_text(y).contains('╔')));
}

#[test]
fn every_chord_name_fits_a_slot() {
    for &key in Key::ALL {
        // The longest chord of each key: shifted, if it ever is.
        let chord = Chord {
            key,
            shift: key.takes_shift(),
        };
        let name = chord.to_string();
        assert!(name.chars().count() <= SLOT_W, "{name}");
    }
    assert!(slot_x(SLOTS) + 1 + i32::try_from(NOT_MAPPED.len()).unwrap() < PANEL.x + PANEL.w);
    assert_eq!(slot_x(0), SLOTS_X);
    assert_eq!(slot_x(2), SLOTS_X + 2 * SLOT_PITCH);
}

#[test]
fn every_button_name_fits_a_slot() {
    let kinds = [
        PadKind::Xbox,
        PadKind::PlayStation,
        PadKind::PlayStation4,
        PadKind::Nintendo,
        PadKind::Generic,
    ];
    for kind in kinds {
        for &button in Button::ALL {
            let name = kind.button_name(button);
            assert!(name.chars().count() <= SLOT_W, "{name}");
        }
    }
    assert!(ctx().text(CAPTURE_BUTTON_PROMPT).chars().count() <= SLOT_W);
    assert!(ctx().text(CAPTURE_PROMPT).chars().count() <= SLOT_W);
    for choice in CHOICES.map(|key| ctx().text(key).to_owned()) {
        assert!(i32::try_from(choice.chars().count()).unwrap() <= CHOICE_W - 4);
    }
}

/// On a 100 × 32 console the layout is the one the skin was drawn for,
/// whatever the labels.
#[test]
fn on_the_pc_console_nothing_moves() {
    let mut v = view(Side::Keyboard);
    row_mut(&mut v, Action::Confirm).label = "A".to_owned();
    let at = Layout::new(&v, PC.cols, PC.rows, &CellWidths::NARROW);
    let expected = Layout {
        panel: PANEL,
        label_x: 6,
        slots_x: 29,
        pitch: SLOT_PITCH,
        name_w: SLOT_W,
        row_h: 1,
        down: 0,
        lower: 0,
    };
    assert_eq!(at, expected);
    assert_eq!(at.message_row(), 30);
    // Wider, the panel keeps its width, centred.
    let wide = Layout::new(&v, 120, 32, &CellWidths::NARROW);
    assert_eq!(wide.panel, Rect::new(12, 1, 96, 29));
    assert_eq!(wide.slots_x - wide.panel.x, SLOTS_X - PANEL.x);
    assert_eq!((at.heading_x(), wide.heading_x()), (4, 14));
    assert_eq!((at.right(), wide.right()), (97, 107));
}

/// The widest label counts its fixed keys only when asked to.
#[test]
fn the_widest_label_counts_the_fixed_keys_when_asked() {
    let mut v = view(Side::Keyboard);
    row_mut(&mut v, Action::Cancel).label = "A label of 20 cells.".to_owned();
    assert_eq!(widest_label(&v, true, &CellWidths::NARROW), 20);
    // "Cancel", two cells and "+ Escape, Space".
    let cancel = row_mut(&mut v, Action::Cancel);
    cancel.label = "Cancel".to_owned();
    cancel.fixed = vec!["Escape".to_owned(), "Space".to_owned()];
    assert_eq!(widest_label(&v, true, &CellWidths::NARROW), 6 + 2 + 14);
    assert_eq!(
        widest_label(&v, false, &CellWidths::NARROW),
        19,
        "Previous ready unit"
    );
}

/// An unmapped row on the 100-cell console keeps its empty slots' dots,
/// the note after them.
#[test]
fn an_unmapped_row_keeps_its_dots_where_the_note_fits_after_them() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    let select = row_mut(&mut v, Action::Select);
    select.slots[0] = SlotView::Empty;
    select.unmapped = true;
    let buf = painted(&c, &v);
    let y = y_of(&v, Action::Select);
    for j in 0..SLOTS {
        assert_eq!(buf.get(slot_x(j) + 1, y).unwrap().glyph, '·', "slot {j}");
    }
}

#[test]
fn a_name_too_long_for_its_cells_is_cut_with_an_ellipsis() {
    assert_eq!(cut("Enter", 5, &CellWidths::NARROW), "Enter");
    assert_eq!(cut("Backspace", 5, &CellWidths::NARROW), "Back…");
    assert_eq!(cut("Backspace", 1, &CellWidths::NARROW), "…");
    assert_eq!(cut("Backspace", 0, &CellWidths::NARROW), "");
}

/// The required actions only: what fits the height of [`SMALL`]. A
/// row with a long key, one with a fixed key, an unmapped one the cursor
/// is on and one that blocks leaving.
fn small_view() -> KeyBindingsView {
    let mut v = view(Side::Keyboard);
    v.groups.truncate(1);
    row_mut(&mut v, Action::CursorUp).slots[1] = SlotView::Bound("Ctrl+Backspace".to_owned());
    row_mut(&mut v, Action::Cancel).fixed = vec!["Escape".to_owned()];
    let confirm = row_mut(&mut v, Action::Confirm);
    confirm.slots[0] = SlotView::Empty;
    confirm.unmapped = true;
    confirm.focus = Some(0);
    let end = row_mut(&mut v, Action::EndTurn);
    end.slots[0] = SlotView::Empty;
    end.unmapped = true;
    end.blocks_leaving = true;
    v.message = Some("Give End turn a key first".to_owned());
    v
}

/// On a 48-cell console every slot, label and note is inside the panel:
/// names that don't fit are cut, and the note goes over the empty slots.
#[test]
fn on_a_small_console_every_slot_is_inside_the_panel() {
    let c = ctx();
    let v = small_view();
    let buf = painted_on(&c, &v, SMALL);
    let at = Layout::new(&v, SMALL.cols, SMALL.rows, &CellWidths::NARROW);
    assert_eq!(at.panel, Rect::new(2, 1, 44, 21));
    assert_eq!(at.message_row(), 22);
    // The widest label, "Cursor right", and two cells: with Cancel's
    // fixed key, the slots would be too narrow.
    assert_eq!(at.slots_x, at.label_x + 14);
    assert!(at.slot_x(SLOTS) <= right(at.panel) + 1);
    for y in 0..i32::from(SMALL.rows) - 2 {
        let row = buf.row_text(y);
        let inside: String = row.chars().skip(2).take(44).collect();
        assert_eq!(row.trim(), inside.trim(), "row {y}: {row}");
    }
    let up = buf.row_text(y_of(&v, Action::CursorUp));
    assert!(up.contains("Cursor up") && up.contains(" Ctrl… "), "{up}");
    assert!(
        buf.row_text(y_of(&v, Action::Cancel))
            .contains("Cancel  + Es…  f")
    );
    // The note after the focused slot's bar, or over the first slot.
    let confirm = y_of(&v, Action::Confirm);
    assert_eq!(x_of(&buf, confirm, "! not"), at.slot_x(1) - 1);
    assert_eq!(
        buf.get(at.slots_x, confirm).unwrap().bg,
        c.palette.engine(EngineColor::Focus)
    );
    let end = y_of(&v, Action::EndTurn);
    assert_eq!(x_of(&buf, end, "! not"), at.slots_x + 1);
    assert!(!buf.row_text(end).contains(EMPTY_SLOT));
    assert_eq!(buf.row_text(22).trim(), "Give End turn a key first");
    assert_eq!(buf.row_text(23).trim(), "help");
}

/// On the small console the note moves out from under the cursor's bar,
/// and is cut at the panel's right border.
#[test]
fn on_a_small_console_the_note_keeps_clear_of_the_cursor() {
    let c = ctx();
    let mut v = small_view();
    let at = Layout::new(&v, SMALL.cols, SMALL.rows, &CellWidths::NARROW);
    assert_eq!((at.slots_x, at.pitch), (20, 8));
    let y = y_of(&v, Action::Confirm);
    let note_at = |v: &KeyBindingsView, focus| {
        let mut v = v.clone();
        row_mut(&mut v, Action::Confirm).focus = focus;
        let buf = painted_on(&c, &v, SMALL);
        let row = buf.row_text(y);
        (x_of(&buf, y, "!"), row)
    };
    // On the second slot (28 to 34): after its bar, cut at the border.
    let (x, row) = note_at(&v, Some(1));
    assert_eq!(x, 35);
    assert!(row.contains("! not map…│"), "{row}");
    // On the third (36 on), clear of the note: the note in the first.
    assert_eq!(note_at(&v, Some(2)).0, 21);
    // A note ending a cell before the third slot's bar stays in the first.
    v.not_mapped = "! not mapped...".to_owned();
    assert_eq!(note_at(&v, Some(2)).0, 21);
    v.not_mapped = "! not mapped....".to_owned();
    assert_eq!(note_at(&v, Some(2)).0, 43);
}

/// Headings are cut to their column, less a cell; the choices box stays
/// inside the panel, under the slot while it fits above the panel's
/// bottom border.
#[test]
fn on_a_small_console_headings_and_choices_fit_the_panel() {
    let c = ctx();
    let mut v = small_view();
    v.columns = (1..=SLOTS).map(|n| format!("Keys no. {n}")).collect();
    let buf = painted_on(&c, &v, SMALL);
    assert!(buf.row_text(COLUMNS_Y).contains("Keys …  Keys …  Keys …"));
    let choices = ChoicesView {
        lines: CHOICES.map(|key| c.text(key).to_owned()).to_vec(),
        focused: 0,
        slot: 2,
    };
    let mut v = small_view();
    let confirm = row_mut(&mut v, Action::Confirm);
    confirm.focus = Some(2);
    v.choices = Some(choices);
    let y = y_of(&v, Action::Confirm);
    // Right-aligned on the panel's border: 45 - 12.
    let buf = painted_on(&c, &v, SMALL);
    assert_eq!(buf.get(33, y + 1).unwrap().glyph, '╔');
    // Under the slot only if the box ends over the panel's bottom border.
    for (rows, under) in [(16, false), (17, true)] {
        let buf = painted_on(&c, &v, ConsoleSpec::text(48, rows));
        let top = if under { y + 1 } else { y - CHOICE_H };
        assert_eq!(buf.get(33, top).unwrap().glyph, '╔', "{rows} rows");
    }
}

#[test]
fn the_small_console_snapshot() {
    let c = ctx();
    let buf = painted_on(&c, &small_view(), SMALL);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

/// ADR-0246: the screen of a game that takes no controller, as its player
/// sees it: no switch row above the actions, key columns only.
#[test]
fn the_snapshot_of_a_game_that_takes_no_controller() {
    use crate::screens::key_bindings::KeyBindingsScreen;
    let mut c = ctx();
    c.game.controller = false;
    let screen = KeyBindingsScreen::new(&c, &ROWS);
    let view = screen.view(&c);
    assert_eq!(view.switch, None);
    let buf = painted(&c, &view);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

/// [`view`] with its optional rows listed twice more, so the list is
/// longer than the panel on [`PC`].
fn long_view() -> KeyBindingsView {
    let mut v = view(Side::Keyboard);
    let more = v.groups[1].clone();
    v.groups.push(GroupView {
        heading: "More".to_owned(),
        ..more.clone()
    });
    v.groups.push(GroupView {
        heading: "Even more".to_owned(),
        ..more
    });
    v
}

/// The last row a row may use on [`PC`]: the one over the panel's bottom
/// border.
const LAST_ROW: i32 = PANEL.y + PANEL.h - 2;

/// A list that fits doesn't scroll, and shows no arrows.
#[test]
fn a_list_that_fits_doesnt_scroll() {
    let c = ctx();
    let v = view(Side::Keyboard);
    let placed = place(&v, 1);
    assert!(placed.restore <= LAST_ROW);
    assert_eq!(window(&v, &placed, LAST_ROW), 0..lines(&placed));
    let buf = painted(&c, &v);
    assert!(!buf.row_text(FIRST_ROW).contains('▲'));
    assert!(!buf.row_text(LAST_ROW).contains('▼'));
}

/// A list longer than the panel starts at its top, a `▼` on the border
/// saying more is below; Restore defaults focused moves it up just enough
/// for Restore defaults to be on the last row, a `▲` saying rows are
/// hidden above; nothing is drawn outside the panel.
#[test]
fn a_list_longer_than_the_panel_scrolls_to_the_focus() {
    let c = ctx();
    let mut v = long_view();
    let placed = place(&v, 1);
    assert!(placed.restore > LAST_ROW);
    let buf = painted(&c, &v);
    assert!(buf.row_text(4).contains("Must have a key"));
    assert!(
        buf.row_text(LAST_ROW).ends_with("▼  "),
        "{}",
        buf.row_text(LAST_ROW)
    );
    assert!(!buf.row_text(FIRST_ROW).contains('▲'));
    let border = buf.row_text(LAST_ROW + 1);
    assert!(border.trim().starts_with('└'), "{border}");
    v.restore.focused = true;
    let scrolled = window(&v, &placed, LAST_ROW);
    assert_eq!(to_i32(scrolled.start), placed.restore - LAST_ROW);
    assert_eq!(scrolled.end, lines(&placed), "nothing hidden below");
    let buf = painted(&c, &v);
    assert!(buf.row_text(LAST_ROW).contains(" Restore defaults "));
    // The list starts on the row under the columns' headings, which stay.
    assert!(buf.row_text(COLUMNS_Y).contains("Key 1"));
    assert!(buf.row_text(COLUMNS_Y + 1).contains('▲'));
    assert!(!buf.row_text(COLUMNS_Y + 1).contains("Must have a key"));
    let first = buf.row_text(COLUMNS_Y + 1);
    assert!(first.trim_start_matches(['│', ' ']).len() > 3, "{first}");
    let border = buf.row_text(LAST_ROW + 1);
    assert!(border.trim().starts_with('└'), "{border}");
}

/// A focused action below the panel's last row is scrolled up to it, and
/// its choices open beside it where it is shown.
#[test]
fn a_focused_action_below_the_panel_is_scrolled_into_view() {
    let c = ctx();
    let mut v = long_view();
    let last_group = v.groups.len() - 1;
    v.groups[last_group].rows[0].focus = Some(0);
    let placed = place(&v, 1);
    let natural = placed.actions[v.rows().position(RowView::focused).unwrap()];
    assert!(natural > LAST_ROW);
    let scrolled = window(&v, &placed, LAST_ROW);
    assert_eq!(to_i32(scrolled.start), natural - LAST_ROW);
    assert!(scrolled.end < lines(&placed), "rows hidden below");
    let buf = painted(&c, &v);
    let bar = c.palette.engine(EngineColor::Focus);
    assert_eq!(buf.get(SLOTS_X, LAST_ROW).unwrap().bg, bar);
}

/// The hit at the pixel `(x, y)` of `buf`, the frame that open choices
/// record round their box ([`Hit::OUTSIDE`]) left out.
fn under_the_outside(buf: &GlyphBuffer, (x, y): (i32, i32)) -> Option<(WidgetKey, Option<u32>)> {
    let mut hits = buf.hits().iter().rev();
    let hit = hits.find(|h| h.item != Hit::OUTSIDE && h.rect.contains(x, y))?;
    Some((hit.widget, hit.item()))
}

/// Each slot, Restore defaults, the switch's two sides and the choices'
/// lines are hit areas.
#[test]
fn the_slots_the_switch_restore_and_the_choices_are_hit_areas() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    row_mut(&mut v, Action::Info).focus = Some(1);
    v.choices = Some(ChoicesView {
        lines: CHOICES.map(|key| c.text(key).to_owned()).to_vec(),
        focused: 0,
        slot: 1,
    });
    let buf = painted(&c, &v);
    let (cw, ch) = PC.cell_px();
    let at = |x: i32, y: i32| under_the_outside(&buf, (x * cw + cw / 2, y * ch + ch / 2));
    let table = |row, col| Some((WidgetKey::default(), Some(grid_item(row, col))));
    let n = v.rows().count();
    let info = v.rows().position(|r| r.action == Action::Info).unwrap();
    let y = y_of(&v, Action::Info);
    // Info's slots, from their bars' first cells; the choices under its
    // second.
    assert_eq!(at(slot_x(0), y), table(info, 0));
    assert_eq!(at(slot_x(1) + 3, y), table(info, 1));
    assert_eq!(at(slot_x(2), y), table(info, 2));
    assert_eq!(at(LABEL_X, y), None, "the label is no slot");
    // While the choices are open, a click there, or on another slot, is
    // one outside them.
    for x in [LABEL_X, slot_x(0)] {
        let hit = buf.hit_at(x * cw + cw / 2, y * ch + ch / 2);
        let hit = hit.map(|h| (h.widget, h.item));
        assert_eq!(hit, Some((CHOICES_WIDGET, Hit::OUTSIDE)));
    }
    assert_eq!(
        at(slot_x(1), y + 1),
        Some((CHOICES_WIDGET, None)),
        "the box"
    );
    assert_eq!(at(slot_x(1) + 1, y + 2), Some((CHOICES_WIDGET, Some(0))));
    assert_eq!(at(slot_x(1) + 4, y + 3), Some((CHOICES_WIDGET, Some(1))));
    // The switch: the keyboard's side, then the controller's four cells
    // after it.
    let controller_x = LABEL_X + buf.text_cells("Keyboard · Left-handed") + 4;
    assert_eq!(at(LABEL_X, SWITCH_Y), table(n + 1, 0));
    assert_eq!(at(controller_x + 2, SWITCH_Y), table(n + 1, 1));
    assert_eq!(at(controller_x - 2, SWITCH_Y), None, "between them");
    // Restore defaults, the row under the actions.
    let restore = buf.hits().iter().find(|h| h.item == grid_item(n, 0));
    let restore = restore.unwrap_or_else(|| panic!("no Restore defaults"));
    let row = restore.rect.y / ch;
    assert!(buf.row_text(row).contains("Restore defaults"));
}

/// The hit areas end where the panel's, the switch's and the choices'
/// borders begin: Restore defaults spans the panel's inner width, each
/// side of the switch its name and a cell either side, and each choice
/// the box's inner width.
#[test]
fn the_hit_areas_end_at_the_borders() {
    let context = ctx();
    let mut shown = view(Side::Keyboard);
    row_mut(&mut shown, Action::Info).focus = Some(1);
    shown.choices = Some(ChoicesView {
        lines: CHOICES.map(|key| context.text(key).to_owned()).to_vec(),
        focused: 0,
        slot: 1,
    });
    let buf = painted(&context, &shown);
    let (cw, ch) = PC.cell_px();
    let at = |x: i32, y: i32| under_the_outside(&buf, (x * cw + cw / 2, y * ch + ch / 2));
    let table = |row, col| Some((WidgetKey::default(), Some(grid_item(row, col))));
    let rows = shown.rows().count();
    // Restore defaults: from the cell after the panel's left border to
    // the one before its right border.
    let restore = buf.hits().iter().find(|h| h.item == grid_item(rows, 0));
    let restore = restore.unwrap_or_else(|| panic!("no Restore defaults"));
    let y = restore.rect.y / ch;
    let (left, right) = (PANEL.x, PANEL.x + PANEL.w - 1);
    assert_eq!(at(left, y), None, "the left border");
    assert_eq!(at(left + 1, y), table(rows, 0));
    assert_eq!(at(right - 1, y), table(rows, 0));
    assert_eq!(at(right, y), None, "the right border");
    // The keyboard's side: its name and a cell either side.
    let name = buf.text_cells("Keyboard · Left-handed");
    assert_eq!(at(LABEL_X - 1, SWITCH_Y), table(rows + 1, 0));
    assert_eq!(at(LABEL_X + name, SWITCH_Y), table(rows + 1, 0));
    assert_eq!(at(LABEL_X + name + 1, SWITCH_Y), None);
    // A choice: from the cell after the box's left border to the one
    // before its right border, which are the box's own.
    let is_box = |h: &&Hit| h.widget == CHOICES_WIDGET && h.item == Hit::AREA;
    let area = buf.hits().iter().find(is_box);
    let area = area.unwrap_or_else(|| panic!("no choices")).rect;
    let (x, y) = (area.x / cw, area.y / ch + 1);
    assert_eq!(at(x, y), Some((CHOICES_WIDGET, None)), "the left border");
    assert_eq!(at(x + 1, y), Some((CHOICES_WIDGET, Some(0))));
    assert_eq!(at(x + CHOICE_W - 2, y), Some((CHOICES_WIDGET, Some(0))));
    assert_eq!(
        at(x + CHOICE_W - 1, y),
        Some((CHOICES_WIDGET, None)),
        "the right border"
    );
}

/// A 40-cell console: too narrow for the slots beside the labels.
const LARGE_TEXT: ConsoleSpec = ConsoleSpec::text(40, 20);

/// On 40 columns each action's slots are under its label, every one clicked
/// where it shows, and a text cut is noted.
#[test]
fn on_forty_columns_the_slots_go_under_the_labels() {
    let c = ctx();
    let mut v = small_view();
    let at = Layout::new(&v, 40, 20, &CellWidths::NARROW);
    assert_eq!((at.row_h, at.slots_x), (2, at.label_x - 1));
    assert!(at.slot_x(SLOTS) <= at.right());
    let mut buf = GlyphBuffer::with_spec(LARGE_TEXT, *painted_on(&c, &v, SMALL).get(0, 0).unwrap());
    buf.watch_lost_text(true);
    paint(&c, &v, &mut buf);
    let lost: Vec<_> = buf.lost_text().iter().map(|l| l.text.as_str()).collect();
    assert_eq!(lost, ["Ctrl+Backspace"]);
    // Confirm is the fifth row, its slots one under its label.
    let label = (0..20)
        .find(|&y| buf.row_text(y).contains("Confirm"))
        .unwrap();
    let item = grid_item(4, 0);
    let (x, y) = buf.hit_center(WidgetKey::default(), item).unwrap();
    assert_eq!(y / i32::from(LARGE_TEXT.cell_h), label + 1);
    assert!((at.slots_x..at.slot_x(1)).contains(&(x / i32::from(LARGE_TEXT.cell_w))));
    // Waiting for a key, in the last slot: the prompt is whole, and alone.
    let mut waiting = v.clone();
    let confirm = row_mut(&mut waiting, Action::Confirm);
    confirm.focus = Some(2);
    confirm.slots[2] = SlotView::Capturing("Press a key…".to_owned());
    let row = painted_on(&c, &waiting, LARGE_TEXT).row_text(label + 1);
    assert!(
        row.contains(" Press a key… ") && !row.contains(EMPTY_SLOT),
        "{row}"
    );
    // With the cursor on the last action, both its rows show.
    row_mut(&mut v, Action::Confirm).focus = None;
    row_mut(&mut v, Action::EndTurn).focus = Some(0);
    let buf = painted_on(&c, &v, LARGE_TEXT);
    let end = (0..20)
        .find(|&y| buf.row_text(y).contains("End turn"))
        .unwrap();
    let focus = c.palette.engine(EngineColor::Focus);
    assert_eq!(buf.get(at.slots_x, end + 1).unwrap().bg, focus);
}

/// The cells everything is on, on 40 × 20 with the switch on two rows:
/// slots 12 apart from column 3, their names nine cells long.
#[test]
fn on_forty_columns_everything_is_in_these_cells() {
    let c = ctx();
    let mut v = view(Side::Keyboard);
    let at = Layout::new(&v, 40, 20, &CellWidths::NARROW);
    assert_eq!(at.panel, Rect::new(0, 1, 40, 16));
    assert_eq!((at.slots_x, at.pitch, at.name_w, at.down), (3, 12, 9, 1));
    let long = "Ctrl+Backspace".to_owned();
    let up = row_mut(&mut v, Action::CursorUp);
    up.slots[0] = SlotView::Bound(long.clone());
    up.slots[1] = SlotView::Bound(long);
    up.focus = Some(0);
    let blank = *painted_on(&c, &v, SMALL).get(0, 0).unwrap();
    let paint_watched = |v: &KeyBindingsView| {
        let mut buf = GlyphBuffer::with_spec(LARGE_TEXT, blank);
        buf.watch_lost_text(true);
        paint(&c, v, &mut buf);
        buf
    };
    let lost = |buf: &GlyphBuffer| -> Vec<(i32, i32)> {
        buf.lost_text().iter().map(|l| (l.x, l.y)).collect()
    };
    let buf = paint_watched(&v);
    assert!(
        buf.row_text(4)
            .starts_with("│   Key 1       Key 2       Key 3 ")
    );
    assert!(buf.row_text(6).starts_with("│   Cursor up "));
    let slots = "│   Ctrl+Bac…   Ctrl+Bac…   ·";
    assert!(buf.row_text(7).starts_with(slots), "{}", buf.row_text(7));
    // The focused slot's name, then the one beside it.
    assert_eq!(lost(&buf), [(4, 7), (16, 7)]);
    // A slot is clicked on its bar: the cell before its name, and the name.
    let spec = LARGE_TEXT;
    let (w, h) = (i32::from(spec.cell_w), i32::from(spec.cell_h));
    for (j, x) in [(0, 3), (1, 15), (2, 27)] {
        let item = grid_item(0, j);
        let hit = buf.hits().iter().find(|hit| hit.item == item).unwrap();
        assert_eq!(hit.rect, Rect::new(x * w, 7 * h, 10 * w, h), "slot {j}");
    }

    // Scrolled to the end, `▲` is beside the list's first row, under the
    // headings; at the top, `▼` beside its last.
    let mark = |buf: &GlyphBuffer, y| buf.get(39, y).map(|cell| cell.glyph);
    assert_eq!((mark(&buf, 5), mark(&buf, 15)), (Some('│'), Some('▼')));
    let mut end = v.clone();
    row_mut(&mut end, Action::CursorUp).focus = None;
    end.restore.focused = true;
    let buf = paint_watched(&end);
    assert_eq!((mark(&buf, 4), mark(&buf, 5)), (Some('│'), Some('▲')));
    assert!(buf.row_text(15).contains("Restore defaults"));

    // Waiting for a key: the bar from the slot, moved left to end before
    // the border, and its text cut a cell before that.
    let focus = c.palette.engine(EngineColor::Focus);
    let waiting = |slot: usize, prompt: &str| {
        let mut v = v.clone();
        let up = row_mut(&mut v, Action::CursorUp);
        up.focus = Some(slot);
        up.slots[slot] = SlotView::Capturing(prompt.to_owned());
        let buf = paint_watched(&v);
        let bar = (0..40).filter(|&x| buf.get(x, 7).is_some_and(|cell| cell.bg == focus));
        let bar: Vec<i32> = bar.collect();
        (bar, lost(&buf))
    };
    let cells = |from: i32, to: i32| (from..to).collect::<Vec<_>>();
    assert_eq!(waiting(0, "Press a key…"), (cells(3, 17), vec![]));
    assert_eq!(waiting(2, "Press a key…"), (cells(25, 39), vec![]));
    assert_eq!(waiting(0, &"p".repeat(34)), (cells(3, 39), vec![]));
    assert_eq!(waiting(0, &"p".repeat(35)), (cells(3, 39), vec![(4, 7)]));
}
