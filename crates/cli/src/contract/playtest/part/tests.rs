//! `playtest --part`: the cut, and what a part plays, keeps and answers.

use proptest::prelude::*;
use shuyi_core::bots::playtest::Tries;

use super::PlaytestPart;
use crate::contract::fake::{Fake, FakePlaytest};
use crate::contract::playtest::{
    MAX_TRIES, PlaytestInput, PlaytestOutput, kept, parse_args, playtest, text,
};
use crate::contract::{Answer, codes};

fn part(text: &str) -> PlaytestPart {
    text.parse().unwrap()
}

proptest! {
    /// Every seed of the run is in one part, in order, and no part has
    /// two tries more than another.
    #[test]
    fn the_parts_seeds_are_the_runs_each_once(
        count in 1..=MAX_TRIES,
        seed in 0..=u64::MAX - u64::from(MAX_TRIES),
        cut in 0..300_u32,
    ) {
        let of = 1 + cut % count;
        let run = Tries::new(count).with_seed(seed).with_turns(7);
        let shares: Vec<Tries> = (1..=of)
            .map(|nth| PlaytestPart { nth, of }.share(&run).unwrap())
            .collect();
        prop_assert!(shares.iter().flat_map(Tries::seeds).eq(run.seeds()));
        prop_assert!(shares.iter().all(|s| s.turns == 7));
        let sizes = shares.iter().map(|s| s.count);
        prop_assert!(sizes.clone().max().unwrap() - sizes.min().unwrap() <= 1);
    }
}

#[test]
fn a_part_reads_as_it_is_written() {
    assert_eq!(part("2/3"), PlaytestPart { nth: 2, of: 3 });
    assert_eq!(part("2/3").to_string(), "2/3");
    for bad in ["", "2", "/3", "2/", "2/3/4", "a/3", "-1/3"] {
        assert_eq!(
            bad.parse::<PlaytestPart>().unwrap_err(),
            format!("not a part, such as 2/3: {bad}")
        );
    }
    let json = serde_json::json!("2/3");
    assert_eq!(serde_json::to_value(part("2/3")).unwrap(), json);
    let read = serde_json::from_value::<PlaytestPart>(json).unwrap();
    assert_eq!(read, part("2/3"));
    assert!(serde_json::from_str::<PlaytestPart>("\"2\"").is_err());
    let given = |value: &[&str]| {
        let flag = ["--part"].iter().chain(value);
        let args: Vec<String> = flag.map(|a| (*a).to_owned()).collect();
        parse_args(&args, &[]).map(|parsed| parsed.input.part)
    };
    assert_eq!(given(&["2/3"]), Ok(Some(part("2/3"))));
    assert_eq!(given(&[]), Err("--part needs a value".to_owned()));
    let error = "--part: not a part, such as 2/3: 2";
    assert_eq!(given(&["2"]), Err(error.to_owned()));
}

/// `game`'s ten tries from seed 5, cut to `cut`, with `more`.
fn played(
    game: &Fake,
    cut: &str,
    more: impl FnOnce(&mut PlaytestInput),
) -> Answer<Vec<PlaytestOutput>> {
    let mut input = PlaytestInput {
        tries: Some(10),
        seed: Some(5),
        part: Some(part(cut)),
        ..PlaytestInput::default()
    };
    more(&mut input);
    playtest(game, &input)
}

#[test]
fn a_part_that_cant_be_played_is_refused() {
    let refused = |cut: &str, more: fn(&mut PlaytestInput)| {
        let answer = played(&Fake::default(), cut, more);
        assert_eq!(answer.code.as_deref(), Some(codes::WRONG_ARGUMENTS.0));
        answer.error.unwrap()
    };
    assert_eq!(refused("0/3", |_| {}), "part: 1/3 to 3/3, not 0/3");
    assert_eq!(refused("4/3", |_| {}), "part: 1/3 to 3/3, not 4/3");
    assert_eq!(
        refused("1/11", |_| {}),
        "part: 10 tries can't be cut into 11 parts"
    );
    assert_eq!(
        refused("1/2", |i| i.time = Some(60)),
        "part: a part plays all its tries, so leave out time"
    );
    // As many parts as tries is one each.
    let last = played(&Fake::default(), "10/10", |_| {}).result.unwrap();
    assert_eq!(last[0].tries_played, 1);
}

#[test]
fn a_part_plays_its_seeds_of_the_whole_runs_plan_and_keeps_no_record() {
    let game = Fake::default();
    let outputs = played(&game, "2/3", |_| {}).result.unwrap();
    // 10 tries from seed 5 are 5–8, 9–11 and 12–14.
    for entrant in &outputs[0].entrants {
        let seeds: Vec<u64> = entrant.tries.iter().map(|t| t.seed).collect();
        assert_eq!(seeds, [9, 10, 11]);
        assert!(entrant.tries.iter().all(|t| t.record.is_none()));
        assert!(entrant.tries.iter().all(|t| t.commands > 0));
    }
    let planned = game.planned.lock().unwrap();
    let plan = planned.last().unwrap();
    assert_eq!(
        (plan.tries, plan.seed, plan.part),
        (Some(10), Some(5), None)
    );
}

#[test]
fn a_part_passes_under_a_floor_and_is_kept_in_no_history() {
    let game = Fake {
        playtest: Ok(FakePlaytest {
            stages: vec!["hard".to_owned()],
            ..FakePlaytest::default()
        }),
        ..Fake::default()
    };
    let dir = std::env::temp_dir().join(format!("shuyi-part-{}", std::process::id()));
    let input = PlaytestInput {
        tries: Some(10),
        seed: Some(5),
        part: Some(part("2/3")),
        history: Some("kept".to_owned()),
        ..PlaytestInput::default()
    };
    let answer = kept(&game, &dir, &input);
    assert_eq!(answer.exit_code(), 0, "{:?}", answer.error);
    assert!(!dir.exists());
    let outputs = answer.result.unwrap();
    assert!(outputs[0].report.blocked);
    let asked = outputs[0].asked.as_ref().unwrap();
    assert_eq!((asked.seed, asked.tries), (9, 3));
    assert_eq!(asked.part, Some(part("2/3")));
    let says = "part 2/3 · 3 tries from seed 9 · --merge judges the run\n";
    assert!(text(&outputs).ends_with(says), "{}", text(&outputs));
    // The whole run is under it, and says no part.
    let whole = PlaytestInput {
        part: None,
        no_history: true,
        ..input
    };
    let whole = kept(&game, &dir, &whole);
    assert_eq!(whole.exit_code(), 1);
    assert!(!text(&whole.result.unwrap()).contains("part "));
}
