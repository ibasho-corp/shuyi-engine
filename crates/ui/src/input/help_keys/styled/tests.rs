//! Tests of hints in styled text, over the sample game's actions and the
//! toy game's context.
use super::*;
use crate::frame::KeyCapStyle;
use crate::frame::key_cap::KeyCaps;
use crate::input::sample::{Action, Keymap, RIGHT_HANDED, load_keymap};
use crate::input::{Chord, PadKind, RepeatDef};
use crate::toy;

const XBOX: Device = Device::Pad(PadKind::Xbox);

fn keymap(pairs: &[(&str, Action)]) -> Keymap {
    Keymap::new(
        pairs.iter().map(|&(c, a)| (Chord::parse(c).unwrap(), a)),
        RepeatDef::default(),
    )
}

/// Each span of `text` as its text and whether it has a role.
fn spans(text: &StyledText) -> Vec<(&str, bool)> {
    text.spans()
        .iter()
        .map(|s| (s.text.as_str(), s.role.is_some()))
        .collect()
}

#[test]
fn a_key_is_a_key_span_on_the_keyboard_and_plain_on_a_controller() {
    let km = keymap(&[("f", Action::Confirm)]);
    let keyboard = HelpKeys::keyboard(&km);
    let key = key_styled(keyboard, &key_name(keyboard, Action::Confirm));
    assert_eq!(spans(&key), [("f", true)]);
    let pad = HelpKeys::new(&km, XBOX);
    let named = key_name(pad, Action::Confirm);
    assert_eq!(spans(&key_styled(pad, &named)), [(named.as_str(), false)]);
}

#[test]
fn a_key_not_mapped_is_plain_text_even_with_no_break_spaces() {
    let km = keymap(&[]);
    let keys = HelpKeys::keyboard(&km);
    let joined = keys.not_mapped().replace(' ', "\u{a0}");
    let mut text = StyledText::new();
    text.push_key(&joined).push_plain(" rewind");
    assert_eq!(spans(&for_player(keys, &text)).len(), 1);
    assert_eq!(key_spans(&for_player(keys, &text)), [] as [String; 0]);
}

#[test]
fn a_pad_gives_no_key_span_and_no_arrows_span() {
    let km = keymap(&[]);
    let mut text = StyledText::new();
    text.push_arrows("arrows")
        .push_plain(" move · ")
        .push_key("f");
    let shown = for_player(HelpKeys::new(&km, XBOX), &text);
    assert_eq!(key_spans(&shown), [] as [String; 0]);
    assert_eq!(shown.plain(), text.plain());
}

#[test]
fn join_hints_puts_the_separator_between() {
    let mut key = StyledText::new();
    key.push_key("f").push_plain(" pick");
    let joined = join_hints([key, StyledText::from("back")]);
    assert_eq!(joined.plain(), "f pick · back");
    assert_eq!(key_spans(&joined), ["f"]);
    assert_eq!(join_hints([]), StyledText::new());
}

/// `words` as plain hints.
fn hints(words: &[&str]) -> Vec<StyledText> {
    words.iter().map(|w| StyledText::from(*w)).collect()
}

const NARROW: CellWidths = CellWidths::NARROW;

#[test]
fn hint_column_counts_the_hints_and_separators_before() {
    let h = hints(&["f select", "e info", "Space end turn"]);
    assert_eq!(hint_column(&h, 0, &NARROW), 0);
    assert_eq!(hint_column(&h, 1, &NARROW), 11);
    let line = join_hints(h.iter().cloned()).plain();
    let at = line.find("Space").unwrap();
    assert_eq!(hint_column(&h, 2, &NARROW), line[..at].chars().count());
}

#[test]
fn hint_column_counts_cells_not_bytes() {
    let h = hints(&["q zoom: 2×", "a → b", "end"]);
    assert_eq!(hint_column(&h, 2, &NARROW), 10 + 3 + 5 + 3);
}

#[test]
fn hint_column_counts_a_key_caps_extra_cells() {
    let mut select = StyledText::new();
    select.push_key("f").push_plain(" select");
    let h = vec![select, StyledText::from("end")];
    let capped = NARROW.clone().with_key_cap_cells(Some(2));
    assert_eq!(hint_column(&h, 1, &NARROW), 8 + 3);
    assert_eq!(hint_column(&h, 1, &capped), 8 + 2 + 3);
}

