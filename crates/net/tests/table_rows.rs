//! Lockstep over rules that hold rows of a game's tables (ticket 3848): a
//! `RowId` in a command and in the state crosses the network, and is
//! hashed, as its number, with no table set named.

use serde::{Deserialize, Serialize};
use shuyi_assets::table::{Row, RowId};
use shuyi_core::{ContentHash, Made, TurnRules};
use shuyi_net::MemoryNetwork;
use shuyi_net::lockstep::{LockstepSession, Seat, Setup};

/// The rows a game of three cards has.
const CARDS: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Card {
    id: String,
}

impl Row for Card {
    const NAME: &str = "card";

    fn id(&self) -> &str {
        &self.id
    }
}

/// Two seats lay cards on one pile in turn, until it holds three.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
struct Pile(Vec<RowId<Card>>);

impl Pile {
    fn whose_turn(&self) -> Seat {
        Seat(u8::from(self.0.len() % 2 == 1))
    }
}

impl TurnRules for Pile {
    type Command = RowId<Card>;
    type Event = RowId<Card>;
    type Error = &'static str;
    type Outcome = ();

    fn check(&self, card: &RowId<Card>) -> Result<(), &'static str> {
        if card.index() < CARDS {
            Ok(())
        } else {
            Err("no such card")
        }
    }

    fn apply(&mut self, card: &RowId<Card>) -> Result<Vec<RowId<Card>>, &'static str> {
        self.check(card)?;
        self.0.push(*card);
        Ok(vec![*card])
    }

    fn legal_commands(&self) -> Vec<RowId<Card>> {
        (0..CARDS).map(RowId::new).collect()
    }

    fn outcome(&self) -> Option<()> {
        (self.0.len() == 3).then_some(())
    }
}

#[test]
fn rules_that_hold_row_ids_play_in_lockstep() {
    let mut net = MemoryNetwork::new();
    let mut ends = [0, 1].map(|seat| {
        let setup = Setup::new(Made::new("pile 1", ContentHash(7)), 5).with_seat(Seat(seat));
        let session = LockstepSession::new(Pile::default(), setup, Pile::whose_turn);
        (net.endpoint(), session.unwrap_or_else(|e| panic!("{e}")))
    });
    net.connect(ends[0].0.id(), ends[1].0.id());
    let mut cards = [2, 0, 1].map(RowId::new).into_iter().peekable();
    for _ in 0..100 {
        net.step();
        for (link, session) in &mut ends {
            session.update(link);
            if session.my_turn()
                && let Some(card) = cards.next()
            {
                assert_eq!(session.command(link, card), Ok(vec![card]));
            }
        }
    }
    let pile = Pile([2, 0, 1].map(RowId::new).to_vec());
    for (_, session) in &ends {
        assert_eq!(session.stop(), None);
        assert_eq!(session.rules(), &pile);
    }
    assert_eq!(ends[0].1.hashes(), ends[1].1.hashes());
}
