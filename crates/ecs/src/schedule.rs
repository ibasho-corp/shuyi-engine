//! The schedule: systems run one at a time, in the order added, moved by
//! `.after` and `.before`; each followed by its commands.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::change::SystemTicks;
use crate::command::Run;
use crate::system::{IntoSystem, System};
use crate::world::World;

/// Why a schedule couldn't be built.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScheduleError {
    /// Two parameters of one system borrow one column or resource, one of
    /// them to change it. A query borrows whole columns, whatever its
    /// filters, so the system is split in two.
    Clash {
        /// The system's name.
        system: &'static str,
        /// The first parameter's type, without its paths:
        /// `Query<&mut Pos, With<Frozen>>`.
        first: String,
        /// The second parameter's type (the first's, when one query
        /// borrows the part twice).
        second: String,
        /// The component's or resource's type, without its paths.
        part: String,
    },
    /// `.after` and `.before` order these systems in a loop, each named
    /// after the one before it and the first after the last.
    Cycle {
        /// The systems of the loop, at least two.
        systems: Vec<&'static str>,
    },
    /// `.after` or `.before` names a system the schedule doesn't have.
    Unknown {
        /// The system whose order names it.
        system: &'static str,
        /// The name it gave.
        other: &'static str,
    },
    /// Two systems have one name.
    Duplicate {
        /// The name.
        system: &'static str,
    },
    /// `.after` or `.before` came before any system was added.
    NothingToOrder {
        /// The name it gave.
        other: &'static str,
    },
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Clash {
                system,
                first,
                second,
                part,
            } => write!(
                f,
                "the system `{system}`'s parameters {first} and {second} both borrow {part}, one \
                 of them to change it: a query borrows the whole column, whatever its filters, \
                 so split the system in two"
            ),
            Self::Cycle { systems } => {
                write!(f, "the systems ")?;
                for (at, system) in systems.iter().enumerate() {
                    let joint = match at {
                        0 => "",
                        _ if at + 1 == systems.len() => " and ",
                        _ => ", ",
                    };
                    write!(f, "{joint}`{system}`")?;
                }
                write!(
                    f,
                    " are ordered in a loop by `.after` and `.before`: each runs after the one \
                     before it, and the first after the last"
                )
            }
            Self::Unknown { system, other } => write!(
                f,
                "the system `{system}` is ordered against `{other}`, which the schedule doesn't \
                 have"
            ),
            Self::Duplicate { system } => {
                write!(
                    f,
                    "two systems are named `{system}`: give each a name of its own"
                )
            }
            Self::NothingToOrder { other } => write!(
                f,
                "`.after(\"{other}\")` or `.before(\"{other}\")` came before any system: it \
                 orders the system added last"
            ),
        }
    }
}

impl core::error::Error for ScheduleError {}

/// A system being added: its name, the system, and its order.
struct Pending {
    name: &'static str,
    system: Box<dyn System>,
    after: Vec<&'static str>,
    before: Vec<&'static str>,
}

/// Builds a [`Schedule`]: [`Schedule::builder`].
pub struct ScheduleBuilder {
    systems: Vec<Pending>,
    orphan: Option<&'static str>,
}

impl ScheduleBuilder {
    /// Adds `system` under `name`, after the systems added before it
    /// unless `.after` and `.before` say otherwise. A name is the system's
    /// in the world: the world keeps each system's last run by it, so two
    /// schedules over one world give theirs different names.
    #[must_use]
    pub fn add<P>(mut self, name: &'static str, system: impl IntoSystem<P>) -> Self {
        self.systems.push(Pending {
            name,
            system: system.into_system(),
            after: Vec::new(),
            before: Vec::new(),
        });
        self
    }

    /// Runs the system added last after the system `other`.
    #[must_use]
    pub fn after(mut self, other: &'static str) -> Self {
        match self.systems.last_mut() {
            Some(last) => last.after.push(other),
            None => self.orphan = self.orphan.or(Some(other)),
        }
        self
    }

    /// Runs the system added last before the system `other`.
    #[must_use]
    pub fn before(mut self, other: &'static str) -> Self {
        match self.systems.last_mut() {
            Some(last) => last.before.push(other),
            None => self.orphan = self.orphan.or(Some(other)),
        }
        self
    }

    /// The schedule, once every system's parameters borrow without a
    /// clash and its order holds no loop.
    pub fn build(self) -> Result<Schedule, ScheduleError> {
        if let Some(other) = self.orphan {
            return Err(ScheduleError::NothingToOrder { other });
        }
        for pending in &self.systems {
            if let Some((first, second)) = pending.system.access().clash() {
                return Err(ScheduleError::Clash {
                    system: pending.name,
                    first: short(first.param_name),
                    second: short(second.param_name),
                    part: short(first.part_name),
                });
            }
        }
        let order = order(&self.systems)?;
        let mut systems: Vec<Option<Pending>> = self.systems.into_iter().map(Some).collect();
        let entries = order
            .into_iter()
            .filter_map(|at| systems[at].take())
            .map(|pending| Entry {
                name: pending.name,
                system: pending.system,
            })
            .collect();
        Ok(Schedule { systems: entries })
    }
}

/// A type's name as a person writes it in a system: each path cut to its
/// last part, and no elided lifetime. `shuyi_ecs::query::Query<'_, &mut
/// game::Pos>` is `Query<&mut Pos>`.
pub(crate) fn short(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut word = String::new();
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_alphanumeric() || c == '_' || c == ':' {
            word.push(c);
            continue;
        }
        out.push_str(word.rsplit("::").next().unwrap_or_default());
        word.clear();
        if c == '\'' && chars.peek() == Some(&'_') {
            chars.next();
            // The comma and the space after it.
            if chars.peek() == Some(&',') {
                chars.next();
                if chars.peek() == Some(&' ') {
                    chars.next();
                }
            }
            continue;
        }
        out.push(c);
    }
    out.push_str(word.rsplit("::").next().unwrap_or_default());
    out
}

