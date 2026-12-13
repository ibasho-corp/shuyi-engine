//! The world: the entity allocator, one column per registered component
//! type, the resources, the change tick and each system's last run.
//!
//! Columns and resources are kept in the order they were registered, each
//! under the name it was registered with (ADR-0084 §3: the name given at
//! registration, never `type_name`). A `TypeId` only finds one: nothing is
//! ever visited in `TypeId` order.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::{TypeId, type_name};
use core::cell::RefCell;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::change::{CHECK_EVERY, Mut, SystemTicks, clamp};
use crate::column::{AnyColumn, Column};
use crate::entity::{Entities, Entity};
use crate::query::{Fetch, Filter, Query};
use crate::resource::{Res, ResMut, Resource, Slot};

/// A registered component type: its name and its column.
pub(crate) struct Registered {
    pub(crate) name: &'static str,
    pub(crate) column: Box<dyn AnyColumn>,
}

/// Entities, their components, and the resources: the state of a stage
/// that keeps its things in an ECS (ADR-0189 §1).
///
/// A component is any `'static` serde type that is `Clone`, with no trait
/// of the engine's and no derive. A world knows each by the name it is
/// registered under, before it is used:
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use shuyi_ecs::World;
///
/// #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
/// struct Pos(i32, i32);
///
/// let mut world = World::new();
/// world.register::<Pos>("pos");
/// let it = world.spawn((Pos(1, 2),));
/// world.get_mut::<Pos>(it).unwrap().0 += 1;
/// assert_eq!(world.get::<Pos>(it).as_deref(), Some(&Pos(2, 2)));
/// ```
pub struct World {
    pub(crate) entities: Entities,
    pub(crate) columns: Vec<Registered>,
    by_type: BTreeMap<TypeId, usize>,
    pub(crate) resources: Vec<Resource>,
    resources_by_type: BTreeMap<TypeId, usize>,
    /// The change tick now: what a write outside a system is stamped with.
    pub(crate) tick: u32,
    /// Each system's last run, by the system's name.
    pub(crate) last_runs: BTreeMap<String, u32>,
}

impl Clone for World {
    /// A copy of the world, each value cloned through its type: it dumps
    /// as the world does, and changing one leaves the other as it was.
    /// A value whose `Clone` shares its state (an `Rc<RefCell<_>>`) shares
    /// it between the copies too; no component or resource holds such
    /// state (ADR-0189 §3). A clone taken inside a schedule's commands,
    /// while a deferred spawn waits, keeps that slot held with no command
    /// to fill it, so it is never dumped: clone between a schedule's runs.
    ///
    /// # Panics
    ///
    /// When a query of `&mut T` or a [`ResMut`] is held.
    fn clone(&self) -> Self {
        let columns = self.columns.iter().map(|registered| Registered {
            name: registered.name,
            column: registered.column.clone_box(),
        });
        let resources = self.resources.iter().map(|resource| Resource {
            name: resource.name,
            slot: resource.slot.clone_box(),
        });
        Self {
            entities: self.entities.clone(),
            columns: columns.collect(),
            by_type: self.by_type.clone(),
            resources: resources.collect(),
            resources_by_type: self.resources_by_type.clone(),
            tick: self.tick,
            last_runs: self.last_runs.clone(),
        }
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// Components spawned or inserted together: a tuple of registered
/// component types, `(Pos, Vel)`, `(Pos,)` or `()`, each type once (a
/// type named twice is inserted twice, the second value replacing the
/// first). A spawn makes its entity live, then inserts the bundle: a
/// component whose drop panics there leaves a live entity, which a
/// despawn removes.
pub trait Bundle: 'static {
    /// Inserts each into `world` on `entity`.
    #[doc(hidden)]
    fn insert_into(self, world: &mut World, entity: Entity);
}

macro_rules! bundle {
    ($($T:ident),*) => {
        impl<$($T: 'static),*> Bundle for ($($T,)*) {
            #[allow(non_snake_case, unused_variables)]
            fn insert_into(self, world: &mut World, entity: Entity) {
                let ($($T,)*) = self;
                $(world.insert(entity, $T);)*
            }
        }
    };
}
bundle!();
bundle!(A);
bundle!(A, B);
bundle!(A, B, C);
bundle!(A, B, C, D);
bundle!(A, B, C, D, E);
bundle!(A, B, C, D, E, F);
bundle!(A, B, C, D, E, F, G);
bundle!(A, B, C, D, E, F, G, H);

impl World {
    /// An empty world: no entity, nothing registered.
    pub fn new() -> Self {
        Self {
            entities: Entities::default(),
            columns: Vec::new(),
            by_type: BTreeMap::new(),
            resources: Vec::new(),
            resources_by_type: BTreeMap::new(),
            tick: 0,
            last_runs: BTreeMap::new(),
        }
    }

