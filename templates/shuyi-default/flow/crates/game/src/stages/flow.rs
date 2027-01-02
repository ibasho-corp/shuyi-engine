//! The flow: the screen that holds the game's stages and moves between
//! them (the engine's ADR-0003 §1). `shuyi new` wrote it because the game
//! has more than one stage; the title starts it in the first
//! ([`stages::start`]). It shows the stage it holds, which plays as if it
//! were on the stack itself: the flow takes its name, its actions, its
//! scene and what it hands the tools. From each stage it moves to the
//! next, and from the last back to the first:
//!
//! - by a **door**, a move no part of the template declares: the action
//!   `Travel` takes it ([`stages::door`]), bound in `files/keymap.ron`;
//! - by a **move** a part declares, such as a touch that starts a battle:
//!   the move's module says when the stage it leaves is done
//!   ([`stages::leaves`]), on a frame the stage asks for nothing itself.
//!
//! What crosses between stages is the flow's to keep, never a stage's:
//! [`Carry`], which says where the game came from. Grow it with what your
//! stages hand each other (a party, an inventory, the place a battle is
//! at), and build each stage from it.

use std::any::{Any, TypeId};

use shuyi::core::prelude::StateHash;
use shuyi::prelude::*;

use crate::Data;
use crate::stages::{self, Action};

/// One of the game's stages: its place in [`stages::names`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct StageId(pub usize);

impl StageId {
    /// Its id, as the template's part names it (`top-down-grid`).
    pub fn name(self) -> &'static str {
        stages::names().get(self.0).copied().unwrap_or_default()
    }

    /// The stage the flow goes to from this one: the next, and the first
    /// after the last.
    pub fn next(self) -> Self {
        Self((self.0 + 1) % stages::names().len().max(1))
    }
}

/// What crosses from one stage to the next: the flow keeps it, and a stage
/// is built from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carry {
    /// The stage the game came from.
    pub from: StageId,
}

/// The flow screen: the stage it holds, and what crossed into it.
pub struct Flow {
    /// The stage it is in.
    at: StageId,
    /// What crossed into it: `None` in the stage the game started in.
    carry: Option<Carry>,
    /// The stage's top screen.
    stage: Box<dyn Screen<Data>>,
}

impl Flow {
    /// The flow in the first stage, if the game has one.
    pub fn start(ctx: &mut Ctx<Data>) -> Option<Self> {
        Self::enter(ctx, StageId(0), None)
    }

    /// The flow in each stage, for the check that the game's controls fit
    /// each target: each declares its stage's actions, and `Travel` where a
    /// door leads out of it.
    pub fn every(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
        (0..stages::names().len())
            .filter_map(|at| Self::enter(ctx, StageId(at), None))
            .map(|flow| Box::new(flow) as Box<dyn Screen<Data>>)
            .collect()
    }

    /// The flow in the stage `at`, with what crossed into it.
    fn enter(ctx: &mut Ctx<Data>, at: StageId, carry: Option<Carry>) -> Option<Self> {
        let stage = stages::first(ctx, at.0)?;
        Some(Self { at, carry, stage })
    }

    /// The stage it is in.
    pub fn at(&self) -> StageId {
        self.at
    }

    /// What crossed into it, if it came from another stage.
    pub fn carry(&self) -> Option<Carry> {
        self.carry
    }

    /// The flow in the next stage, in place of this one: the stack takes
    /// this stage's sounds with it.
    fn travel(&self, ctx: &mut Ctx<Data>) -> Transition<Data> {
        let carry = Carry { from: self.at };
        match Self::enter(ctx, self.at.next(), Some(carry)) {
            Some(next) => Transition::Replace(Box::new(next)),
            None => Transition::None,
        }
    }

    /// What the stage's transition `transition` does to the flow: a screen
    /// it replaces itself with is held in its place, the rest is the
    /// flow's own (a push goes above it, a pop leaves the flow).
    fn hold(&mut self, transition: Transition<Data>) -> Transition<Data> {
        match transition {
            Transition::Replace(stage) => Transition::Replace(Box::new(Self {
                at: self.at,
                carry: self.carry,
                stage,
            })),
            other => other,
        }
    }
}

