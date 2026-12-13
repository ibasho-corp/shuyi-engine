//! A level solver: a breadth-first search over any [`TurnRules`] game's
//! states, which proves a level can be won and gives its shortest line
//! ([`solve`], or a [`Solver`] stepped a slice at a time; [`solve_keyed`]
//! and [`Solver::keyed`] compare a [`SearchKey`] instead of the whole
//! state). Beside it, [`check_no_dead_ends`] (and
//! [`check_no_dead_ends_keyed`]) proves that the level can still be won
//! from every state it can reach, or gives the shortest line into a dead
//! end ([Dead ends](#dead-ends)).
//!
//! A game calls it from its `check` to prove each level winnable, and the
//! line it finds doubles as a replay: its commands, applied to the start,
//! win.
//!
//! # Rules
//!
//! - **Breadth first**, so the line found is a shortest one in commands.
//! - **Children in [`legal_commands`](TurnRules::legal_commands) order,
//!   and the goal checked when a state is made**, so among shortest lines
//!   the first in that order wins, every time.
//! - **A state seen before is skipped.** Its [`state_hash`] finds it among
//!   the states kept, and full equality (`Eq`) confirms it, so a hash
//!   collision never drops a state. A keyed search ([`solve_keyed`])
//!   hashes and compares each state's [`SearchKey::search_key`] instead.
//! - **`states` counts** the start and every distinct state made after
//!   it. The search keeps every state it made (the `Eq` check needs
//!   them), so [`Limits::states`] bounds its memory too. When a new
//!   distinct state would pass the limit, the answer is
//!   [`Solve::LimitReached`]. The start is always kept, so a limit of 0
//!   counts as 1.
//! - **A start whose outcome the goal accepts** is [`Solve::Solved`] with
//!   no commands. A finished state the goal refuses is a dead end, and so
//!   is a state with no listed commands.
//! - **A state [`Limits::depth`] commands from the start** that isn't
//!   finished is not expanded, and counts as cut. If any state was cut,
//!   the answer is [`Solve::LimitReached`], never [`Solve::Exhausted`].
//! - **[`Solve::Exhausted`] proves a level can't be won only if the game
//!   lists every command.** [`TurnRules`] lets a game leave some out, and
//!   such a game reads `Exhausted` as "not found among the listed
//!   commands".
//! - **Luck is part of the state.** The search plays the state as it
//!   stands, its [`SimRng`](crate::SimRng) included, so a line is a line
//!   for that seed. That is right for a puzzle level and its seed. It says
//!   nothing about other seeds.
//! - **Every command is the solver's.** It picks the commands of every
//!   side. For a game with an opponent, `Solved` means "some line of play
//!   reaches the goal", not "a side can force it".
//! - **A state that keeps its turn number: use [`solve_keyed`].** With
//!   [`solve`] such a state is never equal to a state of another turn, so
//!   the states kept grow with the depth, and a level whose pieces can
//!   walk forever never runs out of states. The game's [`SearchKey`]
//!   leaves the turn out, and the search finds each place once.
//! - **A key holds everything the rules read.** Two states with equal
//!   keys must have the same legal commands, the same children and the
//!   same outcome: the search keeps the first and skips the other. So a
//!   turn limit `outcome` reads must be in the key (the turns left, or the
//!   turn itself), and so must a [`SimRng`](crate::SimRng) the rules draw
//!   from. A part that never changes within one search, such as a
//!   level's tiles, may be left out. A game whose luck moves every turn
//!   gains nothing from a key: its key differs at every step, and it is
//!   searched with [`solve`].
//! - **Breadth first keeps the first arrival at each key**, a shortest
//!   one, so the line a keyed search finds is still a shortest line.
//! - **The game's own bugs are errors.** A command its `legal_commands`
//!   listed that `apply` refuses is [`SolveError::Refused`], and a state
//!   whose own `Serialize` fails is [`SolveError::Hash`].
//!
//! # Slices
//!
//! [`Solver::step`] expands up to a number of states and returns, so a
//! game can spread a search over frames. Its whole state lives in the
//! [`Solver`], and stepping by any slice sizes gives the same answer as
//! [`solve`].
//!
//! # Dead ends
//!
//! A level that can be won along one line can still have a dead end beside
//! it: a box pushed into a corner, a key used on the wrong door.
//! [`check_no_dead_ends`] proves there is none, which no random play can:
//! it must look at every state the level can reach.
//!
//! - **A dead end** is a reachable state with no outcome (the game has not
//!   ended) from which no state whose outcome the goal accepts can be
//!   reached. A state with an outcome is an ending, never a dead end: the
//!   game has told the player. So a goal of `|_| true` asks whether the
//!   game can always still end (a softlock check), and a goal of winning
//!   asks whether the level can always still be won, unless the game has
//!   already said it is lost.
//! - **Two passes.** A forward pass makes every reachable state breadth
//!   first, as [`solve`] does but without stopping at the goal, and keeps
//!   each state's line and the states with a command into it. A backward
//!   pass then marks each state that can reach an ending the goal accepts,
//!   or a state a limit cut, since a cut state might win. Each state left
//!   unmarked with no outcome is a **proven** dead end, even when the
//!   limits cut elsewhere.
//! - **A cut state** is one [`Limits::depth`] commands from the start that
//!   isn't finished, which is not expanded, or one with a child that
//!   [`Limits::states`] kept out. When the state limit is reached the pass
//!   goes on, making no new state, so each state already kept still gets
//!   every child it has among them.
//! - **The line** of [`Liveness::DeadEnd`] reaches the first proven dead
//!   end made, in breadth-first and `legal_commands` order, so it is the
//!   same every run. When `cut` is 0, it is a shortest line into any dead
//!   end. When it is more, a shorter line may lead into a state that
//!   reaches only cut states: that state is unproven either way and never
//!   reported, so the line is a shortest one into a *proven* dead end.
//! - **[`Liveness::LimitReached`]** says no dead end was proven but a limit
//!   cut the search. It is never a pass.
//! - **The rules above hold unchanged.** A keyed check
//!   ([`check_no_dead_ends_keyed`]) needs a key that holds everything the
//!   rules read. Every command is the searcher's, so for a game with an
//!   opponent [`Liveness::Live`] means "from every state, some line of play
//!   still reaches the goal", not that a side can force it. Luck is part
//!   of the state. And `Live` proves no dead end only among the listed
//!   commands: a game that leaves some out reads it as "none among the
//!   listed ones".
//! - **Errors are the solver's**: [`SolveError::Hash`], and
//!   [`SolveError::Refused`] with its line. The check makes every state, so
//!   it finds a refused command [`solve`] may stop before reaching.
//! - **It keeps every state and its edges in**, so [`Limits::states`]
//!   bounds its memory too. It has no sliced form: a game calls it from its
//!   `check`, not from a frame.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::vec::Vec;
use core::fmt;

