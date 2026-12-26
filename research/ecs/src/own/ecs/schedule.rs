//! Systems and the schedule. A system is a plain function whose
//! parameters are [`Param`]s ([`Query`], [`Res`], [`ResMut`],
//! [`Commands`]); the [`Schedule`] runs its systems one at a time, in the
//! order they were added. Before each, the world's change tick moves on;
//! after each, the system's commands are applied in the order queued.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::marker::PhantomData;

use super::change::SystemTicks;
use super::command::{Command, Commands};
use super::query::{Fetch, Filter, Query};
use super::resource::{Res, ResMut};
use super::world::World;

/// What a system's parameters are made from during one run.
pub struct Run {
    ticks: SystemTicks,
    queue: RefCell<Vec<Command>>,
}

/// A parameter of a system: made from the world for each run.
pub trait Param {
    /// The parameter, borrowing the world for the run.
    type Item<'w>;
    /// Makes it.
    fn fetch<'w>(world: &'w World, run: &'w Run) -> Self::Item<'w>;
}

impl<Q: Fetch + 'static, F: Filter + 'static> Param for Query<'_, Q, F> {
    type Item<'w> = Query<'w, Q, F>;
    fn fetch<'w>(world: &'w World, run: &'w Run) -> Self::Item<'w> {
        Query::new(world, run.ticks)
    }
}

impl<T: 'static> Param for Res<'_, T> {
    type Item<'w> = Res<'w, T>;
    fn fetch<'w>(world: &'w World, _: &'w Run) -> Self::Item<'w> {
        world.resource::<T>()
    }
}

impl<T: 'static> Param for ResMut<'_, T> {
    type Item<'w> = ResMut<'w, T>;
    fn fetch<'w>(world: &'w World, _: &'w Run) -> Self::Item<'w> {
        world.resource_mut::<T>()
    }
}

impl Param for Commands<'_> {
    type Item<'w> = Commands<'w>;
    fn fetch<'w>(_: &'w World, run: &'w Run) -> Self::Item<'w> {
        Commands { queue: &run.queue }
    }
}

/// A system the schedule can run.
pub trait System {
    /// Runs it once over `world`.
    fn run(&mut self, world: &World, run: &Run);
}

/// A function that can be a system, its parameters being `P`.
pub trait IntoSystem<P> {
    /// It, as a system.
    fn into_system(self) -> Box<dyn System>;
}

struct FnSystem<Func, P> {
    func: Func,
    params: PhantomData<fn() -> P>,
}

macro_rules! systems {
    ($($P:ident),*) => {
        impl<Func: 'static, $($P: Param + 'static),*> System for FnSystem<Func, ($($P,)*)>
        where
            for<'a> &'a mut Func: FnMut($($P),*) + FnMut($($P::Item<'_>),*),
        {
            #[allow(non_snake_case, unused_variables)]
            fn run(&mut self, world: &World, run: &Run) {
                fn call<$($P),*>(mut func: impl FnMut($($P),*), $($P: $P),*) {
                    func($($P),*);
                }
                call(&mut self.func, $($P::fetch(world, run)),*);
            }
        }

        impl<Func: 'static, $($P: Param + 'static),*> IntoSystem<($($P,)*)> for Func
        where
            for<'a> &'a mut Func: FnMut($($P),*) + FnMut($($P::Item<'_>),*),
        {
            fn into_system(self) -> Box<dyn System> {
                Box::new(FnSystem { func: self, params: PhantomData::<fn() -> ($($P,)*)> })
            }
        }
    };
}
systems!();
systems!(A);
systems!(A, B);
systems!(A, B, C);
systems!(A, B, C, D);
systems!(A, B, C, D, E);
systems!(A, B, C, D, E, F);

/// A system in a schedule: its name, and the change tick of its last run.
struct Entry {
    name: &'static str,
    system: Box<dyn System>,
    last_run: u32,
}

/// Systems run one at a time, in the order they were added.
#[derive(Default)]
pub struct Schedule {
    systems: Vec<Entry>,
}

impl Schedule {
    /// Adds `system` after the others, under `name`.
    pub fn add<P>(&mut self, name: &'static str, system: impl IntoSystem<P>) -> &mut Self {
        self.systems.push(Entry {
            name,
            system: system.into_system(),
            last_run: 0,
        });
        self
    }

    /// The systems' names, in order.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.systems.iter().map(|entry| entry.name)
    }

    /// Runs every system once, in order, each followed by its commands.
    pub fn run(&mut self, world: &mut World) {
        for entry in &mut self.systems {
            world.change_tick += 1;
            let run = Run {
                ticks: SystemTicks {
                    last_run: entry.last_run,
                    this_run: world.change_tick,
                },
                queue: RefCell::new(Vec::new()),
            };
            entry.system.run(world, &run);
            entry.last_run = run.ticks.this_run;
            // The commands get a tick of their own, after the system's: so
            // the system sees what it queued on its next run, and what is
            // written between runs (a spawn by the host) is new to the
            // last system too.
            world.change_tick += 1;
            for command in run.queue.into_inner() {
                command(world);
            }
        }
    }

    /// Makes every system treat what `world` holds now as seen: for a
    /// world just loaded from text, whose components carry no history.
    pub fn mark_seen(&mut self, world: &World) {
        for entry in &mut self.systems {
            entry.last_run = world.change_tick;
        }
    }
}
