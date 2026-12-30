//! Event sequence files: one sequence a file, its steps as a game writes
//! them, checked at load against the game's dialogue scenes and story
//! declarations, and against each other (ADR-0212). They build the
//! [`EventSequence`]s a [`SequenceRunner`](shuyi_core::sequence::SequenceRunner)
//! runs.
//!
//! ```ron
//! (
//!     steps: [
//!         Await(Walk(who: "mayor", to: (8, 4))),
//!         Dialogue("festival_speech"),
//!         Wait(30),
//!         Set(var: "$stalls_open", value: "true"),
//!         If(when: "$gold >= 3", then: [Do(Coin)], otherwise: []),
//!         Run("stalls_open"),
//!     ],
//! )
//! ```
//!
//! - The sequence's id is the file's stem (`festival.ron` is `festival`);
//!   the file holds no id.
//! - `Do`, `Await`: the game's own step (`A`), as serde reads it.
//!   `Dialogue`: a scene id. `Wait`: steps or turns, never 0. `Run`:
//!   another sequence's id.
//! - `Set`'s `value` and `If`'s `when` are text in the story language
//!   (`shuyi_core::story`): `"$gold + 1"`, `"$met_mayor and $gold >= 3"`.
//!   `otherwise` may be left out.
//! - Unknown fields are refused, with RON's line.
//!
//! As a format (ADR-0007), [`SequenceRon`] reads a file as written
//! ([`SequenceFile`], which keeps each step's line); [`check`] then checks
//! every sequence of the game at once and builds them.
use crate::prelude::*;

use alloc::collections::{BTreeMap, VecDeque};
use core::fmt;
use core::marker::PhantomData;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use shuyi_core::sequence::{EventSequence, EventStep, MAX_DEPTH};
use shuyi_core::story::{Expr, StoryDecls, StoryError, Test, VarName};

use crate::error::{ContentError, excerpt};
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};
use crate::ron::parse_ron;
use crate::ron_text::{self, Item};

impl<A: 'static> AssetKind for SequenceFile<A> {
    const NAME: &str = "sequence";
}

/// The event sequence file (`sequence`, `.ron`) of a game whose own steps
/// are `A`, read as [`parse`] says: as written, before any check. [`check`]
/// checks every sequence of the game, each with its file stem
/// ([`AssetPath::stem`]).
pub struct SequenceRon<A>(PhantomData<fn() -> A>);

impl<A> SequenceRon<A> {
    /// The format, for a game's steps `A`.
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<A> Default for SequenceRon<A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A> fmt::Debug for SequenceRon<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SequenceRon")
    }
}

impl<A: DeserializeOwned + 'static> TextFormat for SequenceRon<A> {
    type Asset = SequenceFile<A>;

    fn id(&self) -> &'static str {
        "sequence"
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        _cx: &DecodeCx<'_>,
    ) -> Result<SequenceFile<A>, Vec<ContentError>> {
        parse(file.shown(), text).map_err(|e| vec![e])
    }
}

/// A sequence file as written, before any check: its steps, and each
/// step's line when it was read from a file. Data read from a file
/// (ADR-0039, kind 5): build it with [`SequenceFile::new`], and a field
/// added later is `#[serde(default)]`.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(serialize = "A: Serialize", deserialize = "A: Deserialize<'de>")
)]
#[non_exhaustive]
pub struct SequenceFile<A> {
    /// The steps, in order: read-only, so the lines kept beside them stay
    /// theirs.
    steps: Vec<StepFile<A>>,
    /// Each step's line, beside `steps`; empty for a file built in code.
    #[serde(skip)]
    lines: Vec<StepLine>,
}

impl<A> SequenceFile<A> {
    /// The sequence of `steps`, read from no file: its problems name no
    /// line.
    #[must_use]
    pub const fn new(steps: Vec<StepFile<A>>) -> Self {
        Self {
            steps,
            lines: Vec::new(),
        }
    }

    /// The steps, in order.
    #[must_use]
    pub fn steps(&self) -> &[StepFile<A>] {
        &self.steps
    }
}

