//! Deferred commands: a system queues spawns, despawns, inserts, removes
//! and closures; the schedule applies them, in the order queued, right
//! after the system returns, at a change tick of their own.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use crate::change::SystemTicks;
use crate::entity::Entity;
use crate::world::{Bundle, World};

/// A queued change to the world.
type Command = Box<dyn FnOnce(&mut World)>;

/// One run of a system: its ticks, its queued commands, and how many
/// spawns it reserved.
#[doc(hidden)]
pub struct Run {
    pub(crate) ticks: SystemTicks,
    queue: RefCell<Vec<Command>>,
    reserved: Cell<usize>,
}

impl Run {
    pub(crate) fn new(ticks: SystemTicks) -> Self {
        Self {
            ticks,
            queue: RefCell::new(Vec::new()),
            reserved: Cell::new(0),
        }
    }

    /// Holds the ids the run reserved, so no other spawn takes them, then
    /// applies its commands in the order queued: each reserved entity is
    /// live from its own spawn on, so a command before it never sees it.
    /// A command that panics leaves the slots of the spawns after it held:
    /// dead, never reused, and never live.
    pub(crate) fn apply(self, world: &mut World) {
        for _ in 0..self.reserved.get() {
            world.entities.hold();
        }
        for command in self.queue.into_inner() {
            command(world);
        }
    }
}

/// A system's queue of changes to the world, applied right after the
/// system, in the order queued: `fn churn(mut commands: Commands)`.
pub struct Commands<'w> {
    world: &'w World,
    run: &'w Run,
}

impl<'w> Commands<'w> {
    pub(crate) fn new(world: &'w World, run: &'w Run) -> Self {
        Self { world, run }
    }

    /// Queues any change to the world. The closure changes the world it is
    /// given and never puts another in its place: the commands after it,
    /// their ids reserved in this one, would act on the other.
    pub fn add(&mut self, command: impl FnOnce(&mut World) + 'static) {
        self.run.queue.borrow_mut().push(Box::new(command));
    }

    /// Queues the spawn of a new entity holding `bundle`, and names it: its
    /// id is reserved now, so the system can name it in other commands, and
    /// is the id a spawn would have had when the system started. A
    /// command queued before it that despawns frees no slot for it.
    ///
    /// # Panics
    ///
    /// When the world would pass 2<sup>32</sup> slots; and when the command
    /// is applied, if its slot isn't held any more: a command queued before
    /// it replaced the world, so the reserved id names nothing there (or
    /// another entity), and the spawn refuses rather than lose the bundle or
    /// give it to that entity.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        let nth = self.run.reserved.get();
        let entity = self.world.entities.reserved(nth);
        self.run.reserved.set(nth + 1);
        self.add(move |world| {
            assert!(
                world.entities.activate(entity),
                "the deferred spawn of {entity:?} found its slot not held: a command before it \
                 replaced the world"
            );
            bundle.insert_into(world, entity);
        });
        entity
    }

    /// Queues `entity`'s despawn (nothing if it is gone by then).
    pub fn despawn(&mut self, entity: Entity) {
        self.add(move |world| {
            world.despawn(entity);
        });
    }

    /// Queues giving `entity` this component (nothing if it is gone by
    /// then).
    ///
    /// # Panics
    ///
    /// When the command is applied, if `T` isn't registered, whether
    /// `entity` is gone or not: an unregistered type is the game's
    /// mistake, found the same way whatever ran before.
    pub fn insert<T: 'static>(&mut self, entity: Entity, value: T) {
        self.add(move |world| {
            world.insert(entity, value);
        });
    }

    /// Queues taking `entity`'s `T` out.
    ///
    /// # Panics
    ///
    /// When the command is applied, if `T` isn't registered.
    pub fn remove<T: 'static>(&mut self, entity: Entity) {
        self.add(move |world| {
            world.remove::<T>(entity);
        });
    }
}
