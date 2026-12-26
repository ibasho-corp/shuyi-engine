//! Queries: what a system reads and writes ([`Fetch`]: `&T`, `&mut T`,
//! `Option<&T>`, [`Has<T>`], [`Entity`], and tuples of them) and which
//! entities it visits ([`Filter`]: [`With<T>`], [`Without<T>`],
//! [`Added<T>`](super::change::Added), [`Changed<T>`](super::change::Changed),
//! and tuples of them, all of which must hold).
//!
//! **The iteration order rule.** A query visits entities in the dense
//! order of the shortest column it requires (a `&T` or `&mut T` in the
//! fetch; a `With`, `Added` or `Changed` in the filter), the first named on
//! a tie, the fetch before the filter; when it requires none, in entity
//! index order. A column's dense order is its insertion order, a removal
//! moving the last element into the hole. So the order is a function of
//! the world's spawns, despawns, inserts and removes, in their order, and
//! of nothing else: no hash, no address, no `TypeId`.
//!
//! Queries borrow columns through `&World` (a `RefCell` per column): `&T`
//! shares, `&mut T` borrows alone, filters borrow no values. Two queries
//! of one system that clash on a column panic when the system runs.

use alloc::vec::Vec;
use core::any::type_name;
use core::cell::{Ref, RefMut};
use core::marker::PhantomData;

use super::change::{Mut, SystemTicks};
use super::column::Column;
use super::entity::Entity;
use super::world::World;

/// What a query hands out for each entity.
pub trait Fetch {
    /// The columns it borrowed.
    type State<'w>;
    /// What it hands out for one entity.
    type Item<'a>;
    /// Borrows its columns.
    fn borrow(world: &World) -> Self::State<'_>;
    /// The entities of the shortest column it requires, if any.
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]>;
    /// `entity`'s item, if it holds what the fetch requires.
    fn fetch<'a>(
        state: &'a mut Self::State<'_>,
        entity: Entity,
        now: u32,
    ) -> Option<Self::Item<'a>>;
}

/// Which entities a query visits.
pub trait Filter {
    /// The columns it reads (ticks and membership, never values).
    type State<'w>;
    /// Finds its columns.
    fn borrow(world: &World) -> Self::State<'_>;
    /// The entities of the shortest column it requires, if any.
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]>;
    /// Whether `entity` passes.
    fn matches(state: &Self::State<'_>, entity: Entity, ticks: SystemTicks) -> bool;
}

/// A fetch: whether the entity holds a `T`.
pub struct Has<T>(PhantomData<T>);
/// A filter: the entity holds a `T`.
pub struct With<T>(PhantomData<T>);
/// A filter: the entity holds no `T`.
pub struct Without<T>(PhantomData<T>);

fn read<T: 'static>(world: &World) -> (&Column<T>, Ref<'_, Vec<T>>) {
    let column = world.column::<T>();
    match column.data().try_borrow() {
        Ok(data) => (column, data),
        Err(_) => panic!("{} is borrowed to change", type_name::<T>()),
    }
}

impl<T: 'static> Fetch for &T {
    type State<'w> = (&'w Column<T>, Ref<'w, Vec<T>>);
    type Item<'a> = &'a T;
    fn borrow(world: &World) -> Self::State<'_> {
        read(world)
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.0.entities())
    }
    fn fetch<'a>(state: &'a mut Self::State<'_>, entity: Entity, _: u32) -> Option<&'a T> {
        Some(&state.1[state.0.place(entity)?])
    }
}

impl<T: 'static> Fetch for &mut T {
    type State<'w> = (&'w Column<T>, RefMut<'w, Vec<T>>);
    type Item<'a> = Mut<'a, T>;
    fn borrow(world: &World) -> Self::State<'_> {
        let column = world.column::<T>();
        match column.data().try_borrow_mut() {
            Ok(data) => (column, data),
            Err(_) => panic!("{} is borrowed twice", type_name::<T>()),
        }
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.0.entities())
    }
    fn fetch<'a>(state: &'a mut Self::State<'_>, entity: Entity, now: u32) -> Option<Mut<'a, T>> {
        let column: &Column<T> = state.0;
        let place = column.place(entity)?;
        Some(Mut {
            value: &mut state.1[place],
            changed: &column.ticks(place).changed,
            now,
        })
    }
}

impl<T: 'static> Fetch for Option<&T> {
    type State<'w> = (&'w Column<T>, Ref<'w, Vec<T>>);
    type Item<'a> = Option<&'a T>;
    fn borrow(world: &World) -> Self::State<'_> {
        read(world)
    }
    fn dense<'w>(_: &Self::State<'w>) -> Option<&'w [Entity]> {
        None
    }
    fn fetch<'a>(state: &'a mut Self::State<'_>, entity: Entity, _: u32) -> Option<Self::Item<'a>> {
        Some(state.0.place(entity).map(|place| &state.1[place]))
    }
}

impl<T: 'static> Fetch for Has<T> {
    type State<'w> = &'w Column<T>;
    type Item<'a> = bool;
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(_: &Self::State<'w>) -> Option<&'w [Entity]> {
        None
    }
    fn fetch(state: &mut Self::State<'_>, entity: Entity, _: u32) -> Option<bool> {
        Some(state.place(entity).is_some())
    }
}

