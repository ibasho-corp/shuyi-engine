//! (d) Enter and exit hooks when a state changes.
//!
//! - **A stage's state** ([`Phase`]): a system asks for the next one; the
//!   change applies at one fixed point of the step ([`Hooks::apply`], first
//!   thing in it), running the old state's exit hooks, then the new one's
//!   enter hooks, each in the order they were registered. A hook is a
//!   plain function on the whole world, so it may spawn and despawn.
//! - **An entity's state** ([`Watched`]): a system writes `now`; one pass
//!   after the systems that write it runs each changed entity's exit and
//!   enter hooks, in id order, and catches `was` up.
//!
//! The states are serde values in the state (hashed and saved); the hooks
//! are code, registered at setup, never saved. The same two types serve
//! the arena world (fields) and the `World` (resources and components).

use serde::{Deserialize, Serialize};

use super::stand_in::{Arena, Entity, Id, World};

/// A stage's state and the one asked for next.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase<S> {
    /// The state now.
    pub now: S,
    /// The state to change to at the next transition point.
    pub next: Option<S>,
}

/// A hook of a world `W`, for one state.
type Hook<W, S> = (S, fn(&mut W));

/// The enter and exit hooks of a stage's state.
pub struct Hooks<W, S> {
    enter: Vec<Hook<W, S>>,
    exit: Vec<Hook<W, S>>,
}

impl<W, S: Clone + PartialEq> Hooks<W, S> {
    /// None yet.
    pub fn new() -> Self {
        Self {
            enter: Vec::new(),
            exit: Vec::new(),
        }
    }

    /// Runs `hook` on entering `state`.
    pub fn on_enter(mut self, state: S, hook: fn(&mut W)) -> Self {
        self.enter.push((state, hook));
        self
    }

    /// Runs `hook` on leaving `state`.
    pub fn on_exit(mut self, state: S, hook: fn(&mut W)) -> Self {
        self.exit.push((state, hook));
        self
    }

    /// The transition point: if a next state was asked for, makes it the
    /// state and runs the hooks; `phase` finds the state in the world.
    pub fn apply(&self, world: &mut W, phase: fn(&mut W) -> &mut Phase<S>) {
        let Some(next) = phase(world).next.take() else {
            return;
        };
        let old = core::mem::replace(&mut phase(world).now, next.clone());
        for (_, hook) in self.exit.iter().filter(|(state, _)| *state == old) {
            hook(world);
        }
        for (_, hook) in self.enter.iter().filter(|(state, _)| *state == next) {
            hook(world);
        }
    }
}

impl<W, S: Clone + PartialEq> Default for Hooks<W, S> {
    fn default() -> Self {
        Self::new()
    }
}

/// An entity's state, and what it was at the last pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watched<S> {
    /// What systems write.
    pub now: S,
    /// What it was at the last pass.
    pub was: S,
}

impl<S: Clone + PartialEq> Watched<S> {
    /// Starts in `state`.
    pub fn new(state: S) -> Self {
        Self {
            now: state.clone(),
            was: state,
        }
    }

    /// The change since the last pass, `(old, new)`, if any; catches up.
    pub fn take_change(&mut self) -> Option<(S, S)> {
        (self.now != self.was).then(|| {
            (
                core::mem::replace(&mut self.was, self.now.clone()),
                self.now.clone(),
            )
        })
    }
}

/// An entity hook: the world, the entity, and the old and new state.
pub type EntityHook<W, K, S> = fn(&mut W, K, &S, &S);

/// The arena's pass: `units` finds the arena in the world.
pub fn watch_arena<W, S: Clone + PartialEq>(
    world: &mut W,
    units: fn(&mut W) -> &mut Arena<Watched<S>>,
    hook: EntityHook<W, Id, S>,
) {
    let mut changes = Vec::new();
    for id in units(world).ids() {
        if let Some(change) = units(world).get_mut(id).and_then(Watched::take_change) {
            changes.push((id, change));
        }
    }
    for (id, (old, new)) in changes {
        hook(world, id, &old, &new);
    }
}