/// A step as written. `A` is the game's own step; a test and a value are
/// text in the story language, read by [`check`].
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(serialize = "A: Serialize", deserialize = "A: Deserialize<'de>")
)]
#[non_exhaustive]
pub enum StepFile<A> {
    /// [`EventStep::Do`].
    Do(A),
    /// [`EventStep::Await`].
    Await(A),
    /// [`EventStep::Dialogue`]: a scene id.
    Dialogue(String),
    /// [`EventStep::Wait`]: steps or turns, never 0.
    Wait(u32),
    /// [`EventStep::Set`].
    Set {
        /// The variable's name (`$gold`).
        var: String,
        /// Its new value, an expression (`$gold + 1`).
        value: String,
    },
    /// [`EventStep::If`].
    If {
        /// The test (`$gold >= 3`).
        when: String,
        /// The steps if it holds.
        then: Vec<StepFile<A>>,
        /// The steps if it doesn't; none if left out.
        #[serde(default = "Vec::new")]
        otherwise: Vec<StepFile<A>>,
    },
    /// [`EventStep::Run`]: another sequence's id.
    Run(String),
}

/// A step's line, and those of the steps of an `If`'s two lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct StepLine {
    line: u32,
    then: Vec<StepLine>,
    otherwise: Vec<StepLine>,
}

/// One sequence of a game, for [`check`]: its file as shown, its file's
/// stem (the sequence's id) and the file as read.
#[derive(Debug)]
#[non_exhaustive]
pub struct SequenceSource<'a, A> {
    /// The file, as the bundle shows it: what the problems name.
    pub file: &'a str,
    /// The file's name without its extension: the sequence's id.
    pub stem: &'a str,
    /// The file as read.
    pub sequence: &'a SequenceFile<A>,
}

impl<'a, A> SequenceSource<'a, A> {
    /// Sequence `stem`, read from `file` as `sequence`.
    #[must_use]
    pub const fn new(file: &'a str, stem: &'a str, sequence: &'a SequenceFile<A>) -> Self {
        Self {
            file,
            stem,
            sequence,
        }
    }
}

/// Reads sequence `source` (errors attributed to `file`) without checking
/// it, keeping each step's line.
///
/// # Errors
///
/// When `source` isn't such a file (an unknown field, a step the game
/// lacks), with RON's place.
pub fn parse<A: DeserializeOwned>(
    file: &str,
    source: &str,
) -> Result<SequenceFile<A>, ContentError> {
    let mut raw: SequenceFile<A> = parse_ron(file, source)?;
    if let Ok(root) = ron_text::parse(source)
        && let Some(steps) = root.field("steps")
    {
        let breaks: Vec<usize> = source.match_indices('\n').map(|(at, _)| at).collect();
        raw.lines = lines_of(&breaks, steps.items(), &raw.steps);
    }
    Ok(raw)
}

/// The lines of `steps`, read from `items`, the list's items in a text
/// whose line breaks are at `breaks`.
fn lines_of<A>(breaks: &[usize], items: &[Item], steps: &[StepFile<A>]) -> Vec<StepLine> {
    items
        .iter()
        .zip(steps)
        .map(|(item, step)| {
            let node = item.value();
            let mut line = StepLine {
                line: line_at(breaks, node.span().start),
                ..StepLine::default()
            };
            if let StepFile::If {
                then, otherwise, ..
            } = step
            {
                let list = |name| node.field(name).map_or(&[][..], |n| n.items());
                line.then = lines_of(breaks, list("then"), then);
                line.otherwise = lines_of(breaks, list("otherwise"), otherwise);
            }
            line
        })
        .collect()
}