impl Fetch for Entity {
    type State<'w> = ();
    type Item<'a> = Entity;
    fn borrow(_: &World) -> Self::State<'_> {}
    fn dense<'w>((): &Self::State<'w>) -> Option<&'w [Entity]> {
        None
    }
    fn fetch(_: &mut Self::State<'_>, entity: Entity, _: u32) -> Option<Entity> {
        Some(entity)
    }
}

impl<T: 'static> Filter for With<T> {
    type State<'w> = &'w Column<T>;
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.entities())
    }
    fn matches(state: &Self::State<'_>, entity: Entity, _: SystemTicks) -> bool {
        state.place(entity).is_some()
    }
}

impl<T: 'static> Filter for Without<T> {
    type State<'w> = &'w Column<T>;
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(_: &Self::State<'w>) -> Option<&'w [Entity]> {
        None
    }
    fn matches(state: &Self::State<'_>, entity: Entity, _: SystemTicks) -> bool {
        state.place(entity).is_none()
    }
}

/// The shorter of two drivers, `a` on a tie.
fn shorter<'w>(a: Option<&'w [Entity]>, b: Option<&'w [Entity]>) -> Option<&'w [Entity]> {
    match (a, b) {
        (Some(a), Some(b)) if b.len() < a.len() => Some(b),
        (None, b) => b,
        (a, _) => a,
    }
}

macro_rules! tuples {
    ($($T:ident),*) => {
        #[allow(non_snake_case, unused_variables, unused_mut, clippy::unused_unit)]
        impl<$($T: Fetch),*> Fetch for ($($T,)*) {
            type State<'w> = ($($T::State<'w>,)*);
            type Item<'a> = ($($T::Item<'a>,)*);
            fn borrow(world: &World) -> Self::State<'_> {
                ($($T::borrow(world),)*)
            }
            fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
                let ($($T,)*) = state;
                let mut best = None;
                $(best = shorter(best, $T::dense($T));)*
                best
            }
            fn fetch<'a>(
                state: &'a mut Self::State<'_>,
                entity: Entity,
                now: u32,
            ) -> Option<Self::Item<'a>> {
                let ($($T,)*) = state;
                Some(($($T::fetch($T, entity, now)?,)*))
            }
        }

        #[allow(non_snake_case, unused_variables, unused_mut, clippy::unused_unit)]
        impl<$($T: Filter),*> Filter for ($($T,)*) {
            type State<'w> = ($($T::State<'w>,)*);
            fn borrow(world: &World) -> Self::State<'_> {
                ($($T::borrow(world),)*)
            }
            fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
                let ($($T,)*) = state;
                let mut best = None;
                $(best = shorter(best, $T::dense($T));)*
                best
            }
            fn matches(state: &Self::State<'_>, entity: Entity, ticks: SystemTicks) -> bool {
                let ($($T,)*) = state;
                true $(&& $T::matches($T, entity, ticks))*
            }
        }
    };
}
tuples!();
tuples!(A);
tuples!(A, B);
tuples!(A, B, C);
tuples!(A, B, C, D);
tuples!(A, B, C, D, E);
tuples!(A, B, C, D, E, F);

/// A query over the world: fetch `Q` of every entity that passes `F`.
pub struct Query<'w, Q: Fetch, F: Filter = ()> {
    world: &'w World,
    fetch: Q::State<'w>,
    filter: F::State<'w>,
    ticks: SystemTicks,
}

impl<'w, Q: Fetch, F: Filter> Query<'w, Q, F> {
    /// Borrows the columns, for a system run at `ticks`.
    pub fn new(world: &'w World, ticks: SystemTicks) -> Self {
        Self {
            world,
            fetch: Q::borrow(world),
            filter: F::borrow(world),
            ticks,
        }
    }

    /// Calls `f` with every matching entity's item, in the order of the
    /// module's iteration order rule.
    pub fn for_each(&mut self, mut f: impl FnMut(Q::Item<'_>)) {
        let driver = shorter(Q::dense(&self.fetch), F::dense(&self.filter));
        let all;
        let order = match driver {
            Some(driver) => driver,
            None => {
                all = self.world.entities();
                &all
            }
        };
        for &entity in order {
            if F::matches(&self.filter, entity, self.ticks)
                && let Some(item) = Q::fetch(&mut self.fetch, entity, self.ticks.this_run)
            {
                f(item);
            }
        }
    }

    /// `entity`'s item, if it is live and matches.
    pub fn get(&mut self, entity: Entity) -> Option<Q::Item<'_>> {
        if !self.world.is_live(entity) || !F::matches(&self.filter, entity, self.ticks) {
            return None;
        }
        Q::fetch(&mut self.fetch, entity, self.ticks.this_run)
    }

    /// How many entities match.
    pub fn count(&mut self) -> usize {
        let mut count = 0;
        self.for_each(|_| count += 1);
        count
    }
}

impl World {
    /// A query from outside any system: everything is new to it, and its
    /// writes are stamped with the change tick now.
    pub fn query<Q: Fetch, F: Filter>(&self) -> Query<'_, Q, F> {
        let ticks = SystemTicks {
            last_run: 0,
            this_run: self.change_tick,
        };
        Query::new(self, ticks)
    }
}