/// The ECS's system: the same pass over a component.
pub fn watch_ecs<S: Clone + PartialEq + 'static>(
    world: &mut World,
    hook: EntityHook<World, Entity, S>,
) {
    let ids: Vec<Entity> = world
        .query::<Watched<S>>()
        .map(|(entity, _)| entity)
        .collect();
    let mut changes = Vec::new();
    for entity in ids {
        if let Some(change) = world
            .get_mut::<Watched<S>>(entity)
            .and_then(Watched::take_change)
        {
            changes.push((entity, change));
        }
    }
    for (entity, (old, new)) in changes {
        hook(world, entity, &old, &new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    enum Stage {
        Menu,
        Play,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    enum Mood {
        Calm,
        Angry,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    struct Game {
        phase: Phase<Stage>,
        units: Arena<Watched<Mood>>,
        log: Vec<String>,
    }

    fn hooks() -> Hooks<Game, Stage> {
        Hooks::<Game, Stage>::new()
            .on_exit(Stage::Menu, |game| {
                game.log.push("left the menu".to_owned())
            })
            .on_enter(Stage::Play, |game| {
                game.units.insert(Watched::new(Mood::Calm));
                game.log.push("began".to_owned());
            })
            .on_enter(Stage::Play, |game| {
                game.log.push("began, second hook".to_owned())
            })
    }

    fn mood(game: &mut Game, id: Id, old: &Mood, new: &Mood) {
        game.log
            .push(format!("unit {} {old:?} to {new:?}", id.index));
    }

    fn run() -> Game {
        let hooks = hooks();
        let mut game = Game {
            phase: Phase {
                now: Stage::Menu,
                next: None,
            },
            units: Arena::default(),
            log: Vec::new(),
        };
        let phase: fn(&mut Game) -> &mut Phase<Stage> = |game| &mut game.phase;
        let units: fn(&mut Game) -> &mut Arena<Watched<Mood>> = |game| &mut game.units;
        hooks.apply(&mut game, phase);
        game.phase.next = Some(Stage::Play);
        hooks.apply(&mut game, phase);
        game.units.insert(Watched::new(Mood::Calm));
        for id in game.units.ids().into_iter().rev() {
            if let Some(unit) = game.units.get_mut(id) {
                unit.now = Mood::Angry;
            }
        }
        watch_arena(&mut game, units, mood);
        watch_arena(&mut game, units, mood);
        game
    }

    #[test]
    fn a_stage_runs_exit_then_enter_hooks_and_units_theirs_in_id_order() {
        let game = run();
        assert_eq!(
            game.log,
            [
                "left the menu",
                "began",
                "began, second hook",
                "unit 0 Calm to Angry",
                "unit 1 Calm to Angry"
            ]
        );
        assert_eq!(crate::raw(&run()), crate::raw(&game));
    }

    #[test]
    fn the_ecs_runs_the_same_entity_hooks() {
        let mut world = World::default();
        world.insert_resource(Vec::<String>::new());
        for _ in 0..2 {
            let entity = world.spawn();
            world.insert(entity, Watched::new(Mood::Calm));
        }
        for entity in world.entities().into_iter().rev() {
            if let Some(unit) = world.get_mut::<Watched<Mood>>(entity) {
                unit.now = Mood::Angry;
            }
        }
        let hook: EntityHook<World, Entity, Mood> = |world, entity, old, new| {
            if let Some(log) = world.resource_mut::<Vec<String>>() {
                log.push(format!("unit {} {old:?} to {new:?}", entity.index));
            }
        };
        watch_ecs(&mut world, hook);
        watch_ecs(&mut world, hook);
        assert_eq!(
            world.resource::<Vec<String>>().unwrap(),
            &["unit 0 Calm to Angry", "unit 1 Calm to Angry"]
        );
    }
}
