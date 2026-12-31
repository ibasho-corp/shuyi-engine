//! The held, pointer and wheel steps: their forms, checks and plans, and
//! what a screen hears when the Harness plays them.

use alloc::rc::Rc;
use core::cell::RefCell;

use shuyi_ui::RawInputEvent;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::Rgb;
use shuyi_ui::frame::glyph_buffer::Cell;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::WidgetKey;
use shuyi_ui::input::{Button, Chord, CursorShape, FrameInput, Key, PadKind};
use shuyi_ui::toy::tick::DotStage;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks, Screen, Transition};

use super::plan::{self, At, ClickAt};
use super::*;
use crate::harness::Harness;

/// What one update saw.
#[derive(Debug, Clone, Default, PartialEq)]
struct Seen {
    held: Vec<Action>,
    at: Option<(i32, i32)>,
    /// Pressed this frame, held after it, and let go in it.
    button: (bool, bool, bool),
    secondary: Option<u32>,
    wheel: i32,
    clicked: Option<u32>,
    double: bool,
}

/// A screen of one row of words and two items with none, recording what
/// each update hears.
struct Recorder(Rc<RefCell<Vec<Seen>>>);

impl Screen<Toy> for Recorder {
    fn name(&self) -> &'static str {
        "recorder"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let pointer = input.pointer();
        if pointer.is_some_and(|p| p.pressed) {
            ctx.set_cursor(CursorShape::Grab);
        }
        self.0.borrow_mut().push(Seen {
            held: input.held().to_vec(),
            at: pointer.map(|p| p.at),
            button: pointer.map_or((false, false, false), |p| {
                (p.pressed, p.down_at.is_some() && !p.released, p.released)
            }),
            secondary: pointer
                .and_then(|p| p.secondary_clicked)
                .and_then(|h| h.item()),
            wheel: pointer.map_or(0, |p| p.wheel),
            clicked: pointer.and_then(|p| p.clicked).and_then(|h| h.item()),
            double: pointer.is_some_and(|p| p.double_clicked.is_some()),
        });
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let white = Rgb::new(255, 255, 255);
        buf.print_fg(2, 1, "Start", white);
        buf.hit(Rect::new(80, 48, 16, 16), WidgetKey(3), 1);
        buf.hit(Rect::new(112, 48, 16, 16), WidgetKey(3), 2);
    }
}

type Log = Rc<RefCell<Vec<Seen>>>;

fn recorder() -> (Harness<Toy>, Log) {
    let log: Log = Rc::default();
    let game = Game::new(
        toy::ctx(),
        Box::new(Recorder(log.clone())),
        GameHooks::default(),
    );
    (Harness::new(game), log)
}

fn play(steps: Vec<Step>) -> (Vec<Seen>, Harness<Toy>) {
    let (mut h, log) = recorder();
    Script::new(steps).play(&mut h);
    let seen = log.borrow().clone();
    (seen, h)
}

fn down(script: &str) -> Step {
    Step::Down(script.to_owned())
}

fn up(script: &str) -> Step {
    Step::Up(script.to_owned())
}

fn hold(keys: &str, pad: &str, act: &str, seconds: f32) -> Step {
    Step::Hold {
        keys: keys.to_owned(),
        pad: pad.to_owned(),
        act: act.to_owned(),
        seconds,
    }
}

fn click(x: i32, y: i32, right: bool, double: bool) -> Step {
    Step::Click {
        x,
        y,
        right,
        double,
    }
}

fn click_hit(widget: u16, item: u32, right: bool, double: bool) -> Step {
    Step::ClickHit {
        widget,
        item,
        right,
        double,
    }
}

/// How many updates held `action`.
fn frames_holding(seen: &[Seen], action: Action) -> usize {
    seen.iter().filter(|s| s.held.contains(&action)).count()
}

#[test]
fn a_key_stays_down_across_steps_until_let_go() {
    let (seen, _) = play(vec![down("Right"), Step::Wait(0.5), up("Right")]);
    assert_eq!(seen.len(), 31);
    assert_eq!(frames_holding(&seen, Action::CursorRight), 30);
    assert_eq!(seen[30].held, []);
}

