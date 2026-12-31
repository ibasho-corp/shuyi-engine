//! The script's held and pointer steps as a game's `play.ron` plays them
//! (ticket 3472), on a screen of a slot with no words.

use std::fs;

use shuyi_cli::contract::Answer;
use shuyi_cli::contract::run::{self, RunInput, RunOutput};
use shuyi_cli::contract::session::{Headless, Session};
use shuyi_cli::contract::verify::{self, VerifyInput};
use shuyi_cli::frame_png::{Script, Shot};
use shuyi_cli::game::{GameArg, GameLang, GameOption, GameTools};
use shuyi_platform::harness::Harness;
use shuyi_platform::script::Step;
use shuyi_ui::frame::Rgb;
use shuyi_ui::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use shuyi_ui::frame::hit::WidgetKey;
use shuyi_ui::input::FrameInput;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks, Screen, Transition};

use crate::scratch;

/// Counts the frames Right is held, and opens a menu on a right click of
/// its one slot, which shows no text.
#[derive(Default)]
struct Bag {
    held: u32,
}

impl Screen<Toy> for Bag {
    fn name(&self) -> &'static str {
        "bag"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.held().contains(&Action::CursorRight) {
            self.held += 1;
        }
        let right = input.pointer().and_then(|p| p.secondary_clicked);
        if right.and_then(|hit| hit.item()) == Some(4) {
            return Transition::Push(Box::new(Menu));
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let black = Rgb::new(0, 0, 0);
        buf.fill_rect(buf.bounds(), Cell::new(' ', black, black));
        buf.print_fg(
            0,
            0,
            &format!("held {}", self.held),
            Rgb::new(255, 255, 255),
        );
        buf.hit(Rect::new(16, 32, 16, 16), WidgetKey(2), 4);
    }
}

struct Menu;

impl Screen<Toy> for Menu {
    fn name(&self) -> &'static str {
        "menu"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
}

struct Tools;

impl GameTools for Tools {
    fn frame_options(&self) -> &[GameOption] {
        &[]
    }

    fn frame(&self, _: &[GameArg], _: &Script, _: Option<u32>) -> Result<Shot, String> {
        Err("no picture".to_owned())
    }

    fn lang(&self) -> Result<GameLang, String> {
        Err("no language".to_owned())
    }

    fn session(&self, _: &[GameArg]) -> Result<Box<dyn Session>, String> {
        let game = Game::new(toy::ctx(), Box::new(Bag::default()), GameHooks::default());
        Ok(Box::new(Headless::new(Harness::new(game))))
    }
}

#[test]
fn a_scenario_holds_a_key_and_another_opens_a_menu_on_a_slot_with_no_text() {
    let dir = scratch("held-verify");
    let play = r#"(about: "A bag.", scenarios: [
        (
            name: "holds right",
            steps: [hold(keys: "Right", seconds: 0.5)],
            expect: [Holds("/frame", "held 30")],
        ),
        (
            name: "holds right across steps",
            steps: [down("Right"), wait(0.25), up("Right")],
            expect: [Holds("/frame", "held 15")],
        ),
        (
            name: "a slot's menu",
            steps: [click_hit(widget: 2, item: 4, right: true)],
            expect: [Is("/top_screen", "menu")],
        ),
    ])"#;
    fs::write(dir.join(verify::FILE), play).unwrap();
    let answer = verify::verify(&Tools, &dir, &VerifyInput::default());
    let output = answer.result.clone().unwrap();
    for scenario in &output.scenarios {
        assert!(scenario.passed, "{scenario:?}");
    }
    assert_eq!(output.scenarios.len(), 3);
    fs::remove_dir_all(&dir).unwrap();
}

fn run_of(steps: Vec<Step>) -> Answer<RunOutput> {
    let mut input = RunInput::default();
    input.script = Script::new(steps);
    run::run(&Tools, &input)
}

#[test]
fn a_click_on_no_hit_area_is_refused_with_what_is_there() {
    let answer = run_of(vec![Step::ClickHit {
        widget: 7,
        item: 0,
        right: false,
        double: false,
    }]);
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    let error = answer.error.unwrap();
    assert!(error.contains("2:4"), "{error}");
}

#[test]
fn a_key_left_down_is_let_go_and_the_answer_says_it() {
    let answer = run_of(vec![Step::Down("Right".to_owned()), Step::Wait(0.1)]);
    assert!(answer.ok, "{answer:?}");
    assert!(
        answer.limits.iter().any(|limit| limit.contains("Right")),
        "{:?}",
        answer.limits
    );
}
