//! Resources: one value per type, registered under a name, borrowed by
//! systems through `&World` as [`Res`] or [`ResMut`].

use alloc::boxed::Box;
use core::any::{Any, type_name};
use core::cell::{Ref, RefCell, RefMut};
use core::ops::{Deref, DerefMut};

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

/// One registered resource: its name and, once inserted, its value (a
/// `RefCell<T>`).
pub(crate) struct Resource {
    pub(crate) name: &'static str,
    pub(crate) value: Option<Box<dyn Any>>,
}

impl Resource {
    /// Its value's cell, if it is inserted.
    pub(crate) fn cell<T: 'static>(&self) -> Option<&RefCell<T>> {
        self.value.as_ref().and_then(|value| value.downcast_ref())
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
