//! A game's content as parts that name what they read (ADR-0322). A part is
//! a function that reads one value from the bundle; the types of its other
//! arguments are the parts it reads. From that alone [`ContentParts`] gives
//! a [`ContentLoader`], which runs each part after those it reads, skips
//! what reads a part that failed (so each problem is told once), loads in
//! steps behind a loading card, and reads again only what a changed file
//! touches.
//!
//! A farm whose shops sell its items:
//!
//! ```
//! use std::sync::Arc;
//!
//! use shuyi_assets::bundle::{Bundle, Layer};
//! use shuyi_assets::content_parts::ContentParts;
//! use shuyi_assets::{ContentError, parse_ron};
//!
//! struct Items(Vec<String>);
//! struct Shops(Vec<String>);
//!
//! fn load_items(bundle: &Bundle) -> Result<Items, Vec<ContentError>> {
//!     let (file, text) = bundle.source("items.ron").map_err(|e| vec![e])?;
//!     Ok(Items(parse_ron(&file, &text).map_err(|e| vec![e])?))
//! }
//!
//! fn load_shops(bundle: &Bundle, items: &Items) -> Result<Shops, Vec<ContentError>> {
//!     let (file, text) = bundle.source("shops.ron").map_err(|e| vec![e])?;
//!     let sold: Vec<String> = parse_ron(&file, &text).map_err(|e| vec![e])?;
//!     match sold.iter().find(|id| !items.0.contains(id)) {
//!         Some(id) => Err(vec![ContentError::new(file, format!("no item \"{id}\""))]),
//!         None => Ok(Shops(sold)),
//!     }
//! }
//!
//! fn shops_sell(_items: &Items, shops: &Shops) -> Vec<ContentError> {
//!     let empty = shops.0.is_empty();
//!     empty.then(|| ContentError::new("shops.ron", "sells nothing")).into_iter().collect()
//! }
//!
//! fn farm(bundle: &Bundle) -> Result<Arc<Shops>, Vec<ContentError>> {
//!     let parts = ContentParts::new()
//!         .part(load_shops)
//!         .part(load_items)
//!         .check(shops_sell)
//!         .build()?;
//!     Ok(parts.load(bundle)?.get())
//! }
//!
//! static GOOD: &[(&str, &[u8])] =
//!     &[("items.ron", b"[\"egg\"]"), ("shops.ron", b"[\"egg\"]")];
//! assert_eq!(farm(&Bundle::new(vec![Layer::table("files", GOOD)])).unwrap().0, ["egg"]);
//!
//! // The items don't read, so the shops aren't checked against them.
//! static BROKEN: &[(&str, &[u8])] =
//!     &[("items.ron", b"[egg]"), ("shops.ron", b"[\"egg\"]")];
//! let Err(errors) = farm(&Bundle::new(vec![Layer::table("files", BROKEN)])) else {
//!     panic!("the items are broken");
//! };
//! assert_eq!(errors.len(), 1);
//! assert_eq!(errors[0].file, "files/items.ron");
//! ```
//!
//! What a game does with the values is its own: they are handed out as
//! [`Arc`]s, and nothing here is a store to read from as the game plays. One
//! value that stands alone is simpler as a [`Hot`](crate::hot).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use core::any::{Any, TypeId, type_name};
use core::fmt;

use crate::bundle::Bundle;
use crate::error::ContentError;
use crate::prelude::*;

mod functions;
#[cfg(feature = "std")]
mod reload;
#[cfg(test)]
mod tests;

pub use functions::{CheckFn, PartFn};
#[cfg(feature = "std")]
pub use reload::NewValues;

/// A part's value, whatever its type.
type Value = Arc<dyn Any + Send + Sync>;

/// A type as the list knows it: what tells parts apart, and its name.
#[doc(hidden)]
#[derive(Debug, Clone, Copy)]
pub struct PartType {
    id: TypeId,
    name: &'static str,
}

