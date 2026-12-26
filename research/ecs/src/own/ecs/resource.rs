//! Resources: one value per type, registered under a name (its name in the
//! dump), borrowed by systems through `&World` as [`Res`] or [`ResMut`].

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use core::any::{Any, TypeId, type_name};
use core::cell::{Ref, RefCell, RefMut};

use super::world::World;

/// A resource, read in a system.
pub type Res<'w, T> = Ref<'w, T>;
/// A resource, changed in a system.
pub type ResMut<'w, T> = RefMut<'w, T>;

/// One registered resource: its name and, once inserted, its value (a
/// `RefCell<T>`).
struct Resource {
    name: &'static str,
    value: Option<Box<dyn Any>>,
}

/// The resources, found by type. Never visited in `TypeId` order.
#[derive(Default)]
pub struct Resources {
    by_type: BTreeMap<TypeId, Resource>,
}

impl World {
    /// Registers resource type `T` under `name`, its name in the dump.
    pub fn register_resource<T: 'static>(&mut self, name: &'static str) -> &mut Self {
        let resource = Resource { name, value: None };
        self.resources
            .by_type
            .entry(TypeId::of::<T>())
            .or_insert(resource);
        self
    }

    fn resource_entry<T: 'static>(&self) -> &Resource {
        match self.resources.by_type.get(&TypeId::of::<T>()) {
            Some(resource) => resource,
            None => panic!("resource {} is not registered", type_name::<T>()),
        }
    }

    /// The name `T` was registered under.
    pub fn resource_name<T: 'static>(&self) -> &'static str {
        self.resource_entry::<T>().name
    }

    /// Sets resource `T` (registered) to `value`.
    pub fn insert_resource<T: 'static>(&mut self, value: T) {
        let _ = self.resource_entry::<T>();
        if let Some(resource) = self.resources.by_type.get_mut(&TypeId::of::<T>()) {
            resource.value = Some(Box::new(RefCell::new(value)));
        }
    }

    fn resource_cell<T: 'static>(&self) -> &RefCell<T> {
        let value = self.resource_entry::<T>().value.as_ref();
        match value.and_then(|value| value.downcast_ref()) {
            Some(cell) => cell,
            None => panic!("resource {} is not inserted", type_name::<T>()),
        }
    }

    /// Resource `T`, to read. Panics if it's absent or borrowed to change.
    pub fn resource<T: 'static>(&self) -> Res<'_, T> {
        self.resource_cell::<T>().borrow()
    }

    /// Resource `T`, to change. Panics if it's absent or borrowed.
    pub fn resource_mut<T: 'static>(&self) -> ResMut<'_, T> {
        self.resource_cell::<T>().borrow_mut()
    }
}