use serde::Serialize;

use crate::hash::{HashError, StateHash, state_hash};
use crate::turn::TurnRules;

/// What a keyed search ([`solve_keyed`], [`Solver::keyed`]) compares of a
/// [`TurnRules`] game's state, in place of the whole state
/// ([module docs](self)).
///
/// Two states with equal keys must have the same legal commands, children
/// and outcome: the search keeps only the first.
pub trait SearchKey: TurnRules {
    /// What the search compares: everything `legal_commands`, `apply` and
    /// `outcome` read, nothing they don't (a turn counter). A part that
    /// never changes within one search (a level's tiles) may be left out.
    /// Its maps and sets are ordered (`BTreeMap`, `BTreeSet`), as [`state_hash`]
    /// needs: a `HashMap` or `HashSet` can compare equal and hash
    /// differently.
    type Key: Serialize + Eq;

    /// This state's key.
    fn search_key(&self) -> Self::Key;
}

/// A state's hash, by its [`SearchKey`].
fn key_hash<R: SearchKey>(state: &R) -> Result<StateHash, HashError> {
    state_hash(&state.search_key())
}

/// Whether two states have equal [`SearchKey`]s.
fn same_key<R: SearchKey>(a: &R, b: &R) -> bool {
    a.search_key() == b.search_key()
}