impl PartType {
    fn of<T: Any>() -> Self {
        Self {
            id: TypeId::of::<T>(),
            name: type_name::<T>(),
        }
    }
}

/// The values made so far, by type.
#[doc(hidden)]
#[derive(Clone, Default)]
pub struct Values(BTreeMap<TypeId, Value>);

impl Values {
    /// The `T` made, unless its part failed or didn't run.
    fn get<T: Any>(&self) -> Option<&T> {
        self.0.get(&TypeId::of::<T>())?.downcast_ref()
    }
}

/// What a part or a check gave.
struct Answer {
    /// A part's value.
    value: Option<Value>,
    /// Whether what reads it is skipped, and the load fails.
    failed: bool,
    /// What is wrong, or warnings alone when it didn't fail.
    problems: Vec<ContentError>,
}

/// The steps of a part in steps, each `None` until the last.
type Steps = Box<dyn FnMut() -> Option<Answer>>;

/// A part begun: over at once, or going on in steps.
enum Begun {
    Over(Answer),
    Steps(Steps),
}

/// What begins a part or a check, or `None` when a part it reads has no
/// value.
type Begin = Box<dyn Fn(&Bundle, &Values) -> Option<Begun> + Send + Sync>;

/// A part or a check of the list.
struct Node {
    /// What the list calls it: a part by its value's type, a check by its
    /// function.
    name: &'static str,
    /// The name of its function.
    function: &'static str,
    /// What a part makes; a check makes nothing.
    makes: Option<PartType>,
    /// The parts it reads.
    reads: Vec<PartType>,
    begin: Begin,
}

/// What the part `name` gave as its function's `result`.
fn part_answer<T>(name: &str, result: Result<T, Vec<ContentError>>) -> Answer
where
    T: Any + Send + Sync,
{
    match result {
        Ok(value) => Answer {
            value: Some(Arc::new(value)),
            failed: false,
            problems: Vec::new(),
        },
        Err(mut problems) => {
            // A load never fails without a word.
            if problems.is_empty() {
                problems.push(ContentError::new(name, "didn't load, and gave no problem"));
            }
            Answer {
                value: None,
                failed: true,
                problems,
            }
        }
    }
}

/// What a step of a part in steps says ([`ContentParts::part_in_steps`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PartStep<T> {
    /// More steps are to come: the next call runs the next.
    More,
    /// The part is over: its value, or every problem with it.
    Done(Result<T, Vec<ContentError>>),
}

/// The list of a game's parts and checks, until [`build`](Self::build) makes
/// it a [`ContentLoader`] (the [module docs](self)).
#[derive(Default)]
pub struct ContentParts {
    nodes: Vec<Node>,
}

impl ContentParts {
    /// An empty list.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the part `load` makes: `fn(&Bundle, &A, &B, …) -> Result<T,
    /// Vec<ContentError>>`, which reads the parts `A`, `B`, … (up to eight)
    /// of the same list. The part is named by its type `T`, so a list has
    /// one of each: wrap a second `Vec<String>` in a type of its own. Its
    /// place in the list decides the order of the problems, not when it
    /// runs.
    #[must_use]
    pub fn part<M, T, F>(self, load: F) -> Self
    where
        T: Any + Send + Sync,
        F: PartFn<M, Out = Result<T, Vec<ContentError>>>,
    {
        self.with_part::<T, M, F>(move |bundle, values| {
            let result = load.call(bundle, values)?;
            Some(Begun::Over(part_answer(type_name::<T>(), result)))
        })
    }