impl Screen<Data> for Flow {
    fn name(&self) -> &'static str {
        self.stage.name()
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<Action>) -> Transition<Data> {
        if let Some(travel) = stages::door(self.at.0)
            && input.actions.contains(&travel)
        {
            return self.travel(ctx);
        }
        let transition = self.stage.update(ctx, input);
        // What the stage asked for itself comes first: a Cancel, a screen
        // it pushes or what it pops with is never lost to a move.
        if matches!(transition, Transition::None)
            && stages::leaves(self.at.0, self.stage.as_ref(), ctx)
        {
            return self.travel(ctx);
        }
        self.hold(transition)
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        self.stage.draw(ctx, buf);
    }

    fn debug_draw(&self, ctx: &Ctx<Data>, out: &mut shuyi::ui::debug::gizmo::Gizmos) {
        self.stage.debug_draw(ctx, out);
    }

    fn debug_readout(&self, ctx: &Ctx<Data>) -> Vec<String> {
        let mut lines = self.stage.debug_readout(ctx);
        // check-text: not player text, the debug view's readout
        lines.push(format!("flow: in {}", self.at.name()));
        if let Some(carry) = self.carry {
            // check-text: not player text, the debug view's readout
            lines.push(format!("flow: came from {}", carry.from.name()));
        }
        lines
    }

    fn is_overlay(&self) -> bool {
        self.stage.is_overlay()
    }

    /// The stage's, and `Travel` where a door leads out of it.
    fn actions(&self) -> Option<Vec<Action>> {
        let mut actions = self.stage.actions()?;
        actions.extend(stages::door(self.at.0));
        Some(actions)
    }

    fn state_hash(&self) -> Option<StateHash> {
        self.stage.state_hash()
    }

    /// The flow's own type, and the stage's: the game names a stage by its
    /// type, as in `BasicGame::pause_on_focus_lost`.
    fn is_type(&self, screen: TypeId) -> bool {
        screen == TypeId::of::<Self>() || self.stage.is_type(screen)
    }

    /// The stage's top screen, so the tools and the tests find it as if
    /// it were on the stack.
    fn as_any(&self) -> Option<&dyn Any> {
        self.stage.as_any()
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        self.stage.as_any_mut()
    }

    fn covered(&mut self, ctx: &mut Ctx<Data>) {
        self.stage.covered(ctx);
    }

    fn stopping(&mut self, ctx: &mut Ctx<Data>) {
        self.stage.stopping(ctx);
    }

    fn uncovered(&mut self, ctx: &mut Ctx<Data>, result: Option<ScreenResult>) -> Transition<Data> {
        let transition = self.stage.uncovered(ctx, result);
        self.hold(transition)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use shuyi::platform::SystemEvent;

    use super::*;

    /// A stage that counts how often it is told to save.
    struct Keeper(Rc<Cell<u32>>);

    impl Screen<Data> for Keeper {
        fn name(&self) -> &'static str {
            "keeper"
        }

        fn update(&mut self, _: &mut Ctx<Data>, _: &FrameInput<Action>) -> Transition<Data> {
            Transition::None
        }

        fn draw(&self, _: &Ctx<Data>, _: &mut GlyphBuffer) {}

        fn stopping(&mut self, _: &mut Ctx<Data>) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn the_stage_held_saves_as_the_game_stops() {
        let saves = Rc::new(Cell::new(0));
        let mut flow = Flow {
            at: StageId(0),
            carry: None,
            stage: Box::new(Keeper(Rc::clone(&saves))),
        };
        flow.stopping(&mut crate::game().ctx().unwrap());
        assert_eq!(saves.get(), 1);
    }

    #[test]
    fn a_lost_focus_over_a_stage_the_flow_holds_pauses_it() {
        let flow = Flow {
            at: StageId(0),
            carry: None,
            stage: Box::new(Keeper(Rc::default())),
        };
        let game = crate::game().pause_on_focus_lost::<Keeper>();
        let mut playing = game.game(game.ctx().unwrap()).unwrap();
        playing.push(Box::new(flow));
        let mut h = game.harness_on(playing);
        h.system(SystemEvent::FocusLost);
        assert_eq!(h.screens(), ["title", "keeper", "pause"]);
    }
}