/// Whether two states are equal, whole.
fn same_state<R: Eq>(a: &R, b: &R) -> bool {
    a == b
}

/// How far a search may go: the most distinct states kept, and the
/// longest line in commands. Build it with [`Limits::DEFAULT`] and its
/// `with_` methods (ADR-0039, ADR-0151).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// The most distinct states kept, the start included (0 counts as 1).
    pub states: u32,
    /// The longest line, in commands.
    pub depth: u32,
}

impl Limits {
    /// 100 000 states and no depth limit (`u32::MAX`).
    pub const DEFAULT: Self = Self {
        states: 100_000,
        depth: u32::MAX,
    };

    /// The same limits, keeping at most `states` distinct states.
    #[must_use]
    pub const fn with_states(mut self, states: u32) -> Self {
        self.states = states;
        self
    }

    /// The same limits, lines at most `depth` commands long.
    #[must_use]
    pub const fn with_depth(mut self, depth: u32) -> Self {
        self.depth = depth;
        self
    }
}

impl Default for Limits {
    /// [`Limits::DEFAULT`].
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What a search found ([module docs](self)): a closed set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Solve<C> {
    /// A shortest line from the start to an outcome the goal accepts.
    Solved {
        /// The line's commands, in order.
        commands: Vec<C>,
        /// The distinct states made.
        states: u32,
    },
    /// Every line among the listed commands was tried, and none reaches
    /// the goal.
    Exhausted {
        /// The distinct states made.
        states: u32,
    },
    /// A limit stopped the search first. It is never a pass.
    LimitReached {
        /// The distinct states made.
        states: u32,
    },
}

impl<C> Solve<C> {
    /// The distinct states the search made.
    pub fn states(&self) -> u32 {
        match self {
            Self::Solved { states, .. }
            | Self::Exhausted { states }
            | Self::LimitReached { states } => *states,
        }
    }
}

/// Why a search failed: a bug in the game, not in its level.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SolveError<C> {
    /// A state's own `Serialize` failed, so it could not be hashed.
    Hash(HashError),
    /// The game refused a command its own
    /// [`legal_commands`](TurnRules::legal_commands) listed.
    Refused {
        /// The line from the start that reaches the state, ending with
        /// the refused command: replaying it shows the game's error.
        line: Vec<C>,
    },
}

impl<C: fmt::Debug> fmt::Display for SolveError<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hash(e) => e.fmt(f),
            Self::Refused { line } => write!(
                f,
                "the game refused a command its legal_commands listed, at the end of the line {line:?}"
            ),
        }
    }
}

impl<C: fmt::Debug> core::error::Error for SolveError<C> {}

/// A search's answer.
type Answer<C> = Result<Solve<C>, SolveError<C>>;

/// What a dead-end check found ([module docs](self#dead-ends)): a closed
/// set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Liveness<C> {
    /// Every reachable state was made, and none is a dead end: from each
    /// one not finished, an outcome the goal accepts can still be reached.
    Live {
        /// The distinct states made.
        states: u32,
    },
    /// A proven dead end, and a shortest line into one.
    DeadEnd {
        /// The line from the start into the first proven dead end made, in
        /// order: empty when the start is one.
        commands: Vec<C>,
        /// The distinct states made.
        states: u32,
        /// How many dead ends were proven.
        dead: u32,
        /// How many states a limit cut. When it is 0, `commands` is a
        /// shortest line into any dead end; when it is more, a shortest
        /// one into a proven dead end.
        cut: u32,
    },
    /// No dead end was proven, but a limit cut the search. It is never a
    /// pass.
    LimitReached {
        /// The distinct states made.
        states: u32,
    },
}

impl<C> Liveness<C> {
    /// The distinct states the check made.
    pub fn states(&self) -> u32 {
        match self {
            Self::Live { states }
            | Self::DeadEnd { states, .. }
            | Self::LimitReached { states } => *states,
        }
    }
}

/// A state the search kept: the state, how deep it is, and the state and
/// command it was made from (none for the start).
#[derive(Debug, Clone)]
struct Node<R: TurnRules> {
    state: R,
    depth: u32,
    parent: Option<(u32, R::Command)>,
}

