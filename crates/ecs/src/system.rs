//! Systems: plain functions whose parameters are [`Param`]s, with no macro
//! crate. A function is a system through the `&mut F` trick: for every
//! lifetime, `&mut F` is callable both with the parameters as written and
//! with each parameter's item for a run, so the compiler ties the two.

use alloc::boxed::Box;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

use crate::access::Access;
use crate::command::{Commands, Run};
use crate::query::{Fetch, Filter, Query};
use crate::resource::{Res, ResMut};
use crate::world::World;

/// A parameter of a system, made from the world for each run:
/// [`Query`], [`Res`], [`ResMut`], [`Commands`] and [`Local`].
pub trait Param {
    /// What the system keeps between runs for it ([`Local`]'s value).
    #[doc(hidden)]
    type State: Default + 'static;
    /// The parameter, borrowing the world for one run.
    #[doc(hidden)]
    type Item<'w>;
    /// Says which columns and resources it borrows.
    #[doc(hidden)]
    fn access(access: &mut Access);
    /// Makes it for one run.
    #[doc(hidden)]
    fn fetch<'w>(world: &'w World, run: &'w Run, state: &'w mut Self::State) -> Self::Item<'w>;
}

impl<Q: Fetch + 'static, F: Filter + 'static> Param for Query<'_, Q, F> {
    type State = ();
    type Item<'w> = Query<'w, Q, F>;
    fn access(access: &mut Access) {
        Q::access(access);
    }
    fn fetch<'w>(world: &'w World, run: &'w Run, (): &'w mut ()) -> Self::Item<'w> {
        Query::new(world, run.ticks)
    }
}

impl<T: 'static> Param for Res<'_, T> {
    type State = ();
    type Item<'w> = Res<'w, T>;
    fn access(access: &mut Access) {
        access.resource::<T>(false);
    }
    fn fetch<'w>(world: &'w World, _: &'w Run, (): &'w mut ()) -> Self::Item<'w> {
        world.resource::<T>()
    }
}

impl<T: 'static> Param for ResMut<'_, T> {
    type State = ();
    type Item<'w> = ResMut<'w, T>;
    fn access(access: &mut Access) {
        access.resource::<T>(true);
    }
    fn fetch<'w>(world: &'w World, _: &'w Run, (): &'w mut ()) -> Self::Item<'w> {
        world.resource_mut::<T>()
    }
}

impl Param for Commands<'_> {
    type State = ();
    type Item<'w> = Commands<'w>;
    fn access(_: &mut Access) {}
    fn fetch<'w>(world: &'w World, run: &'w Run, (): &'w mut ()) -> Self::Item<'w> {
        Commands::new(world, run)
    }
}

/// A system's own value, kept between its runs and starting at
/// `T::default()`: `fn count(mut runs: Local<u32>)`. It lives in the
/// system, not in the world, so the world's dump, its hash and its clone
/// leave it out: keep in it only what the world's state never depends on,
/// such as a buffer reused between runs (ADR-0189 §7 keeps a message
/// reader's cursor in the world for this reason).
pub struct Local<'s, T>(&'s mut T);

impl<T> Deref for Local<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.0
    }
}

impl<T> DerefMut for Local<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0
    }
}

impl<T: Default + 'static> Param for Local<'_, T> {
    type State = T;
    type Item<'w> = Local<'w, T>;
    fn access(_: &mut Access) {}
    fn fetch<'w>(_: &'w World, _: &'w Run, state: &'w mut T) -> Self::Item<'w> {
        Local(state)
    }
}

/// A system the schedule can run.
#[doc(hidden)]
pub trait System {
    /// What its parameters borrow.
    fn access(&self) -> Access;
    /// Runs it once over `world`.
    fn run(&mut self, world: &World, run: &Run);
}

/// A function that is a system, its parameters being `P`.
pub trait IntoSystem<P> {
    /// It, as a system.
    #[doc(hidden)]
    fn into_system(self) -> Box<dyn System>;
}

/// A tuple of parameters, and what a system keeps for them.
#[doc(hidden)]
pub trait Params {
    /// Each parameter's state.
    type States: Default;
}

struct FnSystem<Func, P: Params> {
    func: Func,
    states: P::States,
    params: PhantomData<fn() -> P>,
}

macro_rules! systems {
    ($($P:ident $S:ident),*) => {
        impl<$($P: Param),*> Params for ($($P,)*) {
            type States = ($($P::State,)*);
        }

        impl<Func: 'static, $($P: Param + 'static),*> System for FnSystem<Func, ($($P,)*)>
        where
            for<'a> &'a mut Func: FnMut($($P),*) + FnMut($($P::Item<'_>),*),
        {
            #[allow(unused_mut)]
            fn access(&self) -> Access {
                let mut access = Access::default();
                $(
                    access.start::<$P>();
                    $P::access(&mut access);
                )*
                access
            }

            #[allow(non_snake_case, unused_variables, clippy::too_many_arguments)]
            fn run(&mut self, world: &World, run: &Run) {
                fn call<$($P),*>(mut func: impl FnMut($($P),*), $($P: $P),*) {
                    func($($P),*);
                }
                let ($($S,)*) = &mut self.states;
                call(&mut self.func, $($P::fetch(world, run, $S)),*);
            }
        }

        impl<Func: 'static, $($P: Param + 'static),*> IntoSystem<($($P,)*)> for Func
        where
            for<'a> &'a mut Func: FnMut($($P),*) + FnMut($($P::Item<'_>),*),
        {
            fn into_system(self) -> Box<dyn System> {
                Box::new(FnSystem::<Func, ($($P,)*)> {
                    func: self,
                    states: Default::default(),
                    params: PhantomData,
                })
            }
        }
    };
}
systems!();
systems!(A a);
systems!(A a, B b);
systems!(A a, B b, C c);
systems!(A a, B b, C c, D d);
systems!(A a, B b, C c, D d, E e);
systems!(A a, B b, C c, D d, E e, F f);
systems!(A a, B b, C c, D d, E e, F f, G g);
systems!(A a, B b, C c, D d, E e, F f, G g, H h);