#[test]
fn with_two_held_the_one_not_let_go_stays_held() {
    let (seen, _) = play(vec![
        down("Right"),
        Step::ActDown("Confirm".to_owned()),
        Step::Wait(0.1),
        up("Right"),
        Step::Wait(0.1),
    ]);
    let both = &seen[5];
    assert!(both.held.contains(&Action::CursorRight) && both.held.contains(&Action::Confirm));
    assert_eq!(seen[6].held, [Action::Confirm]);
    assert_eq!(frames_holding(&seen, Action::Confirm), 12);
    assert_eq!(frames_holding(&seen, Action::CursorRight), 6);
    // The script's end lets Confirm go in one frame more.
    assert!(seen.last().is_some_and(|s| s.held.is_empty()));
    assert_eq!(seen.len(), 13);
}

#[test]
fn a_hold_is_that_long_whether_keys_pad_or_action() {
    for step in [
        hold("Right", "", "", 0.5),
        hold("", "DpadRight", "", 0.5),
        hold("", "", "CursorRight", 0.5),
    ] {
        let (seen, _) = play(vec![step.clone()]);
        assert_eq!(seen.len(), 31, "{step}");
        assert_eq!(frames_holding(&seen, Action::CursorRight), 30, "{step}");
    }
    // At least one frame, however short.
    let (seen, _) = play(vec![hold("Right", "", "", 0.0)]);
    assert_eq!(seen.len(), 2);
}

#[test]
fn a_pad_button_held_is_let_go() {
    let (seen, _) = play(vec![
        Step::PadDown("DpadRight".to_owned()),
        Step::Wait(0.1),
        Step::PadUp("DpadRight".to_owned()),
    ]);
    assert_eq!(frames_holding(&seen, Action::CursorRight), 6);
}

#[test]
fn an_action_held_a_second_steps_a_tick_game_sixty_times_with_it_held() {
    let game = Game::new(toy::ctx(), Box::new(DotStage::new()), GameHooks::default());
    let mut h = Harness::new(game);
    Script::new(vec![hold("", "", "CursorRight", 1.0)]).play(&mut h);
    let stage = h.screen::<DotStage>().unwrap();
    let held = stage
        .record()
        .inputs()
        .filter(|i| i.seats.first().is_some_and(|s| !s.held.is_empty()))
        .count();
    assert_eq!(held, 60);
    assert!(stage.dot.x > 0);
}

#[test]
fn a_drag_is_a_press_held_while_the_pointer_moves() {
    let (seen, _) = play(vec![
        Step::Point { x: 10, y: 20 },
        Step::PointerDown,
        Step::Point { x: 50, y: 20 },
        Step::Point { x: 90, y: 20 },
        Step::PointerUp,
    ]);
    let drag: Vec<_> = seen
        .iter()
        .map(|s| (s.at, s.button.1, s.button.2))
        .collect();
    assert_eq!(
        drag,
        [
            (Some((10, 20)), false, false),
            (Some((10, 20)), true, false),
            (Some((50, 20)), true, false),
            (Some((90, 20)), true, false),
            (Some((90, 20)), false, true),
        ]
    );
}

#[test]
fn a_press_left_down_is_let_go_at_the_end() {
    let (seen, _) = play(vec![Step::Point { x: 10, y: 20 }, Step::PointerDown]);
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[2].button, (false, false, true));
}