/// The 1-based line of byte `at` of a text whose line breaks are at
/// `breaks`, in order.
pub(crate) fn line_at(breaks: &[usize], at: usize) -> u32 {
    let n = breaks.partition_point(|&b| b < at) + 1;
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Checks every sequence of a game, `files`, against its dialogue scenes'
/// ids (`scenes`) and its story declarations (`decls`), and builds them,
/// by id, for [`SequenceRunner::run`](shuyi_core::sequence::SequenceRunner::run).
/// Reports every problem, each at its file and step's line (none for a
/// file built in code):
///
/// - two files of the same stem;
/// - `Wait(0)`;
/// - a `Dialogue` of a scene `scenes` lacks;
/// - a `Set` of a name that isn't a variable's, or of an undeclared one
///   (its value's type is then not compared); a value that doesn't read,
///   that [`Expr::kind_in`] refuses, or whose type isn't the variable's;
/// - an `If` whose test doesn't read or [`Test::check`] refuses, and one
///   nested more than [`MAX_DEPTH`] deep (an `If` in an `If` is level 2);
/// - a character's id in a test or a value: a sequence reads story
///   variables only (ADR-0212 §3);
/// - a `Run` of an id no file has;
/// - each set of sequences that run each other in circles, once: at the
///   first `Run` on a circle in the sequence of the set's smallest id,
///   naming that circle (`a -> b -> a`) and the set's other sequences;
/// - each sequence that heads a chain of `Run`s more than [`MAX_DEPTH`]
///   sequences long (one alone is 1), counted with the cycles out.
///
/// # Errors
///
/// Every problem.
pub fn check<A: Clone>(
    files: &[SequenceSource<'_, A>],
    scenes: &[&str],
    decls: &StoryDecls,
) -> Result<BTreeMap<String, EventSequence<A>>, Vec<ContentError>> {
    let mut problems = Vec::new();
    let mut ids: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, source) in files.iter().enumerate() {
        if let Some(&first) = ids.get(source.stem) {
            problems.push(ContentError::new(
                source.file,
                format!(
                    "a second sequence \"{}\": {} has it too; a sequence's id is its file's name",
                    source.stem, files[first].file
                ),
            ));
        } else {
            ids.insert(source.stem, i);
        }
    }
    let mut built = BTreeMap::new();
    let mut runs: Vec<Vec<Run>> = Vec::new();
    for (i, source) in files.iter().enumerate() {
        let mut walk = Walk {
            file: source.file,
            scenes,
            decls,
            problems: &mut problems,
            runs: Vec::new(),
        };
        let steps = walk.steps(&source.sequence.steps, Some(&source.sequence.lines), 1);
        let mut file_runs = Vec::new();
        for (id, line) in walk.runs {
            match ids.get(id.as_str()) {
                Some(&to) => file_runs.push(Run { to, line }),
                None => problems.push(at(
                    source.file,
                    line,
                    format!("Run(\"{id}\"): no sequence \"{id}\""),
                )),
            }
        }
        runs.push(file_runs);
        if ids.get(source.stem) == Some(&i)
            && let Some(steps) = steps
        {
            built.insert(
                source.stem.to_owned(),
                EventSequence::new(source.stem, steps),
            );
        }
    }
    let graph = Graph::new(files, &ids, runs);
    graph.cycles(&mut problems);
    graph.depths(&mut problems);
    if problems.is_empty() {
        Ok(built)
    } else {
        Err(problems)
    }
}

/// The error `message` in `file`, at `line` if known.
fn at(file: &str, line: Option<u32>, message: String) -> ContentError {
    let error = ContentError::new(file, message);
    match line {
        Some(line) => error.at(line, None),
        None => error,
    }
}

/// A sequence's walk over its steps: what it checks against, and the
/// `Run`s it finds, in order, with their lines.
struct Walk<'a, 'p> {
    file: &'a str,
    scenes: &'a [&'a str],
    decls: &'a StoryDecls,
    problems: &'p mut Vec<ContentError>,
    runs: Vec<(String, Option<u32>)>,
}

impl Walk<'_, '_> {
    /// Checks `steps`, at `level` of `If`s (1 for a sequence's own), and
    /// builds them if none has a problem.
    fn steps<A: Clone>(
        &mut self,
        steps: &[StepFile<A>],
        lines: Option<&[StepLine]>,
        level: usize,
    ) -> Option<Vec<EventStep<A>>> {
        let mut built = Some(Vec::with_capacity(steps.len()));
        for (i, step) in steps.iter().enumerate() {
            let line = lines.and_then(|l| l.get(i));
            let step = self.step(step, line, level);
            built = built.zip(step).map(|(mut all, step)| {
                all.push(step);
                all
            });
        }
        built
    }

    fn problem(&mut self, line: Option<&StepLine>, message: String) {
        self.problems
            .push(at(self.file, line.map(|l| l.line), message));
    }

