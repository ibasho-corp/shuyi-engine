//! Queries: what a system reads and writes ([`Fetch`]) and which entities
//! it visits ([`Filter`]).

use alloc::vec::Vec;
use core::any::type_name;
use core::cell::{Ref, RefMut};
use core::marker::PhantomData;

use crate::access::Access;
use crate::change::{Added, Changed, Mut, SystemTicks};
use crate::column::Column;
use crate::entity::Entity;
use crate::world::World;

/// What a query hands out for each entity: `&T`, `&mut T` (as a
/// [`Mut<T>`]), `Option<&T>`, [`Has<T>`], [`Entity`], and tuples of them.
pub trait Fetch {
    /// What it hands out for one entity.
    type Item<'a>;
    /// The columns it borrowed.
    #[doc(hidden)]
    type State<'w>;
    /// Says which columns it borrows.
    #[doc(hidden)]
    fn access(access: &mut Access);
    /// Borrows its columns.
    #[doc(hidden)]
    fn borrow(world: &World) -> Self::State<'_>;
    /// The entities of the shortest column it requires, if any.
    #[doc(hidden)]
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]>;
    /// `entity`'s item, if it holds what the fetch requires.
    #[doc(hidden)]
    fn fetch<'a>(
        state: &'a mut Self::State<'_>,
        entity: Entity,
        ticks: SystemTicks,
    ) -> Option<Self::Item<'a>>;
    /// The items of two different entities, if both hold what it requires.
    #[doc(hidden)]
    fn fetch_pair<'a>(
        state: &'a mut Self::State<'_>,
        pair: [Entity; 2],
        ticks: SystemTicks,
    ) -> Option<[Self::Item<'a>; 2]>;
}

/// Which entities a query visits: [`With<T>`], [`Without<T>`],
/// [`Added<T>`], [`Changed<T>`], and tuples of them, all of which must
/// hold. A filter borrows no values.
pub trait Filter {
    /// The columns it reads (ticks and membership, never values).
    #[doc(hidden)]
    type State<'w>;
    /// Finds its columns.
    #[doc(hidden)]
    fn borrow(world: &World) -> Self::State<'_>;
    /// The entities of the shortest column it requires, if any.
    #[doc(hidden)]
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]>;
    /// Whether `entity` passes.
    #[doc(hidden)]
    fn matches(state: &Self::State<'_>, entity: Entity, ticks: SystemTicks) -> bool;
}

/// A fetch: whether the entity holds a `T`.
pub struct Has<T>(PhantomData<fn() -> T>);
/// A filter: the entity holds a `T`.
pub struct With<T>(PhantomData<fn() -> T>);
/// A filter: the entity holds no `T`.
pub struct Without<T>(PhantomData<fn() -> T>);

impl<T: 'static> Fetch for &T {
    type Item<'a> = &'a T;
    type State<'w> = (&'w Column<T>, Ref<'w, Vec<T>>);
    fn access(access: &mut Access) {
        access.component::<T>(false);
    }
    fn borrow(world: &World) -> Self::State<'_> {
        read(world)
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.0.entities())
    }
    fn fetch<'a>(state: &'a mut Self::State<'_>, entity: Entity, _: SystemTicks) -> Option<&'a T> {
        Some(&state.1[state.0.place(entity)?])
    }
    fn fetch_pair<'a>(
        state: &'a mut Self::State<'_>,
        [a, b]: [Entity; 2],
        _: SystemTicks,
    ) -> Option<[&'a T; 2]> {
        let (column, data) = (state.0, &*state.1);
        Some([&data[column.place(a)?], &data[column.place(b)?]])
    }
}

impl<T: 'static> Fetch for &mut T {
    type Item<'a> = Mut<'a, T>;
    type State<'w> = (&'w Column<T>, RefMut<'w, Vec<T>>);
    fn access(access: &mut Access) {
        access.component::<T>(true);
    }
    fn borrow(world: &World) -> Self::State<'_> {
        let column = world.column::<T>();
        let data = column.data().try_borrow_mut().unwrap_or_else(|_| {
            panic!(
                "{} is borrowed already: two queries clash",
                type_name::<T>()
            )
        });
        (column, data)
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.0.entities())
    }
    fn fetch<'a>(
        state: &'a mut Self::State<'_>,
        entity: Entity,
        ticks: SystemTicks,
    ) -> Option<Mut<'a, T>> {
        let column: &Column<T> = state.0;
        let place = column.place(entity)?;
        Some(Mut {
            value: &mut state.1[place],
            changed: &column.ticks(place).changed,
            now: ticks.this_run,
        })
    }
    fn fetch_pair<'a>(
        state: &'a mut Self::State<'_>,
        [a, b]: [Entity; 2],
        ticks: SystemTicks,
    ) -> Option<[Mut<'a, T>; 2]> {
        let column: &Column<T> = state.0;
        let places = [column.place(a)?, column.place(b)?];
        let [first, second] = state.1.get_disjoint_mut(places).ok()?;
        let lend = |value, place: usize| Mut {
            value,
            changed: &column.ticks(place).changed,
            now: ticks.this_run,
        };
        Some([lend(first, places[0]), lend(second, places[1])])
    }
}