#[test]
fn clicks_reach_places_words_and_items_with_the_right_button_and_twice() {
    let (seen, h) = play(vec![
        click(88, 56, false, false),
        click_hit(3, 2, true, false),
    ]);
    assert_eq!(seen.iter().filter(|s| s.clicked == Some(1)).count(), 1);
    assert_eq!(seen.iter().filter(|s| s.secondary == Some(2)).count(), 1);
    assert_eq!(h.frame_count(), 6);
    let (seen, h) = play(vec![click_hit(3, 1, false, true)]);
    assert!(seen.iter().any(|s| s.double));
    assert_eq!(h.frame_count(), 5);
    // The pointer is there already: no move.
    let (_, h) = play(vec![
        click(88, 56, false, false),
        click(88, 56, false, false),
    ]);
    assert_eq!(h.frame_count(), 5);
    let (seen, h) = play(vec![Step::ClickText {
        text: "Start".to_owned(),
        right: false,
        double: false,
    }]);
    let (cw, ch) = h.game().buffer().spec().cell_px();
    assert_eq!(seen[0].at, Some((2 * cw + cw / 2, ch + ch / 2)));
    assert_eq!(seen.iter().filter(|s| s.button.0).count(), 1);
}

#[test]
fn the_wheel_and_leaving_reach_the_screen() {
    let (seen, _) = play(vec![
        Step::Point { x: 10, y: 20 },
        Step::Wheel(-2),
        Step::LeavePointer,
    ]);
    assert_eq!(seen[1].wheel, -2);
    assert_eq!(seen[2].at, None);
}

#[test]
fn what_a_held_step_leaves_goes_with_a_crank_and_a_drop_too() {
    let (seen, _) = play(vec![down("Right"), Step::Crank(1.0), up("Right")]);
    assert!(seen[0].held.contains(&Action::CursorRight), "{seen:?}");
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let (seen, _) = play(vec![down("Right"), Step::Drop(file.to_owned())]);
    assert!(seen[0].held.contains(&Action::CursorRight), "{seen:?}");
}

#[test]
fn a_script_that_stops_lets_go_of_what_it_holds() {
    let (mut h, log) = recorder();
    let missing = Script::new(vec![
        down("Right"),
        Step::Wait(0.1),
        click_hit(9, 9, false, false),
    ]);
    let error = missing.try_play(&mut h).unwrap_err();
    assert!(
        error.starts_with("step 3: click_hit: no hit area of widget 9 item 9"),
        "{error}"
    );
    assert!(
        error.contains("3:1 at 80,48 16x16; 3:2 at 112,48 16x16"),
        "{error}"
    );
    assert!(log.borrow().last().is_some_and(|s| s.held.is_empty()));
    // What waited for the click goes with no click, and is let go.
    let (mut h, log) = recorder();
    let script = Script::new(vec![
        down("Right"),
        Step::ClickText {
            text: "Nowhere".to_owned(),
            right: false,
            double: false,
        },
    ]);
    let error = script.try_play(&mut h).unwrap_err();
    assert_eq!(
        error,
        "step 2: click_text: \"Nowhere\" isn't shown at frame 0"
    );
    let held: Vec<bool> = log.borrow().iter().map(|s| !s.held.is_empty()).collect();
    assert_eq!(held, [true, false]);
}

#[test]
fn a_pointer_outside_the_console_is_refused_when_it_plays() {
    let (mut h, _) = recorder();
    let (w, height) = h.game().buffer().spec().px();
    for step in [Step::Point { x: w, y: 0 }, click(0, height, false, false)] {
        let error = Script::new(vec![step]).try_play(&mut h).unwrap_err();
        assert!(
            error.contains(&format!("outside the {w}x{height} console")),
            "{error}"
        );
    }
    assert_eq!(h.frame_count(), 0);
}

