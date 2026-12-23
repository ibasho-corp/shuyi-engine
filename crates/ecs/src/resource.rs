//! Resources: one value per type, registered under a name, borrowed by
//! systems through `&World` as [`Res`] or [`ResMut`].

use alloc::boxed::Box;
use alloc::string::String;
use core::any::{Any, type_name};
use core::cell::{Ref, RefCell, RefMut};
use core::ops::{Deref, DerefMut};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::value::{Value, ValueError, to_value};

/// A resource, read in a system: `fn show(clock: Res<Clock>)`.
pub struct Res<'w, T> {
    pub(crate) value: Ref<'w, T>,
}

/// A resource, changed in a system: `fn tick(mut clock: ResMut<Clock>)`.
pub struct ResMut<'w, T> {
    pub(crate) value: RefMut<'w, T>,
}

impl<T> Deref for Res<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> Deref for ResMut<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for ResMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

/// One registered resource: its name and its slot, which holds a value
/// once one is inserted.
pub(crate) struct Resource {
    pub(crate) name: &'static str,
    pub(crate) slot: Box<dyn AnyResource>,
}

impl Resource {
    /// Its value's cell, if it is inserted.
    pub(crate) fn cell<T: 'static>(&self) -> Option<&RefCell<T>> {
        let slot: &Slot<T> = self.slot.as_any().downcast_ref()?;
        slot.0.as_ref()
    }

    /// Its value's cell, or the panic naming what is missing.
    pub(crate) fn inserted<T: 'static>(&self) -> &RefCell<T> {
        self.cell().unwrap_or_else(|| {
            panic!(
                "the resource `{}` ({}) is registered but holds no value: insert one first",
                self.name,
                type_name::<T>()
            )
        })
    }
}

/// A resource of type `T`: its value, once inserted.
pub(crate) struct Slot<T>(pub(crate) Option<RefCell<T>>);

/// A resource's slot of any type, as the world holds it: what the dump,
/// the load and `World: Clone` need of it.
pub(crate) trait AnyResource {
    /// Its value's serde form, if it holds one.
    ///
    /// # Panics
    ///
    /// When it is borrowed to change.
    fn save(&self) -> Option<Result<Value, ValueError>>;
    /// A slot of the same type holding `text` read as its RON; what is
    /// wrong if it doesn't read.
    fn load(&self, text: &str) -> Result<Box<dyn AnyResource>, String>;
    /// An empty slot of the same type.
    fn empty(&self) -> Box<dyn AnyResource>;
    /// A copy of the slot.
    ///
    /// # Panics
    ///
    /// When it is borrowed to change.
    fn clone_box(&self) -> Box<dyn AnyResource>;
    /// The slot, to downcast.
    fn as_any(&self) -> &dyn Any;
    /// The slot, to downcast and change.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Serialize + DeserializeOwned + Clone + 'static> AnyResource for Slot<T> {
    fn save(&self) -> Option<Result<Value, ValueError>> {
        Some(to_value(&*self.0.as_ref()?.borrow()))
    }

    fn load(&self, text: &str) -> Result<Box<dyn AnyResource>, String> {
        let value = shuyi_assets::ron::parse_ron_value::<T>("", text).map_err(|e| e.message)?;
        Ok(Box::new(Self(Some(RefCell::new(value)))))
    }

    fn empty(&self) -> Box<dyn AnyResource> {
        Box::new(Self(None))
    }

    fn clone_box(&self) -> Box<dyn AnyResource> {
        Box::new(Self(self.0.clone()))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