impl<T: 'static> Fetch for Option<&T> {
    type Item<'a> = Option<&'a T>;
    type State<'w> = (&'w Column<T>, Ref<'w, Vec<T>>);
    fn access(access: &mut Access) {
        access.component::<T>(false);
    }
    fn borrow(world: &World) -> Self::State<'_> {
        read(world)
    }
    fn dense<'w>(_: &Self::State<'w>) -> Option<&'w [Entity]> {
        None
    }
    fn fetch<'a>(
        state: &'a mut Self::State<'_>,
        entity: Entity,
        _: SystemTicks,
    ) -> Option<Option<&'a T>> {
        Some(state.0.place(entity).map(|place| &state.1[place]))
    }
    fn fetch_pair<'a>(
        state: &'a mut Self::State<'_>,
        pair: [Entity; 2],
        _: SystemTicks,
    ) -> Option<[Option<&'a T>; 2]> {
        let (column, data) = (state.0, &*state.1);
        Some(pair.map(|entity| column.place(entity).map(|place| &data[place])))
    }
}

impl<T: 'static> Fetch for Has<T> {
    type Item<'a> = bool;
    type State<'w> = &'w Column<T>;
    fn access(_: &mut Access) {}
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(_: &Self::State<'w>) -> Option<&'w [Entity]> {
        None
    }
    fn fetch(state: &mut Self::State<'_>, entity: Entity, _: SystemTicks) -> Option<bool> {
        Some(state.place(entity).is_some())
    }
    fn fetch_pair(
        state: &mut Self::State<'_>,
        pair: [Entity; 2],
        _: SystemTicks,
    ) -> Option<[bool; 2]> {
        Some(pair.map(|entity| state.place(entity).is_some()))
    }
}

impl Fetch for Entity {
    type Item<'a> = Entity;
    type State<'w> = ();
    fn access(_: &mut Access) {}
    fn borrow(_: &World) -> Self::State<'_> {}
    fn dense<'w>((): &Self::State<'w>) -> Option<&'w [Entity]> {
        None
    }
    fn fetch((): &mut Self::State<'_>, entity: Entity, _: SystemTicks) -> Option<Entity> {
        Some(entity)
    }
    fn fetch_pair(
        (): &mut Self::State<'_>,
        pair: [Entity; 2],
        _: SystemTicks,
    ) -> Option<[Entity; 2]> {
        Some(pair)
    }
}

/// `T`'s column and its values, borrowed to read.
fn read<T: 'static>(world: &World) -> (&Column<T>, Ref<'_, Vec<T>>) {
    let column = world.column::<T>();
    let data = column.data().try_borrow().unwrap_or_else(|_| {
        panic!(
            "{} is borrowed to change: two queries clash",
            type_name::<T>()
        )
    });
    (column, data)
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

impl<T: 'static> Filter for Added<T> {
    type State<'w> = &'w Column<T>;
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.entities())
    }
    fn matches(state: &Self::State<'_>, entity: Entity, ticks: SystemTicks) -> bool {
        let place = state.place(entity);
        place.is_some_and(|place| ticks.is_new(state.ticks(place).added))
    }
}

impl<T: 'static> Filter for Changed<T> {
    type State<'w> = &'w Column<T>;
    fn borrow(world: &World) -> Self::State<'_> {
        world.column::<T>()
    }
    fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
        Some(state.entities())
    }
    fn matches(state: &Self::State<'_>, entity: Entity, ticks: SystemTicks) -> bool {
        let place = state.place(entity);
        place.is_some_and(|place| ticks.is_new(state.ticks(place).changed.get()))
    }
}