    /// Registers component type `T` under `name`, its name in the world's
    /// dump. Registering a type again under the same name changes nothing.
    ///
    /// # Panics
    ///
    /// When `T` is registered under another name, or `name` names another
    /// component type.
    pub fn register<T>(&mut self, name: &'static str) -> &mut Self
    where
        T: Serialize + DeserializeOwned + Clone + 'static,
    {
        if let Some(&place) = self.by_type.get(&TypeId::of::<T>()) {
            let known = self.columns[place].name;
            assert!(
                known == name,
                "the component {} is registered as `{known}`, not `{name}`",
                type_name::<T>()
            );
            return self;
        }
        assert!(
            self.columns
                .iter()
                .all(|registered| registered.name != name),
            "the name `{name}` is another component's: give {} a name of its own",
            type_name::<T>()
        );
        self.by_type.insert(TypeId::of::<T>(), self.columns.len());
        self.columns.push(Registered {
            name,
            column: Box::new(Column::<T>::default()),
        });
        self
    }

    /// Registers resource type `T` under `name`, its name in the world's
    /// dump. It holds no value until [`World::insert_resource`].
    ///
    /// # Panics
    ///
    /// When `T` is registered under another name, or `name` names another
    /// resource type.
    pub fn register_resource<T>(&mut self, name: &'static str) -> &mut Self
    where
        T: Serialize + DeserializeOwned + Clone + 'static,
    {
        if let Some(&place) = self.resources_by_type.get(&TypeId::of::<T>()) {
            let known = self.resources[place].name;
            assert!(
                known == name,
                "the resource {} is registered as `{known}`, not `{name}`",
                type_name::<T>()
            );
            return self;
        }
        assert!(
            self.resources.iter().all(|resource| resource.name != name),
            "the name `{name}` is another resource's: give {} a name of its own",
            type_name::<T>()
        );
        self.resources_by_type
            .insert(TypeId::of::<T>(), self.resources.len());
        self.resources.push(Resource {
            name,
            slot: Box::new(Slot::<T>(None)),
        });
        self
    }

    fn place<T: 'static>(&self) -> usize {
        match self.by_type.get(&TypeId::of::<T>()) {
            Some(&place) => place,
            None => panic!(
                "the component {} is not registered: call `world.register::<{0}>(\"<name>\")` \
                 first",
                type_name::<T>()
            ),
        }
    }

    /// `T`'s column.
    pub(crate) fn column<T: 'static>(&self) -> &Column<T> {
        let column = self.columns[self.place::<T>()].column.as_any();
        column.downcast_ref().unwrap_or_else(|| unreachable!())
    }

    fn column_mut<T: 'static>(&mut self) -> &mut Column<T> {
        let place = self.place::<T>();
        let column = self.columns[place].column.as_any_mut();
        column.downcast_mut().unwrap_or_else(|| unreachable!())
    }