    fn step<A: Clone>(
        &mut self,
        step: &StepFile<A>,
        line: Option<&StepLine>,
        level: usize,
    ) -> Option<EventStep<A>> {
        match step {
            StepFile::Do(a) => Some(EventStep::Do(a.clone())),
            StepFile::Await(a) => Some(EventStep::Await(a.clone())),
            StepFile::Dialogue(scene) => {
                if self.scenes.contains(&scene.as_str()) {
                    Some(EventStep::Dialogue(scene.clone()))
                } else {
                    self.problem(
                        line,
                        format!("Dialogue(\"{scene}\"): no dialogue scene \"{scene}\""),
                    );
                    None
                }
            }
            StepFile::Wait(0) => {
                self.problem(
                    line,
                    "Wait(0) waits for nothing; wait 1 or more steps or turns".to_owned(),
                );
                None
            }
            StepFile::Wait(n) => Some(EventStep::Wait(*n)),
            StepFile::Set { var, value } => self.set(var, value, line),
            StepFile::If {
                when,
                then,
                otherwise,
            } => {
                // Reported once, at the level past the most; the check then
                // fails, so the deeper ones need no report of their own.
                if level == MAX_DEPTH + 1 {
                    self.problem(
                        line,
                        format!(
                            "If: nested {level} deep; at most {MAX_DEPTH} Ifs go one inside another"
                        ),
                    );
                }
                let test = self.test(when, line);
                let then = self.steps(then, line.map(|l| &l.then[..]), level + 1);
                let otherwise = self.steps(otherwise, line.map(|l| &l.otherwise[..]), level + 1);
                Some(EventStep::when(test?, then?, otherwise?))
            }
            StepFile::Run(id) => {
                self.runs.push((id.clone(), line.map(|l| l.line)));
                Some(EventStep::Run(id.clone()))
            }
        }
    }

    /// Checks and builds a `Set` of `var` to `value`.
    fn set<A>(&mut self, var: &str, value: &str, line: Option<&StepLine>) -> Option<EventStep<A>> {
        let name = VarName::new(var);
        let kind = match &name {
            None => {
                let e = StoryError::BadName(excerpt(var).into_owned());
                self.problem(line, format!("Set: {e}"));
                None
            }
            Some(name) => {
                let kind = self.decls.kind(name.as_str());
                if kind.is_none() {
                    let e = StoryError::Undeclared(name.clone());
                    self.problem(line, format!("Set: {e}"));
                }
                kind
            }
        };
        let shown = excerpt(value);
        let var = excerpt(var);
        let expr = match Expr::parse(value) {
            Ok(expr) => expr,
            Err(e) => {
                self.problem(line, format!("Set {var}: value \"{shown}\": {e}"));
                return None;
            }
        };
        let characters = self.characters(&expr.characters(), "value", &shown, line);
        let value_kind = match expr.kind_in(self.decls) {
            Ok(k) => Some(k),
            Err(errors) => {
                for e in errors {
                    self.problem(line, format!("Set {var}: value \"{shown}\": {e}"));
                }
                None
            }
        };
        if let (Some(kind), Some(value_kind)) = (kind, value_kind)
            && kind != value_kind
        {
            self.problem(
                line,
                format!(
                    "Set {var}: {var} is {}; its value \"{shown}\" is {}",
                    kind.name(),
                    value_kind.name()
                ),
            );
            return None;
        }
        let (name, _, _) = (name?, kind?, value_kind?);
        characters.then(|| EventStep::set(name, expr))
    }

    /// Reads and checks an `If`'s test, `when`: the test if it reads,
    /// with or without other problems, which fail the check anyway.
    fn test(&mut self, when: &str, line: Option<&StepLine>) -> Option<Test> {
        let shown = excerpt(when);
        let test = match Test::parse(when) {
            Ok(test) => test,
            Err(e) => {
                self.problem(line, format!("If: when \"{shown}\": {e}"));
                return None;
            }
        };
        self.characters(&test.characters(), "when", &shown, line);
        for e in test.check(self.decls) {
            self.problem(line, format!("If: when \"{shown}\": {e}"));
        }
        Some(test)
    }