/// A pair's two items, apart.
fn split<A>([first, second]: [A; 2]) -> (A, A) {
    (first, second)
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
        #[allow(non_snake_case, unused_variables, clippy::unused_unit)]
        impl<$($T: Fetch),*> Fetch for ($($T,)*) {
            type Item<'a> = ($($T::Item<'a>,)*);
            type State<'w> = ($($T::State<'w>,)*);
            fn access(access: &mut Access) {
                $($T::access(access);)*
            }
            fn borrow(world: &World) -> Self::State<'_> {
                ($($T::borrow(world),)*)
            }
            fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
                let ($($T,)*) = state;
                let best = None;
                $(let best = shorter(best, $T::dense($T));)*
                best
            }
            fn fetch<'a>(
                state: &'a mut Self::State<'_>,
                entity: Entity,
                ticks: SystemTicks,
            ) -> Option<Self::Item<'a>> {
                let ($($T,)*) = state;
                Some(($($T::fetch($T, entity, ticks)?,)*))
            }
            fn fetch_pair<'a>(
                state: &'a mut Self::State<'_>,
                pair: [Entity; 2],
                ticks: SystemTicks,
            ) -> Option<[Self::Item<'a>; 2]> {
                let ($($T,)*) = state;
                $(let $T = split($T::fetch_pair($T, pair, ticks)?);)*
                Some([($($T.0,)*), ($($T.1,)*)])
            }
        }

        #[allow(non_snake_case, unused_variables, clippy::unused_unit)]
        impl<$($T: Filter),*> Filter for ($($T,)*) {
            type State<'w> = ($($T::State<'w>,)*);
            fn borrow(world: &World) -> Self::State<'_> {
                ($($T::borrow(world),)*)
            }
            fn dense<'w>(state: &Self::State<'w>) -> Option<&'w [Entity]> {
                let ($($T,)*) = state;
                let best = None;
                $(let best = shorter(best, $T::dense($T));)*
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
tuples!(A, B, C, D, E, F, G);
tuples!(A, B, C, D, E, F, G, H);

/// A query over the world: fetch `Q` of every entity that passes filter
/// `F`. A system names it as a parameter,
/// `fn step(mut moving: Query<(&mut Pos, &Vel), Without<Frozen>>)`, and
/// visits its entities with [`Query::for_each`].
///
/// **The iteration order rule** (ADR-0189 §3). A query visits entities in
/// the dense order of the shortest column it requires (a `&T` or `&mut T`
/// in the fetch; a `With`, `Added` or `Changed` in the filter), the first
/// named on a tie, the fetch before the filter; when it requires none, in
/// entity index order. A column's dense order is its insertion order, a
/// removal moving the last element into the hole. So the order is a
/// function of the world's spawns, despawns, inserts and removes, in their
/// order, and of nothing else: no hash, no address, no `TypeId`. It makes
/// the order reproducible, not meaningful: a system whose result depends
/// on the order sorts by a key of the game's own.
///
/// Queries borrow whole columns (a `RefCell` each, as the engine forbids
/// `unsafe`): `&T` shares, `&mut T` borrows alone, filters borrow no
/// values. Two queries of one system that need one column, one of them
/// mutably, are refused when the schedule is built, even when their
/// filters keep them apart: such a system is split in two.
pub struct Query<'w, Q: Fetch, F: Filter = ()> {
    world: &'w World,
    fetch: Q::State<'w>,
    filter: F::State<'w>,
    ticks: SystemTicks,
}

impl<'w, Q: Fetch, F: Filter> Query<'w, Q, F> {
    /// Borrows the columns, for a run at `ticks`.
    pub(crate) fn new(world: &'w World, ticks: SystemTicks) -> Self {
        Self {
            world,
            fetch: Q::borrow(world),
            filter: F::borrow(world),
            ticks,
        }
    }

    /// Calls `f` with every matching entity's item, in the order of the
    /// iteration order rule (the type's doc). An iterator can't lend
    /// `&mut` across two columns without `unsafe`, hence a closure.
    pub fn for_each(&mut self, mut f: impl FnMut(Q::Item<'_>)) {
        let driver = shorter(Q::dense(&self.fetch), F::dense(&self.filter));
        let world = self.world;
        let mut visit = |entity| {
            if F::matches(&self.filter, entity, self.ticks)
                && let Some(item) = Q::fetch(&mut self.fetch, entity, self.ticks)
            {
                f(item);
            }
        };
        match driver {
            Some(driver) => driver.iter().copied().for_each(&mut visit),
            // A shared borrow of the world: nothing spawns or despawns
            // while the live entities are walked.
            None => world.entities().for_each(visit),
        }
    }

    /// `entity`'s item, if it is live and matches.
    pub fn get(&mut self, entity: Entity) -> Option<Q::Item<'_>> {
        if !self.world.is_live(entity) || !F::matches(&self.filter, entity, self.ticks) {
            return None;
        }
        Q::fetch(&mut self.fetch, entity, self.ticks)
    }

    /// Two entities' items at once, if they are different, live and both
    /// match: a pair to change together, such as two bodies that touch.
    pub fn get_many_mut(&mut self, pair: [Entity; 2]) -> Option<[Q::Item<'_>; 2]> {
        let [a, b] = pair;
        let fits =
            |entity| self.world.is_live(entity) && F::matches(&self.filter, entity, self.ticks);
        if a == b || !fits(a) || !fits(b) {
            return None;
        }
        Q::fetch_pair(&mut self.fetch, pair, self.ticks)
    }

    /// How many entities match.
    pub fn count(&mut self) -> usize {
        let mut count = 0;
        self.for_each(|_| count += 1);
        count
    }
}