#[test]
fn hint_column_is_not_fooled_by_a_label_with_the_same_words() {
    let h = hints(&["x end turn soon", "Space end turn"]);
    assert_eq!(hint_column(&h, 1, &NARROW), 18);
}

#[test]
fn pad_last_hint_moves_the_last_hint_to_the_column() {
    let h = hints(&["f select", "Space end turn"]);
    let line = pad_last_hint(&h, 20, &NARROW).plain();
    assert_eq!(line, format!("f select{}Space end turn", " ".repeat(12)));
}

#[test]
fn pad_last_hint_never_pulls_a_hint_left() {
    let h = hints(&["f select", "Space end turn"]);
    let joined = join_hints(h.iter().cloned());
    assert_eq!(pad_last_hint(&h, 5, &NARROW), joined);
    assert_eq!(pad_last_hint(&h, 11, &NARROW), joined);
    assert_eq!(pad_last_hint(&hints(&["one"]), 9, &NARROW).plain(), "one");
    assert_eq!(pad_last_hint(&[], 9, &NARROW), StyledText::new());
}

#[test]
fn a_help_bar_holds_only_its_shown_hints() {
    let c = toy::ctx();
    let bar = HelpBar::new()
        .hint("dialogue.log_hint")
        .hint_if("pause.resume", false)
        .hint("pause.quit");
    let line = bar.line(&c);
    let shown = [
        c.text_styled("dialogue.log_hint", &[]),
        c.text_styled("pause.quit", &[]),
    ];
    assert_eq!(line, join_hints(shown));
    assert_eq!(key_spans(&line).len(), 1);
    assert_eq!(bar.hints()[1], ("pause.resume", false));
    assert_eq!(HelpBar::new().line(&c), StyledText::new());
}

#[test]
fn a_help_bar_on_a_pad_has_no_key_span() {
    let mut c = toy::ctx();
    c.device = XBOX;
    let line = HelpBar::new().hint("levels.help").line(&c);
    assert_eq!(key_spans(&line), [] as [String; 0], "{line:?}");
    assert!(!line.is_empty());
}

#[test]
fn spans_of_reads_actions_by_name_and_the_cursor() {
    let def = load_keymap().unwrap();
    let km = Keymap::for_layout(&def, RIGHT_HANDED);
    let keys = HelpKeys::keyboard(&km);
    assert_eq!(
        spans_of(keys, &["Cursor", "Confirm"]),
        [String::from("arrows"), key_name(keys, Action::Confirm)]
    );
}

#[test]
#[should_panic(expected = "no action")]
fn spans_of_a_name_that_is_no_action_panics() {
    let def = load_keymap().unwrap();
    let km = Keymap::for_layout(&def, RIGHT_HANDED);
    let _ = spans_of(HelpKeys::keyboard(&km), &["NoSuchAction"]);
}

#[test]
fn the_contexts_frame_widths_are_the_key_caps_frame_widths() {
    let game = toy::Toy::default().with_key_caps(Some(KeyCapStyle::new()));
    let c = crate::Ctx::new(game).unwrap_or_else(|missing| panic!("{missing:?}"));
    let caps = c.key_caps();
    let expected = KeyCaps::frame_widths(c.widths().clone(), caps.as_ref());
    assert_eq!(c.frame_widths(), expected);
    assert_eq!(
        c.frame_widths().key_cap_cells(),
        caps.map(|caps| caps.extra_cells())
    );
    assert!(c.frame_widths().key_cap_cells().is_some());
}

#[test]
fn the_callers_keys_go_into_a_text_as_their_spans() {
    let c = toy::ctx();
    let mut pair = StyledText::new();
    pair.push_key("w").push_plain("/").push_key("s");
    let filled = c.text_styled_with_spans("dialogue.log_hint", &[("DialogueLog", &pair)]);
    assert_eq!(filled.plain(), "w/s log");
    assert_eq!(key_spans(&filled), ["w", "s"]);
}