/// Where [`Store::keep`] put a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kept {
    /// A new state, kept at this index.
    New(u32),
    /// A state kept before, at this index.
    Seen(u32),
    /// A new state the state limit kept out.
    Full,
}

/// The distinct states a search made, each with its line, found by their
/// hash and confirmed equal.
struct Store<R: TurnRules> {
    /// How a state is hashed: [`state_hash`] of the state or of its key
    /// (a test sets another).
    hash: fn(&R) -> Result<StateHash, HashError>,
    /// Whether two states of one hash are the same: `==`, or of their
    /// keys.
    same: fn(&R, &R) -> bool,
    /// Every distinct state made, the start first.
    nodes: Vec<Node<R>>,
    /// The kept states' indexes, by their hash.
    seen: BTreeMap<StateHash, Vec<u32>>,
}

impl<R: TurnRules> Store<R>
where
    R::Command: Clone,
{
    /// An empty store that hashes states with `hash` and compares those
    /// of one hash with `same`.
    fn new(hash: fn(&R) -> Result<StateHash, HashError>, same: fn(&R, &R) -> bool) -> Self {
        Self {
            hash,
            same,
            nodes: Vec::new(),
            seen: BTreeMap::new(),
        }
    }

    /// Keeps `state`, made from `parent`, unless it was kept before or
    /// `limit` states are kept already (the first state is always kept).
    fn keep(
        &mut self,
        state: R,
        parent: Option<(u32, R::Command)>,
        limit: u32,
    ) -> Result<Kept, HashError> {
        let hash = (self.hash)(&state)?;
        let nodes = &self.nodes;
        let is_same = self.same;
        let same = self.seen.entry(hash).or_default();
        if let Some(&at) = same
            .iter()
            .find(|&&i| is_same(&nodes[index(i)].state, &state))
        {
            return Ok(Kept::Seen(at));
        }
        let at = count(nodes);
        if !nodes.is_empty() && at >= limit {
            return Ok(Kept::Full);
        }
        same.push(at);
        let depth = parent
            .as_ref()
            .map_or(0, |(p, _)| self.nodes[index(*p)].depth + 1);
        self.nodes.push(Node {
            state,
            depth,
            parent,
        });
        Ok(Kept::New(at))
    }

    /// The state kept at `at`.
    fn node(&self, at: u32) -> &Node<R> {
        &self.nodes[index(at)]
    }

    /// The distinct states kept.
    fn states(&self) -> u32 {
        count(&self.nodes)
    }

    /// The commands from the start to the state kept at `at`.
    fn line(&self, mut at: u32) -> Vec<R::Command> {
        let mut line = Vec::new();
        while let Some((parent, command)) = &self.node(at).parent {
            line.push(command.clone());
            at = *parent;
        }
        line.reverse();
        line
    }
}

/// A breadth-first search over the states of a [`TurnRules`] game, run a
/// slice at a time with [`step`](Self::step) ([module docs](self)).
///
/// `goal` says which outcomes the search looks for.
pub struct Solver<R: TurnRules, G> {
    /// The start, until the first step keeps it.
    start: Option<R>,
    goal: G,
    limits: Limits,
    /// The states made.
    store: Store<R>,
    /// The states left to expand, in the order they were made.
    queue: VecDeque<u32>,
    /// Whether the depth limit cut a state.
    cut: bool,
    /// The answer, once there is one.
    answer: Option<Answer<R::Command>>,
}

impl<R: TurnRules, G> fmt::Debug for Solver<R, G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Solver")
            .field("limits", &self.limits)
            .field("states", &self.store.nodes.len())
            .field("queued", &self.queue.len())
            .field("cut", &self.cut)
            .field("done", &self.answer.is_some())
            .finish_non_exhaustive()
    }
}

impl<R, G> Solver<R, G>
where
    R: TurnRules + Clone + Eq + Serialize,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    /// A search from `start` for an outcome `goal` accepts, within
    /// `limits`, comparing whole states. It does no work: the first
    /// [`step`](Self::step) hashes and checks the start.
    pub fn new(start: R, goal: G, limits: Limits) -> Self {
        Self::with(start, goal, limits, state_hash::<R>, same_state::<R>)
    }
}

