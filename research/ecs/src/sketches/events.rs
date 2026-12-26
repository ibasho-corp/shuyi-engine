//! (c) A typed event queue. Any system writes; each reader keeps its own
//! cursor ([`Reader`]) and, if it runs in a step, sees every event once,
//! oldest first, whether it runs after the writer (the same step) or
//! before it (the next step). A reader that skips a whole step misses
//! that step's events.
//! The step's one clear point is [`Events::turn`] at its start: the last
//! step's events go, this step's become the last step's (a double buffer,
//! so a reader earlier in the order still sees them). The queue and the
//! cursors are plain serde values kept in the state, so the hash and the
//! save hold them; a save between steps holds the step's events, and the
//! world read back steps on the same. The same type serves both stores:
//! a field of the arena world, a resource of the `World`.

use serde::{Deserialize, Serialize};

use super::stand_in::{Arena, Id, World};

/// Events of one type, numbered in the order they were written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Events<E> {
    /// The next event's number.
    next: u64,
    /// The last step's, still readable this step.
    last_step: Vec<(u64, E)>,
    /// This step's.
    this_step: Vec<(u64, E)>,
}

impl<E> Default for Events<E> {
    fn default() -> Self {
        Self {
            next: 0,
            last_step: Vec::new(),
            this_step: Vec::new(),
        }
    }
}

/// Where one reader got to: a value in the state, as the queue is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Reader(u64);

impl<E> Events<E> {
    /// Adds `event`, after every event written before it.
    pub fn write(&mut self, event: E) {
        self.this_step.push((self.next, event));
        self.next += 1;
    }

    /// The step's clear point, first thing in a step.
    pub fn turn(&mut self) {
        self.last_step = core::mem::take(&mut self.this_step);
    }

    /// The events `reader` hasn't seen, oldest first; moves it past each
    /// as it is yielded, so a read stopped early leaves the rest unread.
    pub fn read<'a>(&'a self, reader: &'a mut Reader) -> impl Iterator<Item = &'a E> {
        let from = reader.0;
        self.last_step
            .iter()
            .chain(&self.this_step)
            .filter(move |(n, _)| *n >= from)
            .map(move |(n, event)| {
                reader.0 = n + 1;
                event
            })
    }
}

/// One unit hit another, for some damage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hit {
    /// Who was hit.
    pub target: Id,
    /// How much.
    pub damage: u32,
}

/// The arena's side: the queue and its reader's cursor are fields.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ArenaGame {
    /// Each unit's health.
    pub health: Arena<u32>,
    /// The hits.
    pub hits: Events<Hit>,
    /// Where `damage` got to.
    pub damage_reader: Reader,
}

/// A step: the clear point, then `damage` (reading) before `strike`
/// (writing), so a hit lands the step after it was struck.
pub fn step_arena(game: &mut ArenaGame) {
    game.hits.turn();
    for hit in game.hits.read(&mut game.damage_reader) {
        if let Some(health) = game.health.get_mut(hit.target) {
            *health = health.saturating_sub(hit.damage);
        }
    }
    let ids = game.health.ids();
    for pair in ids.windows(2) {
        game.hits.write(Hit {
            target: pair[1],
            damage: 1,
        });
    }
}

/// The ECS's side: the queue and the cursor are resources, health a
/// component. The same step.
pub fn step_ecs(world: &mut World) {
    // The reader first: taking the queue and then finding no reader would
    // lose the queue.
    let Some(mut reader) = world.resource::<Reader>().copied() else {
        return;
    };
    let Some(mut hits) = world.resource_mut::<Events<Hit>>().map(core::mem::take) else {
        return;
    };
    hits.turn();
    for hit in hits.read(&mut reader) {
        if let Some(health) = world.get_mut::<u32>(hit.target) {
            *health = health.saturating_sub(hit.damage);
        }
    }
    let ids: Vec<Id> = world.query::<u32>().map(|(entity, _)| entity).collect();
    for pair in ids.windows(2) {
        hits.write(Hit {
            target: pair[1],
            damage: 1,
        });
    }
    world.insert_resource(hits);
    world.insert_resource(reader);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reader_sees_each_event_once_whatever_its_place() {
        let mut events = Events::default();
        let mut before = Reader::default();
        let mut after = Reader::default();
        let mut seen_before = Vec::new();
        let mut seen_after = Vec::new();
        for step in 0..4 {
            events.turn();
            seen_before.extend(events.read(&mut before).copied());
            events.write(step);
            seen_after.extend(events.read(&mut after).copied());
        }
        assert_eq!(seen_after, [0, 1, 2, 3]);
        assert_eq!(seen_before, [0, 1, 2]);
    }

    #[test]
    fn a_read_stopped_early_leaves_the_rest_unread() {
        let mut events = Events::default();
        let mut reader = Reader::default();
        events.write(1);
        events.write(2);
        assert_eq!(events.read(&mut reader).next(), Some(&1));
        assert_eq!(events.read(&mut reader).copied().collect::<Vec<_>>(), [2]);
    }

    #[test]
    fn a_world_with_no_reader_keeps_its_queue() {
        let mut world = World::default();
        let mut hits = Events::<Hit>::default();
        let mut arena = Arena::default();
        hits.write(Hit {
            target: arena.insert(()),
            damage: 1,
        });
        world.insert_resource(hits.clone());
        step_ecs(&mut world);
        assert_eq!(world.resource::<Events<Hit>>(), Some(&hits));
    }

    #[test]
    fn the_arena_game_read_back_from_its_text_steps_on_the_same() {
        let mut game = ArenaGame::default();
        for _ in 0..3 {
            game.health.insert(10);
        }
        step_arena(&mut game);
        let text = crate::to_ron(&game);
        let mut copy: ArenaGame = ron::from_str(&text).unwrap();
        for _ in 0..3 {
            step_arena(&mut game);
            step_arena(&mut copy);
            assert_eq!(crate::raw(&copy), crate::raw(&game));
        }
        assert_eq!(
            game.health.iter().map(|(_, h)| *h).collect::<Vec<_>>(),
            [10, 7, 7]
        );
    }

    #[test]
    fn the_ecs_steps_as_the_arena_does() {
        let mut world = World::default();
        let mut game = ArenaGame::default();
        world.insert_resource(Events::<Hit>::default());
        world.insert_resource(Reader::default());
        for _ in 0..3 {
            let entity = world.spawn();
            world.insert(entity, 10_u32);
            game.health.insert(10);
        }
        for _ in 0..4 {
            step_ecs(&mut world);
            step_arena(&mut game);
        }
        assert_eq!(world.resource::<Events<Hit>>(), Some(&game.hits));
        let health: Vec<u32> = world.query::<u32>().map(|(_, h)| *h).collect();
        assert_eq!(health, [10, 7, 7]);
    }
}
