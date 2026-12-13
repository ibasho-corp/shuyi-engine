//! A turn game for the tests of lockstep and what is built on it:
//! [`TicTacToe`], behind the `testing` feature. No game builds it.

use serde::Serialize;
use shuyi_core::TurnRules;

use super::Seat;

/// The lines of three, by square, row by row from the top left.
const LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

/// Tic-tac-toe for two seats: seat 0 (X) plays first. A command is a
/// square, 0 to 8, row by row from the top left; its event is the square
/// marked; its outcome the winner, or `None` for a draw.
///
/// [`with_glitch`](Self::with_glitch) makes a copy that plays one turn
/// wrong without showing it in its first hash, for a test of a desync.
///
/// ```
/// use shuyi_core::TurnRules;
/// use shuyi_net::lockstep::Seat;
/// use shuyi_net::lockstep::testing::TicTacToe;
///
/// let mut game = TicTacToe::new();
/// for square in [0, 3, 1, 4, 2] {
///     game.apply(&square).expect("a free square");
/// }
/// assert_eq!(game.outcome(), Some(Some(Seat(0)))); // X has the top row
/// assert_eq!(game.apply(&8), Err("the game is over"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize)]
pub struct TicTacToe {
    /// Each square's mark, by its seat.
    board: [Option<Seat>; 9],
    /// The commands played.
    played: u32,
    /// The turn this copy plays wrong, if any: not in its hash.
    #[serde(skip)]
    glitch: Option<u32>,
}

impl TicTacToe {
    /// An empty board, X to play.
    pub fn new() -> Self {
        Self::default()
    }

    /// The same game, but turn `turn` (the first 1) leaves a state that
    /// hashes otherwise here than on a copy without the glitch, as a bug
    /// on one machine would.
    #[must_use]
    pub fn with_glitch(mut self, turn: u32) -> Self {
        self.glitch = Some(turn);
        self
    }

    /// The seat whose turn it is: X (seat 0) after an even number of
    /// marks, O (seat 1) after an odd one.
    pub fn whose_turn(&self) -> Seat {
        let marks = self.board.iter().flatten().count();
        Seat(u8::from(marks % 2 == 1))
    }

    /// Each square's mark, row by row.
    pub fn board(&self) -> [Option<Seat>; 9] {
        self.board
    }

    /// The seat with a line of three, if one has.
    fn winner(&self) -> Option<Seat> {
        LINES.iter().find_map(|line| {
            let [a, b, c] = line.map(|square| self.board[square]);
            (a.is_some() && a == b && b == c).then_some(a).flatten()
        })
    }
}

impl TurnRules for TicTacToe {
    type Command = u8;
    type Event = u8;
    type Error = &'static str;
    type Outcome = Option<Seat>;

    fn check(&self, square: &u8) -> Result<(), &'static str> {
        if self.outcome().is_some() {
            return Err("the game is over");
        }
        match self.board.get(usize::from(*square)) {
            None => Err("no such square"),
            Some(Some(_)) => Err("the square is taken"),
            Some(None) => Ok(()),
        }
    }

    fn apply(&mut self, square: &u8) -> Result<Vec<u8>, &'static str> {
        self.check(square)?;
        self.board[usize::from(*square)] = Some(self.whose_turn());
        self.played += 1;
        if self.glitch == Some(self.played) {
            self.played += 100;
        }
        Ok(vec![*square])
    }

    fn legal_commands(&self) -> Vec<u8> {
        if self.outcome().is_some() {
            return Vec::new();
        }
        (0..9u8)
            .filter(|&square| self.board[usize::from(square)].is_none())
            .collect()
    }

    fn outcome(&self) -> Option<Option<Seat>> {
        match self.winner() {
            Some(seat) => Some(Some(seat)),
            None if self.board.iter().all(Option::is_some) => Some(None),
            None => None,
        }
    }
}