    /// Adds a part that is long by itself: `begin` takes what
    /// [`part`](Self::part)'s function does, and gives a closure that
    /// [`ContentLoad::step`] calls until it says [`PartStep::Done`]. The
    /// closure keeps what it needs of the arguments.
    ///
    /// A function that returns `impl FnMut() -> PartStep<T>` adds `+ use<>`,
    /// which says it borrows from no argument.
    ///
    /// ```
    /// use shuyi_assets::bundle::{Bundle, Layer};
    /// use shuyi_assets::content_parts::{ContentParts, PartStep};
    ///
    /// struct Squares(Vec<u32>);
    ///
    /// fn squares(_bundle: &Bundle) -> impl FnMut() -> PartStep<Squares> + use<> {
    ///     let mut made = Vec::new();
    ///     let mut next = 0..1000;
    ///     move || {
    ///         // A hundred a step.
    ///         made.extend(next.by_ref().take(100).map(|n| n * n));
    ///         if next.is_empty() {
    ///             PartStep::Done(Ok(Squares(core::mem::take(&mut made))))
    ///         } else {
    ///             PartStep::More
    ///         }
    ///     }
    /// }
    ///
    /// let parts = ContentParts::new().part_in_steps(squares).build().unwrap();
    /// let loaded = parts.load(&Bundle::new(Vec::new())).unwrap();
    /// assert_eq!(loaded.get::<Squares>().0[30], 900);
    /// ```
    #[must_use]
    pub fn part_in_steps<M, T, S, F>(self, begin: F) -> Self
    where
        T: Any + Send + Sync,
        S: FnMut() -> PartStep<T> + 'static,
        F: PartFn<M, Out = S>,
    {
        self.with_part::<T, M, F>(move |bundle, values| {
            let mut step = begin.call(bundle, values)?;
            Some(Begun::Steps(Box::new(move || match step() {
                PartStep::More => None,
                PartStep::Done(result) => Some(part_answer(type_name::<T>(), result)),
            })))
        })
    }

    /// Adds the part of type `T` that `F` loads, begun by `begin`.
    fn with_part<T: Any, M, F: PartFn<M>>(
        mut self,
        begin: impl Fn(&Bundle, &Values) -> Option<Begun> + Send + Sync + 'static,
    ) -> Self {
        let makes = PartType::of::<T>();
        self.nodes.push(Node {
            name: makes.name,
            function: type_name::<F>(),
            makes: Some(makes),
            reads: F::reads(),
            begin: Box::new(begin),
        });
        self
    }

    /// Adds a check over parts that are made already: `fn(&A, &B, …) ->
    /// Vec<ContentError>`, of one to eight of them. An error it gives fails
    /// the load. A warning ([`ContentError::as_warning`]) doesn't, and is in
    /// [`Loaded::warnings`].
    #[must_use]
    pub fn check<M, F: CheckFn<M>>(mut self, check: F) -> Self {
        let name = type_name::<F>();
        self.nodes.push(Node {
            name,
            function: name,
            makes: None,
            reads: F::reads(),
            begin: Box::new(move |_, values| {
                let problems = check.call(values)?;
                Some(Begun::Over(Answer {
                    value: None,
                    failed: problems.iter().any(|problem| !problem.warning),
                    problems,
                }))
            }),
        });
        self
    }

    /// The loader of the whole list, in the order its parts need.
    ///
    /// # Errors
    ///
    /// The first thing wrong with the list itself, which no file can mend: a
    /// part made twice, one that nothing makes, or parts that read each
    /// other in a circle.
    pub fn build(self) -> Result<ContentLoader, BadParts> {
        let nodes = self.nodes;
        let mut makers: BTreeMap<TypeId, &Node> = BTreeMap::new();
        for node in &nodes {
            let Some(key) = node.makes else { continue };
            if let Some(first) = makers.insert(key.id, node) {
                return Err(BadParts::Double {
                    part: key.name,
                    first: first.function,
                    second: node.function,
                });
            }
        }
        for node in &nodes {
            if let Some(key) = node.reads.iter().find(|key| !makers.contains_key(&key.id)) {
                return Err(BadParts::Missing {
                    part: key.name,
                    reader: node.function,
                });
            }
        }
        let mut order = Vec::new();
        let mut made = BTreeSet::new();
        let mut left: Vec<usize> = (0..nodes.len()).collect();
        while let Some(next) = left
            .iter()
            .position(|&at| nodes[at].reads.iter().all(|key| made.contains(&key.id)))
        {
            let at = left.remove(next);
            made.extend(nodes[at].makes.map(|key| key.id));
            order.push(at);
        }
        if let Some(&at) = left.first() {
            let parts = circle(&nodes[at], &makers, &made);
            return Err(BadParts::Circle { parts });
        }
        drop(makers);
        Ok(ContentLoader(Arc::new(Plan { nodes, order })))
    }
}

