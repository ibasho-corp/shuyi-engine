//! Deferred commands: a system queues spawns, despawns, inserts and
//! removes; the schedule applies them, in the order they were queued,
//! right after the system returns, stamped with that system's run.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::RefCell;

use super::entity::Entity;
use super::world::{Bundle, World};

/// A queued change to the world.
pub type Command = Box<dyn FnOnce(&mut World)>;

/// A system's queue of commands.
pub struct Commands<'w> {
    pub(super) queue: &'w RefCell<Vec<Command>>,
}

impl Commands<'_> {
    /// Queues any change to the world.
    pub fn add(&mut self, command: impl FnOnce(&mut World) + 'static) {
        self.queue.borrow_mut().push(Box::new(command));
    }

    /// Queues the spawn of a new entity holding `bundle`. Its id is handed
    /// out when the command is applied.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) {
        self.add(move |world| {
            world.spawn(bundle);
        });
    }

    /// Queues `entity`'s despawn (nothing if it is gone by then).
    pub fn despawn(&mut self, entity: Entity) {
        self.add(move |world| {
            world.despawn(entity);
        });
    }

    /// Queues inserting `value` on `entity` (nothing if it is gone).
    pub fn insert<T: 'static>(&mut self, entity: Entity, value: T) {
        self.add(move |world| {
            world.insert(entity, value);
        });
    }

    /// Queues removing `entity`'s `T`.
    pub fn remove<T: 'static>(&mut self, entity: Entity) {
        self.add(move |world| {
            world.remove::<T>(entity);
        });
    }
}