    /// Whether `characters`, those an expression reads, are none: each is
    /// a problem, as a sequence reads story variables only.
    fn characters(
        &mut self,
        characters: &[&shuyi_core::character::CharacterId],
        field: &str,
        text: &str,
        line: Option<&StepLine>,
    ) -> bool {
        for c in characters {
            self.problem(
                line,
                format!(
                    "{field} \"{text}\": \"{}\" is a character's id; a sequence reads story \
                     variables only, so set one for who is there",
                    excerpt(&c.0)
                ),
            );
        }
        characters.is_empty()
    }
}

/// A `Run` of the sequence at index `to`, at `line` of its file.
#[derive(Debug, Clone, Copy)]
struct Run {
    to: usize,
    line: Option<u32>,
}

/// The `Run`s between the game's sequences: `runs[i]` are sequence `i`'s,
/// in order.
struct Graph<'a, 's, A> {
    files: &'a [SequenceSource<'s, A>],
    /// The sequences' indices, by id, smallest first: a second file of
    /// the same stem is left out.
    order: Vec<usize>,
    runs: Vec<Vec<Run>>,
    /// Each sequence's set of those that run each other (its strongly
    /// connected component).
    set: Vec<usize>,
    /// Whether each set runs in circles: more than one sequence, or one
    /// that runs itself.
    circles: Vec<bool>,
}

impl<'a, 's, A> Graph<'a, 's, A> {
    fn new(
        files: &'a [SequenceSource<'s, A>],
        ids: &BTreeMap<&str, usize>,
        runs: Vec<Vec<Run>>,
    ) -> Self {
        let set = sets(&runs);
        let count = set.iter().copied().max().map_or(0, |m| m + 1);
        let mut size = vec![0usize; count];
        let mut circles = vec![false; count];
        for (from, to) in runs.iter().enumerate() {
            size[set[from]] += 1;
            if to.iter().any(|r| r.to == from) {
                circles[set[from]] = true;
            }
        }
        for (circle, size) in circles.iter_mut().zip(size) {
            *circle |= size > 1;
        }
        Self {
            files,
            order: ids.values().copied().collect(),
            runs,
            set,
            circles,
        }
    }

    fn id(&self, i: usize) -> &'s str {
        self.files[i].stem
    }

    /// Whether `a` and `b` run each other (or `a` itself, when `a` is
    /// `b`): on one circle.
    fn together(&self, a: usize, b: usize) -> bool {
        self.set[a] == self.set[b] && self.circles[self.set[a]]
    }

    /// Reports each set of sequences that run each other in circles once:
    /// at the first `Run` on a circle of its smallest id's sequence, with
    /// that circle and the set's other sequences.
    fn cycles(&self, problems: &mut Vec<ContentError>) {
        let mut reported = vec![false; self.circles.len()];
        for &head in &self.order {
            let set = self.set[head];
            if reported[set] || !self.circles[set] {
                continue;
            }
            reported[set] = true;
            let Some(first) = self.runs[head].iter().find(|r| self.together(head, r.to)) else {
                continue;
            };
            let mut path = vec![head];
            path.extend(self.path(first.to, head));
            let others: Vec<&str> = self
                .order
                .iter()
                .copied()
                .filter(|&i| self.set[i] == set && !path.contains(&i))
                .map(|i| self.id(i))
                .collect();
            let names: Vec<&str> = path.iter().map(|&i| self.id(i)).collect();
            let with = if others.is_empty() {
                String::new()
            } else {
                format!(" ({} run in circles with it too)", others.join(", "))
            };
            problems.push(at(
                self.files[head].file,
                first.line,
                format!(
                    "Run(\"{}\"): a cycle of Runs, {}{with}; a sequence can't run itself, \
                     even through others",
                    self.id(first.to),
                    names.join(" -> ")
                ),
            ));
        }
    }

    /// The shortest path of `Run`s from `from` to `to`, both included,
    /// `to` reachable from `from`.
    fn path(&self, from: usize, to: usize) -> Vec<usize> {
        let mut came: Vec<Option<usize>> = vec![None; self.files.len()];
        let mut queue = VecDeque::from([from]);
        let mut seen = vec![false; self.files.len()];
        seen[from] = true;
        while let Some(i) = queue.pop_front() {
            if i == to {
                break;
            }
            for r in &self.runs[i] {
                // Only a sequence of the circle's set leads back to `to`.
                if !seen[r.to] {
                    seen[r.to] = true;
                    came[r.to] = Some(i);
                    queue.push_back(r.to);
                }
            }
        }
        let mut path = vec![to];
        let mut cur = to;
        while cur != from {
            match came[cur] {
                Some(i) => {
                    path.push(i);
                    cur = i;
                }
                None => break,
            }
        }
        path.reverse();
        path
    }

    /// Reports each sequence at the head of a chain of `Run`s more than
    /// [`MAX_DEPTH`] long, the `Run`s on cycles left out.
    fn depths(&self, problems: &mut Vec<ContentError>) {
        let n = self.files.len();
        // The runs that leave no cycle: they make a graph without one.
        let kept = |from: usize| {
            self.runs[from]
                .iter()
                .filter(move |r| !self.together(from, r.to))
        };
        // Kahn's order: a sequence after every one that runs it.
        let mut into = vec![0usize; n];
        for from in &self.order {
            for r in kept(*from) {
                into[r.to] += 1;
            }
        }
        let mut queue: VecDeque<usize> = self
            .order
            .iter()
            .copied()
            .filter(|&i| into[i] == 0)
            .collect();
        let mut sorted = Vec::with_capacity(n);
        while let Some(i) = queue.pop_front() {
            sorted.push(i);
            for r in kept(i) {
                into[r.to] -= 1;
                if into[r.to] == 0 {
                    queue.push_back(r.to);
                }
            }
        }
        // Each one's longest chain, and the run that starts it.
        let mut depth = vec![1usize; n];
        let mut next: Vec<Option<Run>> = vec![None; n];
        for &i in sorted.iter().rev() {
            for r in kept(i) {
                if depth[r.to] + 1 > depth[i] {
                    depth[i] = depth[r.to] + 1;
                    next[i] = Some(*r);
                }
            }
        }
        for &head in &self.order {
            if depth[head] <= MAX_DEPTH {
                continue;
            }
            let mut chain = vec![self.id(head)];
            let mut cur = head;
            while let Some(r) = next[cur] {
                chain.push(self.id(r.to));
                cur = r.to;
            }
            problems.push(at(
                self.files[head].file,
                next[head].and_then(|r| r.line),
                format!(
                    "runs a chain of {} sequences, {}; at most {MAX_DEPTH} run one inside another",
                    depth[head],
                    chain.join(" -> ")
                ),
            ));
        }
    }
}