impl fmt::Debug for ContentParts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_names("ContentParts", &self.nodes, f)
    }
}

/// The names of the parts of a circle that `from`, a part or a check that
/// can't run, reads its way into: each reads the next, and the last the
/// first. `made` are the parts that can run.
fn circle(
    from: &Node,
    makers: &BTreeMap<TypeId, &Node>,
    made: &BTreeSet<TypeId>,
) -> Vec<&'static str> {
    let mut path: Vec<PartType> = Vec::new();
    let mut node = from;
    // What can't run reads a part that can't either, so the walk goes on
    // until it meets a part again.
    while let Some(&key) = node.reads.iter().find(|key| !made.contains(&key.id)) {
        if let Some(start) = path.iter().position(|past| past.id == key.id) {
            path.drain(..start);
            break;
        }
        path.push(key);
        let Some(maker) = makers.get(&key.id) else {
            break;
        };
        node = maker;
    }
    path.iter().map(|key| key.name).collect()
}

/// `nodes`' names, for a `Debug` of what holds them.
fn fmt_names(what: &str, nodes: &[Node], f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let names: Vec<&str> = nodes.iter().map(|node| node.name).collect();
    f.debug_tuple(what).field(&names).finish()
}

/// What is wrong with a list of parts ([`ContentParts::build`]): a mistake in
/// the game's code, not in its files. `?` makes it a [`ContentError`] too, in
/// a function that reads a game's files.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BadParts {
    /// Two parts are of one type.
    #[error("{first} and {second} both make {part}: wrap one in a type of its own")]
    Double {
        /// The type.
        part: &'static str,
        /// The first function that makes it.
        first: &'static str,
        /// The second.
        second: &'static str,
    },
    /// A part or a check reads a part that isn't in the list.
    #[error("{reader} reads {part}, which no part makes")]
    Missing {
        /// The type no part makes.
        part: &'static str,
        /// The function that reads it.
        reader: &'static str,
    },
    /// Parts read each other in a circle, so none can be first.
    #[error("parts read each other in a circle: {}", parts.join(", which reads "))]
    Circle {
        /// Their types: each reads the next, and the last reads the first.
        parts: Vec<&'static str>,
    },
}

impl From<BadParts> for Vec<ContentError> {
    fn from(bad: BadParts) -> Self {
        vec![ContentError::new("the game's parts", bad.to_string())]
    }
}

/// The parts and checks, and the order they run in.
struct Plan {
    /// As the game listed them.
    nodes: Vec<Node>,
    /// Places in `nodes`, each after those it reads.
    order: Vec<usize>,
}

/// Loads a game's parts ([`ContentParts::build`]). Cloning it is cheap.
#[derive(Clone)]
pub struct ContentLoader(Arc<Plan>);

impl ContentLoader {
    /// Every part of `bundle`, at once.
    ///
    /// # Errors
    ///
    /// Every problem of the parts and checks that could run, and the names
    /// of those that couldn't.
    pub fn load(&self, bundle: &Bundle) -> Result<Loaded, LoadProblems> {
        self.start(bundle).finish()
    }

    /// A load of `bundle` in steps, for a loading card: the same values and
    /// the same problems as [`load`](Self::load)'s. None has run yet.
    ///
    /// On a platform, `Start::in_steps` calls it:
    ///
    /// ```text
    /// let mut load = parts.start(&bundle);
    /// move || match load.step() {
    ///     ContentStep::Of { done, of } => Progress::Of { done, of },
    ///     ContentStep::Done(loaded) => Progress::done(
    ///         loaded.map_err(|problems| problems.to_string()).and_then(game),
    ///     ),
    /// }
    /// ```
    #[must_use]
    pub fn start(&self, bundle: &Bundle) -> ContentLoad {
        ContentLoad {
            plan: Arc::clone(&self.0),
            bundle: bundle.clone(),
            values: Values::default(),
            ran: self.0.nodes.iter().map(|_| Ran::default()).collect(),
            todo: self.0.order.clone(),
            done: 0,
            steps: None,
        }
    }
}

