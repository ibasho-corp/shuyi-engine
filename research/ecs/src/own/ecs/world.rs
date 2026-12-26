//! The world: the entity allocator, one [`Column`] per registered
//! component type, the resources ([`super::resource`]) and the change
//! tick ([`super::change`]).
//!
//! Columns are kept in the order they were registered, each under the
//! name it was registered with (ADR-0084: the name given at registration,
//! never `type_name`). A `TypeId` only finds a column: nothing is ever
//! visited in `TypeId` order.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::any::{Any, TypeId, type_name};

use super::column::{AnyColumn, Column};
use super::entity::{Entities, Entity};
use super::resource::Resources;

/// Entities, their components, and the resources.
pub struct World {
    pub(super) entities: Entities,
    columns: Vec<(&'static str, Box<dyn AnyColumn>)>,
    by_type: BTreeMap<TypeId, usize>,
    pub(super) resources: Resources,
    /// The change tick now: what a write is stamped with. Starts at 1,
    /// so a system that never ran (its last run 0) sees every insertion.
    pub(super) change_tick: u32,
}

impl Default for World {
    fn default() -> Self {
        Self {
            entities: Entities::default(),
            columns: Vec::new(),
            by_type: BTreeMap::new(),
            resources: Resources::default(),
            change_tick: 1,
        }
    }
}

/// Components spawned or inserted together: a tuple of them.
pub trait Bundle: 'static {
    /// Inserts each into `world` on `entity`.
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

impl World {
    /// Registers component type `T` under `name`, its name in the dump.
    pub fn register<T: 'static>(&mut self, name: &'static str) -> &mut Self {
        if !self.by_type.contains_key(&TypeId::of::<T>()) {
            self.by_type.insert(TypeId::of::<T>(), self.columns.len());
            self.columns.push((name, Box::new(Column::<T>::default())));
        }
        self
    }

    fn place<T: 'static>(&self) -> usize {
        match self.by_type.get(&TypeId::of::<T>()) {
            Some(&place) => place,
            None => panic!("component {} is not registered", type_name::<T>()),
        }
    }

    /// The name `T` was registered under.
    pub fn name_of<T: 'static>(&self) -> &'static str {
        self.columns[self.place::<T>()].0
    }

    /// `T`'s column. Panics if `T` isn't registered.
    pub fn column<T: 'static>(&self) -> &Column<T> {
        let any: &dyn Any = self.columns[self.place::<T>()].1.as_any();
        any.downcast_ref().unwrap_or_else(|| unreachable!())
    }

    fn column_mut<T: 'static>(&mut self) -> &mut Column<T> {
        let place = self.place::<T>();
        let any: &mut dyn Any = self.columns[place].1.as_any_mut();
        any.downcast_mut().unwrap_or_else(|| unreachable!())
    }

    /// The change tick now.
    pub fn change_tick(&self) -> u32 {
        self.change_tick
    }

    /// A new entity holding `bundle`.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        let entity = self.entities.alloc();
        bundle.insert_into(self, entity);
        entity
    }

    /// Despawns `entity` and drops its components; whether it was live.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.entities.free(entity) {
            return false;
        }
        for (_, column) in &mut self.columns {
            column.drop_value(entity);
        }
        true
    }

    /// Whether `entity` is live.
    pub fn is_live(&self, entity: Entity) -> bool {
        self.entities.is_live(entity)
    }

    /// Gives live `entity` this component (stamped now); whether it was live.
    pub fn insert<T: 'static>(&mut self, entity: Entity, value: T) -> bool {
        if !self.entities.is_live(entity) {
            return false;
        }
        let tick = self.change_tick;
        self.column_mut::<T>().insert(entity, value, tick);
        true
    }

    /// Takes `entity`'s `T` out, if it holds one.
    pub fn remove<T: 'static>(&mut self, entity: Entity) -> Option<T> {
        self.column_mut::<T>().take(entity)
    }

    /// Every live entity, in index order.
    pub fn entities(&self) -> Vec<Entity> {
        self.entities.live()
    }
}