impl<R, G> Solver<R, G>
where
    R: SearchKey + Clone,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    /// A search from `start` for an outcome `goal` accepts, within
    /// `limits`, comparing each state's [`SearchKey`]: a state whose key
    /// was seen before is skipped. It does no work, as [`Solver::new`].
    pub fn keyed(start: R, goal: G, limits: Limits) -> Self {
        Self::with(start, goal, limits, key_hash::<R>, same_key::<R>)
    }
}

impl<R, G> Solver<R, G>
where
    R: TurnRules + Clone,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    /// A search that hashes states with `hash` and compares those of one
    /// hash with `same`.
    fn with(
        start: R,
        goal: G,
        limits: Limits,
        hash: fn(&R) -> Result<StateHash, HashError>,
        same: fn(&R, &R) -> bool,
    ) -> Self {
        Self {
            start: Some(start),
            goal,
            limits,
            store: Store::new(hash, same),
            queue: VecDeque::new(),
            cut: false,
            answer: None,
        }
    }

    /// Expands up to `units` states, a unit being one state taken from the
    /// queue and expanded, and returns the answer once there is one, or
    /// `None` while the search isn't done. `step(0)` does nothing. Once it
    /// has answered, it returns the same answer again and expands nothing.
    /// A search expands each state it keeps at most once, and keeps at
    /// most [`Limits::states`], so `step(u32::MAX)` always answers.
    ///
    /// # Errors
    ///
    /// The game's bugs ([`SolveError`]), as the answer.
    pub fn step(
        &mut self,
        units: u32,
    ) -> Result<Option<Solve<R::Command>>, SolveError<R::Command>> {
        if self.answer.is_none() && units > 0 {
            self.answer = self.run(units);
        }
        self.answer.clone().transpose()
    }

    /// The distinct states made so far.
    pub fn states(&self) -> u32 {
        self.store.states()
    }

    /// Up to `units` expansions, the start kept first: the answer, or
    /// `None` while the search isn't done.
    fn run(&mut self, units: u32) -> Option<Answer<R::Command>> {
        if let Some(start) = self.start.take()
            && let Some(answer) = self.keep(start, None)
        {
            return Some(answer);
        }
        for _ in 0..units {
            let Some(at) = self.queue.pop_front() else {
                break;
            };
            if let Some(answer) = self.expand(at) {
                return Some(answer);
            }
        }
        if self.queue.is_empty() {
            let states = self.states();
            Some(Ok(if self.cut {
                Solve::LimitReached { states }
            } else {
                Solve::Exhausted { states }
            }))
        } else {
            None
        }
    }

    /// Makes each child of the state kept at `at`, in its listed order.
    fn expand(&mut self, at: u32) -> Option<Answer<R::Command>> {
        let state = self.store.node(at).state.clone();
        for command in state.legal_commands() {
            let mut child = state.clone();
            if child.apply(&command).is_err() {
                let mut line = self.store.line(at);
                line.push(command);
                return Some(Err(SolveError::Refused { line }));
            }
            if let Some(answer) = self.keep(child, Some((at, command))) {
                return Some(answer);
            }
        }
        None
    }

    /// Keeps `state`, made from `parent`, unless it was seen before: the
    /// answer when it ends the search, else `None`.
    fn keep(&mut self, state: R, parent: Option<(u32, R::Command)>) -> Option<Answer<R::Command>> {
        let at = match self.store.keep(state, parent, self.limits.states) {
            Ok(Kept::New(at)) => at,
            Ok(Kept::Seen(_)) => return None,
            Ok(Kept::Full) => {
                return Some(Ok(Solve::LimitReached {
                    states: self.states(),
                }));
            }
            Err(e) => return Some(Err(SolveError::Hash(e))),
        };
        let node = self.store.node(at);
        match node.state.outcome() {
            Some(outcome) if (self.goal)(&outcome) => Some(Ok(Solve::Solved {
                commands: self.store.line(at),
                states: self.states(),
            })),
            Some(_) => None,
            None if node.depth >= self.limits.depth => {
                self.cut = true;
                None
            }
            None => {
                self.queue.push_back(at);
                None
            }
        }
    }
}