/// The order the systems run in: the order added, each moved only as far
/// as `.after` and `.before` need. Each system in the order added runs
/// once the systems it runs after have, themselves placed so first.
fn order(systems: &[Pending]) -> Result<Vec<usize>, ScheduleError> {
    let place = |name: &'static str, system: &'static str| {
        systems
            .iter()
            .position(|pending| pending.name == name)
            .ok_or(ScheduleError::Unknown {
                system,
                other: name,
            })
    };
    // `runs_after[b]` holds every `a` that runs before `b`.
    let mut runs_after: Vec<BTreeSet<usize>> = alloc::vec![BTreeSet::new(); systems.len()];
    for (at, pending) in systems.iter().enumerate() {
        if systems[..at].iter().any(|other| other.name == pending.name) {
            return Err(ScheduleError::Duplicate {
                system: pending.name,
            });
        }
        for &other in &pending.after {
            runs_after[at].insert(place(other, pending.name)?);
        }
        for &other in &pending.before {
            runs_after[place(other, pending.name)?].insert(at);
        }
    }
    let mut walk = Walk {
        runs_after: &runs_after,
        state: alloc::vec![Mark::New; systems.len()],
        path: Vec::new(),
        order: Vec::with_capacity(systems.len()),
    };
    for at in 0..systems.len() {
        if let Err(looped) = walk.visit(at) {
            return Err(ScheduleError::Cycle {
                systems: looped.into_iter().map(|at| systems[at].name).collect(),
            });
        }
    }
    Ok(walk.order)
}

/// Where a system is in the walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    New,
    /// On the path: its systems before it are being placed.
    Placing,
    Placed,
}

/// A depth-first walk placing each system after the ones it runs after.
struct Walk<'a> {
    runs_after: &'a [BTreeSet<usize>],
    state: Vec<Mark>,
    /// The systems being placed, each run after by the one before it.
    path: Vec<usize>,
    order: Vec<usize>,
}

impl Walk<'_> {
    /// Places `at` after the systems it runs after; a loop it is on, in
    /// the order its systems would run.
    fn visit(&mut self, at: usize) -> Result<(), Vec<usize>> {
        match self.state[at] {
            Mark::Placed => return Ok(()),
            Mark::Placing => {
                let start = self
                    .path
                    .iter()
                    .position(|&on| on == at)
                    .unwrap_or_default();
                return Err(self.path[start..].iter().rev().copied().collect());
            }
            Mark::New => {}
        }
        self.state[at] = Mark::Placing;
        self.path.push(at);
        for &before in &self.runs_after[at] {
            self.visit(before)?;
        }
        self.path.pop();
        self.state[at] = Mark::Placed;
        self.order.push(at);
        Ok(())
    }
}

/// A system in a schedule.
struct Entry {
    name: &'static str,
    system: Box<dyn System>,
}

/// Systems, run one at a time in their order: each sees what the ones
/// before it wrote, and is followed by its commands.
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use shuyi_ecs::{Query, Schedule, World};
///
/// #[derive(Clone, Serialize, Deserialize)]
/// struct Pos(i32);
/// #[derive(Clone, Serialize, Deserialize)]
/// struct Vel(i32);
///
/// fn step(mut moving: Query<(&mut Pos, &Vel)>) {
///     moving.for_each(|(mut pos, vel)| pos.0 += vel.0);
/// }
///
/// let mut world = World::new();
/// world.register::<Pos>("pos").register::<Vel>("vel");
/// let it = world.spawn((Pos(0), Vel(2)));
/// let mut schedule = Schedule::builder().add("step", step).build()?;
/// schedule.run(&mut world);
/// schedule.run(&mut world);
/// assert_eq!(world.get::<Pos>(it).map(|pos| pos.0), Some(4));
/// # Ok::<(), shuyi_ecs::ScheduleError>(())
/// ```
pub struct Schedule {
    systems: Vec<Entry>,
}

impl Schedule {
    /// A builder: [`ScheduleBuilder::add`] each system, then
    /// [`ScheduleBuilder::build`].
    pub fn builder() -> ScheduleBuilder {
        ScheduleBuilder {
            systems: Vec::new(),
            orphan: None,
        }
    }

    /// The systems' names, in the order they run.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.systems.iter().map(|entry| entry.name)
    }

    /// Runs every system once, in order. Before each, the world's change
    /// tick moves on; after each, the tick moves on again and the system's
    /// commands are applied in the order queued.
    ///
    /// # Panics
    ///
    /// When a system names a component or resource the world hasn't
    /// registered, or a resource it holds no value of. A world a system or
    /// a command panicked in is left part way through its step: a host
    /// that catches the panic loads it again rather than step it on, and
    /// builds its schedule again too, since a system's own values (its
    /// `Local`s, what its closure holds) may keep ids that run never
    /// handed out.
    pub fn run(&mut self, world: &mut World) {
        for entry in &mut self.systems {
            // The tick first: a check it reaches clamps the last run too.
            let this_run = world.advance();
            let ticks = SystemTicks {
                last_run: world.last_run(entry.name),
                this_run,
            };
            let run = Run::new(ticks);
            entry.system.run(world, &run);
            world.set_last_run(entry.name, ticks.this_run);
            world.advance();
            run.apply(world);
        }
    }
}