impl fmt::Debug for ContentLoader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_names("ContentLoader", &self.0.nodes, f)
    }
}

/// How a part or a check's last run went.
#[derive(Debug, Clone, Default)]
struct Ran {
    /// A part it reads had no value, so it didn't run.
    skipped: bool,
    /// It ran and has errors.
    failed: bool,
    /// Its errors and warnings.
    problems: Vec<ContentError>,
    /// The files it asked for, found or not (none without `std`).
    reads: BTreeSet<String>,
}

/// What `f` gives, and the files it asked a bundle for, found or not
/// (without `std`, none is known).
fn asked<T>(f: impl FnOnce() -> T) -> (T, BTreeSet<String>) {
    #[cfg(feature = "std")]
    {
        let (value, reads) = crate::bundle::reads_of(f);
        (value, reads.asked)
    }
    #[cfg(not(feature = "std"))]
    (f(), BTreeSet::new())
}

/// How far a load in steps is ([`ContentLoad::step`]).
#[derive(Debug)]
pub enum ContentStep {
    /// More steps are to come.
    Of {
        /// The parts and checks that are over, those skipped included.
        done: u32,
        /// All the parts and checks.
        of: u32,
    },
    /// The load is over.
    Done(Result<Loaded, LoadProblems>),
}

/// A load in steps ([`ContentLoader::start`]).
pub struct ContentLoad {
    plan: Arc<Plan>,
    bundle: Bundle,
    values: Values,
    /// How each of the plan's nodes ran.
    ran: Vec<Ran>,
    /// The nodes this load runs, in order.
    todo: Vec<usize>,
    /// How many of `todo` are over.
    done: usize,
    /// The rest of the part that is under way, if it goes in steps.
    steps: Option<Steps>,
}

impl ContentLoad {
    /// Runs the next part or check, or the next step of a part in steps, and
    /// says how many are over. The step that ends the last one gives what
    /// was loaded, and so does each call after it.
    pub fn step(&mut self) -> ContentStep {
        self.run_next();
        if self.done < self.todo.len() {
            let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            ContentStep::Of {
                done: count(self.done),
                of: count(self.todo.len()),
            }
        } else {
            ContentStep::Done(self.result())
        }
    }

    /// Runs every step left, and gives what was loaded.
    ///
    /// # Errors
    ///
    /// As [`ContentLoader::load`]'s.
    pub fn finish(mut self) -> Result<Loaded, LoadProblems> {
        while self.done < self.todo.len() {
            self.run_next();
        }
        self.result()
    }

    /// Runs one step of the node that is next, if one is left.
    fn run_next(&mut self) {
        let Some(&at) = self.todo.get(self.done) else {
            return;
        };
        let node = &self.plan.nodes[at];
        let steps = self.steps.take();
        let (begun, reads) = asked(|| {
            let begun = match steps {
                Some(steps) => Begun::Steps(steps),
                None => (node.begin)(&self.bundle, &self.values)?,
            };
            Some(match begun {
                Begun::Steps(mut steps) => match steps() {
                    Some(answer) => Begun::Over(answer),
                    None => Begun::Steps(steps),
                },
                over @ Begun::Over(_) => over,
            })
        });
        let ran = &mut self.ran[at];
        ran.reads.extend(reads);
        match begun {
            Some(Begun::Steps(steps)) => {
                self.steps = Some(steps);
                return;
            }
            Some(Begun::Over(answer)) => {
                ran.failed = answer.failed;
                ran.problems = answer.problems;
                if let (Some(key), Some(value)) = (node.makes, answer.value) {
                    self.values.0.insert(key.id, value);
                }
            }
            None => ran.skipped = true,
        }
        self.done += 1;
    }