    /// A new entity holding `bundle`.
    ///
    /// # Panics
    ///
    /// When a type in `bundle` isn't registered, or the world already has
    /// 2<sup>32</sup> slots, none of them free.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        let entity = self.entities.alloc();
        bundle.insert_into(self, entity);
        entity
    }

    /// Despawns `entity` and drops its components; whether it was live.
    ///
    /// The components go first and the id last, so a component whose drop
    /// panics leaves `entity` live with the components after it: a query
    /// sees a whole entity, and despawning it again finishes the job.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.entities.is_live(entity) {
            return false;
        }
        for registered in &mut self.columns {
            registered.column.drop_value(entity);
        }
        self.entities.free(entity)
    }

    /// Whether `entity` is live.
    pub fn is_live(&self, entity: Entity) -> bool {
        self.entities.is_live(entity)
    }

    /// Every live entity, in index order.
    pub fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.entities.live()
    }

    /// How many entities are live.
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Whether no entity is live.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Gives live `entity` this component, stamped now: inserted if it held
    /// none, changed if it did. Whether `entity` was live.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered.
    pub fn insert<T: 'static>(&mut self, entity: Entity, value: T) -> bool {
        // The type's check first: an unregistered one panics even on a
        // stale entity.
        self.place::<T>();
        if !self.entities.is_live(entity) {
            return false;
        }
        let tick = self.tick;
        self.column_mut::<T>().insert(entity, value, tick);
        true
    }

    /// Takes `entity`'s `T` out, if it holds one.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered.
    pub fn remove<T: 'static>(&mut self, entity: Entity) -> Option<T> {
        self.column_mut::<T>().take(entity)
    }

    /// Whether `entity` holds a `T`.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered.
    pub fn contains<T: 'static>(&self, entity: Entity) -> bool {
        self.column::<T>().place(entity).is_some()
    }

    /// `entity`'s `T`, if it holds one.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered, or a query of `&mut T` holds it.
    pub fn get<T: 'static>(&self, entity: Entity) -> Option<core::cell::Ref<'_, T>> {
        let column = self.column::<T>();
        let place = column.place(entity)?;
        Some(core::cell::Ref::map(column.data().borrow(), |data| {
            &data[place]
        }))
    }

    /// `entity`'s `T`, to change, if it holds one. Changing it stamps it
    /// now; reading it stamps nothing.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered.
    pub fn get_mut<T: 'static>(&mut self, entity: Entity) -> Option<Mut<'_, T>> {
        let now = self.tick;
        let column = self.column_mut::<T>();
        let place = column.place(entity)?;
        let (value, changed) = column.lend(place);
        Some(Mut {
            value,
            changed,
            now,
        })
    }

    /// Sets resource `T` to `value`.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered as a resource.
    pub fn insert_resource<T: 'static>(&mut self, value: T) {
        *self.slot_mut::<T>() = Some(RefCell::new(value));
    }

    /// Takes resource `T` out, if it holds a value.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered as a resource.
    pub fn remove_resource<T: 'static>(&mut self) -> Option<T> {
        self.slot_mut::<T>().take().map(RefCell::into_inner)
    }

    /// Resource `T`'s slot, to change.
    fn slot_mut<T: 'static>(&mut self) -> &mut Option<RefCell<T>> {
        let place = self.resource_place::<T>();
        let slot = self.resources[place].slot.as_any_mut();
        let slot: &mut Slot<T> = slot.downcast_mut().unwrap_or_else(|| unreachable!());
        &mut slot.0
    }

    fn resource_place<T: 'static>(&self) -> usize {
        match self.resources_by_type.get(&TypeId::of::<T>()) {
            Some(&place) => place,
            None => panic!(
                "the resource {} is not registered: call \
                 `world.register_resource::<{0}>(\"<name>\")` first",
                type_name::<T>()
            ),
        }
    }

    /// Resource `T`'s entry.
    pub(crate) fn resource_entry<T: 'static>(&self) -> &Resource {
        &self.resources[self.resource_place::<T>()]
    }

    /// Resource `T`, to read.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered, holds no value, or is borrowed to change.
    pub fn resource<T: 'static>(&self) -> Res<'_, T> {
        Res {
            value: self.resource_entry::<T>().inserted::<T>().borrow(),
        }
    }

    /// Resource `T`, to change.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered, holds no value, or is borrowed.
    pub fn resource_mut<T: 'static>(&self) -> ResMut<'_, T> {
        ResMut {
            value: self.resource_entry::<T>().inserted::<T>().borrow_mut(),
        }
    }

    /// Resource `T`, to read, if it holds a value.
    ///
    /// # Panics
    ///
    /// When `T` isn't registered, or is borrowed to change.
    pub fn get_resource<T: 'static>(&self) -> Option<Res<'_, T>> {
        let cell = self.resource_entry::<T>().cell::<T>()?;
        Some(Res {
            value: cell.borrow(),
        })
    }

    /// A query from outside any system: everything is new to it, and its
    /// writes are stamped now. Its borrows are checked as it is made: one
    /// that clashes with a query still held panics.
    ///
    /// # Panics
    ///
    /// When a type it names isn't registered, or it clashes with a query
    /// still held.
    pub fn query<Q: Fetch, F: Filter>(&self) -> Query<'_, Q, F> {
        let ticks = SystemTicks {
            last_run: None,
            this_run: self.tick,
        };
        Query::new(self, ticks)
    }

    /// Moves the change tick on by one, clamping old ticks when it reaches
    /// a check (the `change` module); the new tick.
    pub(crate) fn advance(&mut self) -> u32 {
        self.tick = self.tick.wrapping_add(1);
        if self.tick.is_multiple_of(CHECK_EVERY) {
            self.clamp_ticks();
        }
        self.tick
    }

    /// Clamps every tick older than the oldest age to it.
    fn clamp_ticks(&mut self) {
        let now = self.tick;
        for registered in &mut self.columns {
            registered.column.clamp_ticks(now);
        }
        for last_run in self.last_runs.values_mut() {
            *last_run = clamp(*last_run, now);
        }
    }

    /// The change tick of system `name`'s last run, if it ran.
    pub(crate) fn last_run(&self, name: &str) -> Option<u32> {
        self.last_runs.get(name).copied()
    }

    /// Records a run of system `name` at `tick`.
    pub(crate) fn set_last_run(&mut self, name: &str, tick: u32) {
        if let Some(last_run) = self.last_runs.get_mut(name) {
            *last_run = tick;
        } else {
            self.last_runs.insert(String::from(name), tick);
        }
    }

    /// Sets the change tick, for a test of the wrap.
    #[cfg(test)]
    pub(crate) fn set_tick(&mut self, tick: u32) {
        self.tick = tick;
    }

    /// The change tick now, for a test.
    #[cfg(test)]
    pub(crate) fn tick(&self) -> u32 {
        self.tick
    }
}