/// Each sequence's set of those that run each other, by Tarjan's
/// algorithm without recursion: `runs[i]` are sequence `i`'s.
fn sets(runs: &[Vec<Run>]) -> Vec<usize> {
    const NONE: usize = usize::MAX;
    let n = runs.len();
    let mut index = vec![NONE; n];
    let mut low = vec![0usize; n];
    let mut on_stack = vec![false; n];
    let mut stack = Vec::new();
    let mut set = vec![NONE; n];
    let (mut next_index, mut next_set) = (0usize, 0usize);
    for root in 0..n {
        if index[root] != NONE {
            continue;
        }
        // Each call's sequence and the runs it has yet to follow: an
        // iterator, so no count can stop moving and loop for ever.
        let mut calls = vec![(root, runs[root].iter())];
        index[root] = next_index;
        low[root] = next_index;
        next_index += 1;
        stack.push(root);
        on_stack[root] = true;
        while let Some((v, next)) = calls.last_mut() {
            let v = *v;
            if let Some(run) = next.next() {
                let w = run.to;
                if index[w] == NONE {
                    index[w] = next_index;
                    low[w] = next_index;
                    next_index += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    calls.push((w, runs[w].iter()));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                calls.pop();
                if let Some(&(u, _)) = calls.last() {
                    low[u] = low[u].min(low[v]);
                }
                if low[v] == index[v] {
                    while let Some(w) = stack.pop() {
                        on_stack[w] = false;
                        set[w] = next_set;
                        if w == v {
                            break;
                        }
                    }
                    next_set += 1;
                }
            }
        }
    }
    set
}

#[cfg(test)]
mod tests;