/// What a dead-end check knows of a state it made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// Its outcome is one the goal accepts.
    Accepted,
    /// Its outcome is one the goal refuses: an ending, never a dead end.
    Ended,
    /// Not finished, and every child it has was made.
    Open,
    /// Not finished, and a limit kept it from making some or all of its
    /// children: it might reach the goal.
    Cut,
}

/// A dead-end check's forward pass: every state made, with what it is and
/// the states with a command into it ([module docs](self#dead-ends)).
struct Graph<R: TurnRules, G> {
    goal: G,
    limits: Limits,
    store: Store<R>,
    /// Each kept state's mark, by its index.
    marks: Vec<Mark>,
    /// Each kept state's parents: the states a listed command of which
    /// makes it, once per such command.
    into: Vec<Vec<u32>>,
    /// The states left to expand, in the order they were made.
    queue: VecDeque<u32>,
}

impl<R, G> Graph<R, G>
where
    R: TurnRules + Clone,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    /// Makes every state reachable from `start` within `limits`, then
    /// finds the dead ends among them.
    fn check(
        start: &R,
        goal: G,
        limits: Limits,
        store: Store<R>,
    ) -> Result<Liveness<R::Command>, SolveError<R::Command>> {
        let mut graph = Self {
            goal,
            limits,
            store,
            marks: Vec::new(),
            into: Vec::new(),
            queue: VecDeque::new(),
        };
        graph.keep(start.clone(), None)?;
        while let Some(at) = graph.queue.pop_front() {
            graph.expand(at)?;
        }
        Ok(graph.verdict())
    }

    /// Makes each child of the state kept at `at`, in its listed order, and
    /// marks it cut if the state limit kept one out.
    fn expand(&mut self, at: u32) -> Result<(), SolveError<R::Command>> {
        let state = self.store.node(at).state.clone();
        for command in state.legal_commands() {
            let mut child = state.clone();
            if child.apply(&command).is_err() {
                let mut line = self.store.line(at);
                line.push(command);
                return Err(SolveError::Refused { line });
            }
            if !self.keep(child, Some((at, command)))? {
                self.marks[index(at)] = Mark::Cut;
            }
        }
        Ok(())
    }

    /// Keeps `state`, made from `parent`, and the edge into it: `false`
    /// when the state limit kept it out.
    fn keep(
        &mut self,
        state: R,
        parent: Option<(u32, R::Command)>,
    ) -> Result<bool, SolveError<R::Command>> {
        let from = parent.as_ref().map(|(p, _)| *p);
        let at = match self.store.keep(state, parent, self.limits.states) {
            Ok(Kept::New(at)) => at,
            Ok(Kept::Seen(at)) => {
                self.into[index(at)].extend(from);
                return Ok(true);
            }
            Ok(Kept::Full) => return Ok(false),
            Err(e) => return Err(SolveError::Hash(e)),
        };
        let node = self.store.node(at);
        let mark = match node.state.outcome() {
            Some(outcome) if (self.goal)(&outcome) => Mark::Accepted,
            Some(_) => Mark::Ended,
            None if node.depth >= self.limits.depth => Mark::Cut,
            None => {
                self.queue.push_back(at);
                Mark::Open
            }
        };
        self.marks.push(mark);
        self.into.push(from.into_iter().collect());
        Ok(true)
    }

    /// The backward pass: marks each state that can reach an accepted
    /// ending or a cut state, and answers from the states left.
    fn verdict(&self) -> Liveness<R::Command> {
        let mut live: Vec<bool> = self
            .marks
            .iter()
            .map(|mark| matches!(mark, Mark::Accepted | Mark::Cut))
            .collect();
        let mut work: Vec<usize> = (0..live.len()).filter(|&i| live[i]).collect();
        while let Some(at) = work.pop() {
            for &parent in &self.into[at] {
                let parent = index(parent);
                if !live[parent] {
                    live[parent] = true;
                    work.push(parent);
                }
            }
        }
        let mut dead = self
            .marks
            .iter()
            .zip(&live)
            .enumerate()
            .filter(|(_, (mark, live))| **mark == Mark::Open && !**live)
            .map(|(i, _)| i);
        let first = dead.next();
        let states = self.store.states();
        let cut = count_where(&self.marks, |mark| *mark == Mark::Cut);
        match first {
            Some(at) => Liveness::DeadEnd {
                commands: self.store.line(u32::try_from(at).unwrap_or(u32::MAX)),
                states,
                dead: u32::try_from(dead.count() + 1).unwrap_or(u32::MAX),
                cut,
            },
            None if cut > 0 => Liveness::LimitReached { states },
            None => Liveness::Live { states },
        }
    }
}