    /// What the nodes of `todo`, all over, made.
    fn result(&self) -> Result<Loaded, LoadProblems> {
        let mut todo = self.todo.clone();
        todo.sort_unstable();
        let ran = || todo.iter().map(|&at| (&self.plan.nodes[at], &self.ran[at]));
        if !ran().any(|(_, ran)| ran.failed) {
            return Ok(Loaded {
                plan: Arc::clone(&self.plan),
                values: self.values.clone(),
                ran: self.ran.clone(),
                #[cfg(feature = "std")]
                missed: BTreeSet::new(),
            });
        }
        let mut errors: Vec<ContentError> = Vec::new();
        for problem in ran().flat_map(|(_, ran)| &ran.problems) {
            // Two parts that read one broken file both give its error.
            if !errors.contains(problem) {
                errors.push(problem.clone());
            }
        }
        let skipped = ran().filter(|(_, ran)| ran.skipped);
        Err(LoadProblems {
            errors,
            skipped: skipped.map(|(node, _)| node.name).collect(),
        })
    }
}

impl fmt::Debug for ContentLoad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContentLoad")
            .field("done", &self.done)
            .field("of", &self.todo.len())
            .finish_non_exhaustive()
    }
}

/// Why a load or a reload of a game's parts failed. `?` makes it its
/// [`errors`](Self::errors) in a function that gives those.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LoadProblems {
    /// Every problem of the parts and checks that ran, in the list's order,
    /// an equal one once. A check's warnings are among them.
    pub errors: Vec<ContentError>,
    /// Those that didn't run, as a part they read failed, in the list's
    /// order: a part by its type's name, a check by its function's. They may
    /// have problems of their own, which show once the errors are mended.
    pub skipped: Vec<&'static str>,
}

impl fmt::Display for LoadProblems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.errors.len();
        write!(f, "{n} content error{}:", if n == 1 { "" } else { "s" })?;
        for error in &self.errors {
            write!(f, "\n  {error}")?;
        }
        if !self.skipped.is_empty() {
            write!(f, "\nnot checked yet: {}", self.skipped.join(", "))?;
        }
        Ok(())
    }
}

impl core::error::Error for LoadProblems {}

impl From<LoadProblems> for Vec<ContentError> {
    fn from(problems: LoadProblems) -> Self {
        problems.errors
    }
}

/// A game's parts, loaded ([`ContentLoader::load`]). The game takes the
/// values it plays with ([`get`](Self::get)) and keeps them itself; it keeps
/// this only to [`reload`](Self::reload) in a debug build.
pub struct Loaded {
    plan: Arc<Plan>,
    values: Values,
    ran: Vec<Ran>,
    /// The changed files of the reloads that failed since the last good one.
    #[cfg(feature = "std")]
    missed: BTreeSet<String>,
}

impl Loaded {
    /// The part of type `T`. After a [`reload`](Self::reload) it may be
    /// another: what was handed out before doesn't change.
    ///
    /// # Panics
    ///
    /// When the list has no part of type `T`: a mistake in the code, which
    /// the first load shows. [`find`](Self::find) gives `None` instead.
    #[must_use]
    #[track_caller]
    pub fn get<T: Any + Send + Sync>(&self) -> Arc<T> {
        match self.find() {
            Some(value) => value,
            None => panic!("the list has no part {}", type_name::<T>()),
        }
    }

    /// The part of type `T`, if the list has one.
    #[must_use]
    pub fn find<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        let value = self.values.0.get(&TypeId::of::<T>())?;
        Arc::clone(value).downcast().ok()
    }

    /// The warnings the checks gave, in the list's order.
    pub fn warnings(&self) -> impl Iterator<Item = &ContentError> {
        self.ran.iter().flat_map(|ran| &ran.problems)
    }
}

impl fmt::Debug for Loaded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_names("Loaded", &self.plan.nodes, f)
    }
}