#[test]
fn what_cannot_be_played_says_what_to_write() {
    for (step, said) in [
        (
            up("Right"),
            "up: Right isn't down; write {\"down\": \"Right\"}",
        ),
        (Step::PadUp("South".to_owned()), "pad_up: South isn't down"),
        (
            Step::ActUp("Confirm".to_owned()),
            "act_up: Confirm isn't down",
        ),
        (Step::PointerUp, "write \"pointer_down\" before it"),
        (
            Step::PadDown("Souht".to_owned()),
            "unknown button \"Souht\"",
        ),
        (down("Nope"), "down:"),
        (down(" "), "down: nothing named"),
        (hold("", "", "", 1.0), "name one of keys, pad and act"),
        (
            hold("Right", "South", "", 1.0),
            "name one of keys, pad and act",
        ),
        (hold("Right", "", "", -1.0), "is not a number of seconds"),
        (hold("", "Souht", "", 1.0), "unknown button"),
        (
            Step::Point { x: -1, y: 0 },
            "point: (-1, 0) is outside the console",
        ),
        (click(0, -1, false, false), "click: (0, -1) is outside"),
        (
            Step::ClickText {
                text: String::new(),
                right: false,
                double: false,
            },
            "click_text: nothing named",
        ),
    ] {
        let error = Script::new(vec![step]).check().unwrap_err();
        assert!(
            error.starts_with("step 1: ") && error.contains(said),
            "{error}"
        );
    }
    let error = Script::new(vec![hold("Right", "", "", 4000.0)]);
    assert!(
        check_waits(&error.steps, 1800.0)
            .unwrap_err()
            .contains("hold: at most")
    );
}

#[test]
fn what_is_left_down_is_named() {
    assert_eq!(
        still_down(&[
            down("Right Up"),
            Step::PadDown("South".to_owned()),
            Step::ActDown("Confirm".to_owned()),
            Step::PointerDown,
            up("Up"),
        ]),
        ["Right", "South", "Confirm", "the pointer"]
    );
    let none = Vec::<String>::new();
    assert_eq!(still_down(&[down("Right"), up("Right")]), none);
    assert_eq!(still_down(&[up("Right")]), none);
}

#[test]
fn every_form_reads_back_and_ron_writes_it_as_displayed() {
    let steps = vec![
        down("Right"),
        up("Right"),
        Step::PadDown("South".to_owned()),
        Step::PadUp("South".to_owned()),
        Step::ActDown("Confirm".to_owned()),
        Step::ActUp("Confirm".to_owned()),
        hold("Right", "", "", 0.5),
        hold("", "South", "", 0.5),
        hold("", "", "Confirm", 0.5),
        Step::Point { x: 1, y: 2 },
        click(1, 2, false, false),
        click(1, 2, true, false),
        click(1, 2, false, true),
        click(1, 2, true, true),
        Step::ClickText {
            text: "Start".to_owned(),
            right: false,
            double: false,
        },
        click_hit(0, 3, true, false),
        Step::Wheel(-1),
        Step::LeavePointer,
        Step::PointerDown,
        Step::PointerUp,
    ];
    for step in &steps {
        let json = serde_json::to_string(step).unwrap();
        assert_eq!(
            &serde_json::from_str::<Step>(&json).unwrap(),
            step,
            "{json}"
        );
        let written = step.to_string();
        assert_eq!(&ron::from_str::<Step>(&written).unwrap(), step, "{written}");
    }
    assert_eq!(
        serde_json::to_string(&steps[2]).unwrap(),
        r#"{"pad_down":"South"}"#
    );
    assert_eq!(
        serde_json::to_string(&steps[6]).unwrap(),
        r#"{"hold":{"keys":"Right","seconds":0.5}}"#
    );
    assert_eq!(
        serde_json::to_string(&Step::LeavePointer).unwrap(),
        r#""leave_pointer""#
    );
    assert!(steps.iter().all(|s| !s.changes_with_no_frame()));
}

#[test]
fn a_plan_adds_what_is_held_to_the_next_frame() {
    let plan = frames(
        &[down("Right"), Step::Wait(0.05), up("Right")],
        &keymap(),
        PadKind::default(),
    )
    .unwrap();
    let right = Chord::parse("Right").unwrap();
    assert_eq!(
        plan,
        [
            Planned::Events(vec![RawInputEvent::Down(right)]),
            Planned::Idle(2),
            Planned::Events(vec![RawInputEvent::Up(right.key)]),
        ]
    );
}