/// How many of `items` `pick` accepts, which [`Limits::states`] keeps
/// within `u32`.
fn count_where<T>(items: &[T], pick: impl Fn(&T) -> bool) -> u32 {
    u32::try_from(items.iter().filter(|item| pick(item)).count()).unwrap_or(u32::MAX)
}

/// How many states `nodes` holds, which [`Limits::states`] keeps within
/// `u32`.
fn count<T>(nodes: &[T]) -> u32 {
    u32::try_from(nodes.len()).unwrap_or(u32::MAX)
}

/// A kept state's index as a `usize`.
fn index(at: u32) -> usize {
    usize::try_from(at).unwrap_or(usize::MAX)
}

/// Searches from a clone of `start` for an outcome `goal` accepts, within
/// `limits`: a [`Solver`] stepped to its end ([module docs](self)).
///
/// # Errors
///
/// The game's bugs ([`SolveError`]).
pub fn solve<R, G>(start: &R, goal: G, limits: Limits) -> Answer<R::Command>
where
    R: TurnRules + Clone + Eq + Serialize,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    to_the_end(Solver::new(start.clone(), goal, limits))
}

/// Searches from a clone of `start` for an outcome `goal` accepts, within
/// `limits`, comparing each state's [`SearchKey`]: a [`Solver::keyed`]
/// stepped to its end ([module docs](self)).
///
/// # Errors
///
/// The game's bugs ([`SolveError`]).
pub fn solve_keyed<R, G>(start: &R, goal: G, limits: Limits) -> Answer<R::Command>
where
    R: SearchKey + Clone,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    to_the_end(Solver::keyed(start.clone(), goal, limits))
}

/// Checks that from every state reachable from `start` within `limits`, an
/// outcome `goal` accepts can still be reached, comparing whole states, or
/// finds a shortest line into a proven dead end
/// ([module docs](self#dead-ends)).
///
/// # Errors
///
/// The game's bugs ([`SolveError`]).
pub fn check_no_dead_ends<R, G>(
    start: &R,
    goal: G,
    limits: Limits,
) -> Result<Liveness<R::Command>, SolveError<R::Command>>
where
    R: TurnRules + Clone + Eq + Serialize,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    Graph::check(
        start,
        goal,
        limits,
        Store::new(state_hash::<R>, same_state::<R>),
    )
}

/// [`check_no_dead_ends`], comparing each state's [`SearchKey`]: a state
/// whose key was made before is the same state
/// ([module docs](self#dead-ends)).
///
/// # Errors
///
/// The game's bugs ([`SolveError`]).
pub fn check_no_dead_ends_keyed<R, G>(
    start: &R,
    goal: G,
    limits: Limits,
) -> Result<Liveness<R::Command>, SolveError<R::Command>>
where
    R: SearchKey + Clone,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    Graph::check(
        start,
        goal,
        limits,
        Store::new(key_hash::<R>, same_key::<R>),
    )
}

/// `solver`'s answer, stepped in one slice.
fn to_the_end<R, G>(mut solver: Solver<R, G>) -> Answer<R::Command>
where
    R: TurnRules + Clone,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    // One slice of `u32::MAX` units always answers ([`Solver::step`]), so
    // the arm after it is never taken; it answers as a limit would.
    let answer = solver.step(u32::MAX)?;
    Ok(answer.unwrap_or_else(|| Solve::LimitReached {
        states: solver.states(),
    }))
}

#[cfg(test)]
mod tests;
