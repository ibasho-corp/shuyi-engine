//! The backlog over a scene with a choice (lines kept in order, jumps back
//! and forward, a reply asked again), and over any sequence of calls.

use proptest::prelude::*;
use shuyi_assets::dialogue::{NoDirective, Present, parse_dlg};

use super::*;
use crate::dialogue::{DialoguePlayer, Plain};

type Player = DialoguePlayer<Plain>;

/// `a`, `b`, a choice of `x` (answered `rx`) or `y` (answered `ry`), `c`.
const TALK: &str = "\
@scene talk
> a
> b
@choice
* plain: x
  > rx
* wry: y
  > ry
@endchoice
> c
@end
";

fn start() -> Player {
    let (scenes, errors) = parse_dlg::<NoDirective>("t.dlg", TALK);
    assert!(errors.is_empty(), "{errors:?}");
    DialoguePlayer::new(&scenes[0].scene, Plain, &Present::Everyone)
}

fn text(player: &Player) -> String {
    player.current().text.unwrap_or_default().into_owned()
}

/// Each line kept: a text box's text, or `> ` and a reply's.
fn texts(log: &Backlog<Player>) -> Vec<String> {
    let line = |s: &Seen<Player>| match s.reply {
        Some(i) => format!("> {}", s.player.current().choices.unwrap()[i]),
        None => text(&s.player),
    };
    log.seen().iter().map(line).collect()
}

/// The whole scene read, reply `option` picked.
fn read_all(option: usize) -> Backlog<Player> {
    let mut log = Backlog::new();
    let mut p = start();
    log.reached(&p, None);
    p.advance();
    log.reached(&p, None);
    p.advance();
    log.replied(&p, option, None);
    p.choose(option);
    log.reached(&p, None);
    p.advance();
    log.reached(&p, None);
    log
}

#[test]
fn every_line_is_kept_in_order_with_the_reply() {
    let empty = Backlog::<Player>::default();
    assert!(empty.is_empty());
    assert_eq!((empty.at(), empty.latest()), (0, 0));
    let log = read_all(1);
    assert!(!log.is_empty());
    assert_eq!(texts(&log), ["a", "b", "> y", "ry", "c"]);
    assert_eq!((log.at(), log.latest()), (4, 4));
}

#[test]
fn reading_on_after_a_jump_back_goes_through_the_lines_kept() {
    let mut log = Backlog::new();
    let mut p = start();
    log.reached(&p, None);
    p.advance();
    log.reached(&p, None);
    let mut p = log.jump(0).unwrap().player;
    assert_eq!(text(&p), "a");
    assert_eq!((log.at(), log.latest()), (0, 1));
    p.advance();
    log.reached(&p, None);
    assert_eq!(texts(&log), ["a", "b"]);
    assert_eq!(log.at(), 1);
}

#[test]
fn a_jump_back_past_a_reply_forgets_it_and_the_lines_after() {
    let mut log = read_all(0);
    log.jump(0).unwrap();
    assert_eq!(texts(&log), ["a", "b"]);
    assert_eq!(log.at(), 0);
    // Forward again, as far as the line the reply answers.
    let mut p = log.jump(1).unwrap().player;
    assert_eq!(text(&p), "b");
    assert_eq!(log.at(), 1);
    // The choice is asked again, and another answer kept.
    p.advance();
    assert!(p.is_choosing());
    log.replied(&p, 1, None);
    p.choose(1);
    log.reached(&p, None);
    assert_eq!(texts(&log), ["a", "b", "> y", "ry"]);
    assert_eq!(log.at(), 3);
}

#[test]
fn a_jump_after_the_reply_keeps_it() {
    let mut log = read_all(0);
    assert_eq!(text(&log.jump(3).unwrap().player), "rx");
    assert_eq!(texts(&log), ["a", "b", "> x", "rx", "c"]);
    assert_eq!(log.at(), 3);
}

#[test]
fn a_jump_to_a_reply_opens_its_choice_on_the_line_it_answers() {
    let mut log = read_all(0);
    let choice = log.jump(2).unwrap();
    assert!(choice.player.is_choosing());
    assert_eq!(texts(&log), ["a", "b"]);
    assert_eq!(log.at(), 1);
}

#[test]
fn a_reply_after_a_skip_keeps_the_lines_read_before() {
    let mut log = read_all(0);
    let mut p = log.jump(0).unwrap().player;
    p.skip_to_choice();
    log.replied(&p, 1, None);
    assert_eq!(texts(&log), ["a", "b", "> y"]);
    assert_eq!(log.at(), 2);
}

#[test]
fn each_line_keeps_the_music_playing_there() {
    let rain = MusicLine::Cue("rain".into());
    let mut log = Backlog::new();
    let mut p = start();
    log.reached(&p, None);
    p.advance();
    log.reached(&p, Some(rain.clone()));
    p.advance();
    log.replied(&p, 0, Some(rain.clone()));
    let music: Vec<_> = log.seen().iter().map(|s| s.music.clone()).collect();
    assert_eq!(music, [None, Some(rain.clone()), Some(rain)]);
}

#[test]
fn a_jump_to_no_line_changes_nothing() {
    let mut log = read_all(0);
    let before = log.clone();
    assert_eq!(log.jump(5), None);
    assert_eq!(log, before);
    assert_eq!(Backlog::<Player>::new().jump(0), None);
}

#[derive(Debug, Clone, Copy)]
enum Call {
    Reached,
    Replied(usize),
    Jump(usize),
}

fn call() -> impl Strategy<Value = Call> {
    prop_oneof![
        3 => Just(Call::Reached),
        1 => (0..3_usize).prop_map(Call::Replied),
        2 => (0..12_usize).prop_map(Call::Jump),
    ]
}

proptest! {
    #[test]
    fn no_reply_is_ever_past_the_line_on_screen(
        calls in proptest::collection::vec(call(), 0..40),
    ) {
        let mut log = Backlog::new();
        for (n, call) in calls.into_iter().enumerate() {
            match call {
                Call::Reached => log.reached(&n, None),
                Call::Replied(option) => log.replied(&n, option, None),
                Call::Jump(i) => {
                    let line = log.seen().get(i).cloned();
                    prop_assert_eq!(log.jump(i), line);
                }
            }
            prop_assert!(log.at() <= log.latest());
            prop_assert!(log.seen().iter().skip(log.at() + 1).all(|s| s.reply.is_none()));
            // Oldest first, each kept once.
            prop_assert!(log.seen().is_sorted_by(|a, b| a.player < b.player));
        }
    }
}