#[test]
fn the_harness_clicks_and_points_at_an_item_s_middle() {
    let (mut h, log) = recorder();
    h.point_hit(WidgetKey(3), 2);
    assert_eq!(log.borrow().last().unwrap().at, Some((120, 56)));
    h.click_hit(WidgetKey(3), 1);
    let seen = log.borrow().clone();
    assert_eq!(seen.last().unwrap().at, Some((88, 56)));
    assert!(seen.iter().any(|s| s.clicked == Some(1)));
}

/// A second script starts where the first left the pointer: no move.
#[test]
fn a_script_knows_where_the_one_before_left_the_pointer() {
    let (mut h, _) = recorder();
    Script::new(vec![click(88, 56, false, false)]).play(&mut h);
    assert_eq!(h.frame_count(), 3);
    Script::new(vec![click(88, 56, false, false)]).play(&mut h);
    assert_eq!(h.frame_count(), 5);
    // And where one took it off the window: a move again.
    Script::new(vec![Step::LeavePointer]).play(&mut h);
    Script::new(vec![click(88, 56, false, false)]).play(&mut h);
    assert_eq!(h.frame_count(), 9);
}

#[test]
fn each_frame_of_a_script_is_seen_once() {
    for steps in [
        vec![Step::Keys("Enter".to_owned()), Step::Wait(0.1)],
        vec![down("Right"), Step::Wait(0.1), up("Right")],
    ] {
        let (mut h, _) = recorder();
        let mut seen = 0;
        Script::new(steps).play_each(&mut h, &mut |_| seen += 1);
        assert_eq!(seen, h.frame_count());
    }
}

/// Keys held by separate steps are all down, and a press of the pointer
/// drops none of them; the end lets every one go.
#[test]
fn two_holds_and_a_press_are_all_let_go_at_the_end() {
    let (seen, _) = play(vec![
        down("Right"),
        down("Left"),
        Step::Wait(0.1),
        Step::Point { x: 10, y: 20 },
        Step::PointerDown,
        Step::Wait(0.1),
    ]);
    let held = &seen[seen.len() - 2];
    assert_eq!(held.held.len(), 2, "{held:?}");
    assert!(held.button.1, "{held:?}");
    let last = seen.last().unwrap();
    assert!(last.held.is_empty(), "{last:?}");
    assert!(last.button.2, "{last:?}");
}

#[test]
fn a_miss_lists_forty_areas_and_counts_the_rest() {
    let black = Rgb::new(0, 0, 0);
    for (areas, more) in [(40, None), (41, Some("and 1 more"))] {
        let mut buf = GlyphBuffer::new(80, 25, Cell::new(' ', black, black));
        for item in 0..areas {
            buf.hit(Rect::new(0, 0, 8, 8), WidgetKey(1), item);
        }
        let at = ClickAt {
            at: At::Hit(WidgetKey(9), 0),
            right: false,
            double: false,
            lead: Vec::new(),
        };
        let error = at.hit_in(&buf).unwrap_err();
        assert_eq!(error.contains("more"), more.is_some(), "{error}");
        assert!(more.is_none_or(|more| error.ends_with(more)), "{error}");
    }
}

#[cfg(feature = "link")]
#[test]
fn what_is_tracked_as_down_is_what_no_later_event_let_go() {
    let chord = Chord::plain(Key::Right);
    let pad = PadKind::Generic;
    let id = 0;
    let mut held = Vec::new();
    plan::track(
        &mut held,
        &[
            RawInputEvent::Down(chord),
            RawInputEvent::PadDown(Button::South, pad, id),
            RawInputEvent::PointerDown,
        ],
    );
    assert_eq!(
        held,
        [
            RawInputEvent::Up(Key::Right),
            RawInputEvent::PadUp(Button::South, id),
            RawInputEvent::PointerUp,
        ]
    );
    plan::track(&mut held, &[RawInputEvent::Up(Key::Right)]);
    plan::track(&mut held, &[RawInputEvent::PointerUp]);
    assert_eq!(held, [RawInputEvent::PadUp(Button::South, id)]);
    plan::track(&mut held, &[RawInputEvent::PadUp(Button::South, id)]);
    assert!(held.is_empty(), "{held:?}");
}
