use super::*;
use crate::toy;

fn bite() -> LogLine {
    LogLine::new("toy.log.bites").with_key("foe", "toy.log.rat")
}

fn coins(n: i64) -> LogLine {
    LogLine::new("toy.log.coins").with_arg("n", n)
}

fn said(log: &MessageLog) -> Vec<String> {
    let ctx = toy::ctx();
    log.entries()
        .map(|e| e.text(&ctx).plain().replace(NO_BREAK_SPACE, " "))
        .collect()
}

#[test]
fn a_line_that_repeats_the_one_before_is_folded_with_a_count() {
    let mut log = MessageLog::new();
    log.set_turn(1);
    log.push(bite());
    log.set_turn(2);
    log.push(bite());
    log.push(bite());
    assert_eq!(said(&log), ["The rat bites you. ×3"]);
    assert_eq!((log.turn(), log.is_empty()), (2, false));
    assert_eq!(
        log.entries().next().map(|e| (e.turn, e.count)),
        Some((2, 3))
    );
}

#[test]
fn a_different_line_between_breaks_the_fold() {
    let mut log = MessageLog::new();
    for line in [bite(), coins(1), bite()] {
        log.push(line);
    }
    assert_eq!(
        said(&log),
        [
            "The rat bites you.",
            "You find a coin.",
            "The rat bites you."
        ]
    );
    // Another value or another colour is another line.
    let warned = bite().with_color(LogColor::Engine(EngineColor::Warning));
    log.clear();
    for line in [coins(2), coins(3), bite(), warned] {
        log.push(line);
    }
    assert_eq!(log.len(), 4);
}

#[test]
fn it_keeps_at_most_its_cap_the_oldest_dropped_first() {
    let mut log = MessageLog::new().with_cap(3);
    for n in 0..10 {
        log.push(coins(n));
        assert!(log.len() <= 3);
    }
    assert_eq!(
        said(&log),
        [
            "You find 7 coins.",
            "You find 8 coins.",
            "You find 9 coins."
        ]
    );
    log.set_cap(1);
    assert_eq!(said(&log), ["You find 9 coins."]);
    log.set_cap(0);
    log.push(bite());
    assert!(log.is_empty());
    assert_eq!(MessageLog::default().cap(), DEFAULT_CAP);
}

#[test]
fn text_given_is_shown_as_typed() {
    let mut log = MessageLog::new();
    log.push(
        LogLine::new("toy.log.say")
            .with_arg("who", "Mei")
            .with_arg("words", "{who} toy.log.rat {Confirm}"),
    );
    assert_eq!(said(&log), ["Mei says: {who} toy.log.rat {Confirm}"]);
}

#[test]
fn a_save_keeps_it_and_a_save_past_its_cap_is_cut() {
    let mut log = MessageLog::new().with_cap(5);
    log.set_turn(4);
    log.push(bite().with_color(LogColor::Palette("blood".to_owned())));
    log.push(coins(2).with_color(LogColor::Engine(EngineColor::Warning)));
    log.push(LogLine::new("toy.log.say").with_arg("who", "Mei"));
    let saved = ron::to_string(&log).unwrap();
    assert_eq!(ron::from_str::<MessageLog>(&saved).unwrap(), log);
    let cut: MessageLog = ron::from_str(&saved.replace("cap:5", "cap:1")).unwrap();
    assert_eq!(said(&cut), ["Mei says: {words}"]);
    // The saved form: a change here breaks players' saves (ADR-0254).
    let mut one = MessageLog::new().with_cap(2);
    one.push(bite());
    assert_eq!(
        ron::to_string(&one).unwrap(),
        "(cap:2,turn:0,entries:[(line:(key:\"toy.log.bites\",\
         args:[(\"foe\",Key(\"toy.log.rat\"))],color:None),turn:0,count:1)])"
    );
}

#[test]
fn only_the_current_turns_rows_are_current_and_the_newest_are_taken() {
    let ctx = toy::ctx();
    let mut log = MessageLog::new();
    log.set_turn(1);
    log.push(coins(2));
    log.set_turn(2);
    log.push(bite());
    let rows = log.newest_rows(&ctx, ctx.widths(), 9, 4);
    let plain: Vec<(String, bool)> = rows.iter().map(|r| (r.text.plain(), r.current)).collect();
    let expected = [
        ("2 coins.", false),
        ("The rat", true),
        ("bites", true),
        ("you.", true),
    ];
    assert_eq!(
        plain,
        expected.map(|(text, current)| (text.to_owned(), current))
    );
}

#[test]
fn a_palettes_colour_falls_back_to_bright() {
    let palette = toy::ctx().palette;
    let bright = palette.engine(EngineColor::Bright);
    let gone = LogColor::Palette("no_such_colour".to_owned());
    assert_eq!(gone.rgb(&palette), bright);
}
