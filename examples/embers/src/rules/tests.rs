use super::*;

/// A fire with `embers` to spend.
fn with(embers: BigNum) -> Hearth {
    Hearth {
        embers,
        ..Hearth::default()
    }
}

/// A fire with five of each maker, bellows and coals.
fn burning() -> Hearth {
    Hearth {
        count: [BigNum::new(5); 4],
        bellows: 2,
        coals: BigNum::new(6),
        ..Hearth::default()
    }
}

#[test]
fn each_maker_makes_the_one_before_it_once_a_second() {
    let mut hearth = burning();
    assert_eq!(hearth.apply(&Command::Advance(SECOND - 1)), Ok(vec![]));
    assert_eq!(hearth.count, burning().count, "no second has passed");
    hearth.apply(&Command::Advance(1)).unwrap();
    // 5 matches, twice doubled, seven times as hot.
    assert_eq!(hearth.made, BigNum::new(140));
    assert_eq!(hearth.count, [10, 10, 10, 5].map(BigNum::new));
    assert_eq!(hearth.seconds, 1);
}

#[test]
fn time_in_one_command_or_in_many_gives_the_same_fire() {
    let mut whole = burning();
    whole.apply(&Command::Advance(100_000)).unwrap();
    let mut parts = burning();
    for steps in [1, 59, 30_000, 7, 69_933] {
        parts.apply(&Command::Advance(steps)).unwrap();
    }
    assert_eq!(whole, parts);
    assert!(whole.made.to_i64() > Some(1_000_000_000_000));
}

#[test]
fn a_maker_costs_more_each_time_and_one_too_dear_is_refused() {
    let mut hearth = with(BigNum::new(25));
    let buy = Command::Buy(Maker::Match);
    assert_eq!(hearth.apply(&buy), Ok(vec![Event::Bought]));
    assert_eq!(hearth.apply(&buy), Ok(vec![Event::Bought]));
    assert_eq!(hearth.embers, BigNum::ZERO);
    assert_eq!(
        hearth.price(Maker::Match),
        BigNum::new(225).times_ten_to(-1)
    );
    let before = hearth.clone();
    assert_eq!(hearth.apply(&buy), Err(Refused::TooDear));
    assert_eq!(hearth.apply(&Command::Bellows), Err(Refused::TooDear));
    assert_eq!(hearth, before);
    hearth.apply(&Command::Stoke).unwrap();
    assert_eq!(hearth.embers, BigNum::ONE);
}

#[test]
fn banking_starts_again_and_keeps_the_coals() {
    let mut hearth = burning();
    hearth.made = BigNum::new(999_999_999);
    assert_eq!(hearth.apply(&Command::Bank), Err(Refused::TooSmall));
    hearth.made = BigNum::new(2_000_000_000_000);
    let gain = BigNum::new(27);
    assert_eq!(hearth.apply(&Command::Bank), Ok(vec![Event::Banked(gain)]));
    let fresh = Hearth {
        coals: BigNum::new(33),
        banked: 1,
        ..Hearth::default()
    };
    assert_eq!(hearth, fresh);
}

#[test]
fn a_fire_goes_on_past_what_an_i64_holds() {
    let mut hearth = with(BigNum::new(1).times_ten_to(300));
    hearth.count[0] = BigNum::new(1).times_ten_to(303);
    hearth.apply(&Command::Advance(SECOND)).unwrap();
    assert_eq!(hearth.made.to_string(), "1e303");
    assert!(hearth.check(&Command::Buy(Maker::Furnace)).is_ok());
}

#[test]
fn bellows_double_every_match_and_cost_more_each_time() {
    let mut hearth = with(BigNum::new(5_200));
    hearth.count[0] = BigNum::new(3);
    assert_eq!(hearth.bellows_price(), BigNum::new(200));
    hearth.apply(&Command::Bellows).unwrap();
    assert_eq!(hearth.rate(), BigNum::new(6));
    assert_eq!(hearth.bellows_price(), BigNum::new(5_000));
}

#[test]
fn banking_keeps_the_part_of_a_second_gone_by() {
    let mut hearth = burning();
    hearth.made = BigNum::new(1_000_000_000);
    hearth.apply(&Command::Advance(SECOND - 1)).unwrap();
    hearth.apply(&Command::Bank).unwrap();
    hearth.apply(&Command::Advance(1)).unwrap();
    assert_eq!(hearth.seconds, 1);
}

#[test]
fn the_legal_commands_are_those_the_fire_takes() {
    let wait = Command::Advance(SECOND);
    let mut hearth = with(BigNum::ZERO);
    assert_eq!(hearth.legal_commands(), [wait, Command::Stoke]);
    hearth.embers = BigNum::new(1_000);
    hearth.made = BigNum::new(1_000_000_000);
    let buys = [Maker::Match, Maker::Campfire].map(Command::Buy);
    let [first, second] = buys;
    let all = [
        wait,
        Command::Stoke,
        first,
        second,
        Command::Bellows,
        Command::Bank,
    ];
    assert_eq!(hearth.legal_commands(), all);
}

#[test]
fn two_advances_in_a_row_are_one_if_it_holds_them() {
    let advance = Command::Advance;
    assert_eq!(merge(&advance(7), &advance(5)), Some(advance(12)));
    assert_eq!(merge(&advance(u32::MAX), &advance(1)), None);
    assert_eq!(merge(&advance(7), &Command::Stoke), None);
    assert_eq!(merge(&Command::Stoke, &Command::Stoke), None);
}

#[test]
fn a_refusal_says_why() {
    let why = [Refused::TooDear, Refused::TooSmall].map(|refused| refused.to_string());
    assert_eq!(
        why,
        [
            "it costs more embers than there are",
            "the fire is too small to bank"
        ]
    );
}
