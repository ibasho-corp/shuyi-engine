//! Playing a dialogue [`Scene`] one text box at a time. [`DialoguePlayer`]
//! is the state machine only (who stands where, what is said, which reply
//! choice is open, which music the script asked for, what the game's own
//! lines have set (its [`DialogueHooks`]), and the story's variables as its
//! `@set` lines leave them); a dialogue screen draws its [`View`] and asks
//! for the music.

use crate::prelude::*;
use alloc::borrow::Cow;
use alloc::sync::Arc;
use core::fmt::Debug;

use shuyi_assets::dialogue::{
    CharacterId, ChoiceOption, Directive, LineId, MusicLine, Present, Scene, Side, Step,
};
use shuyi_assets::names::Names;
use shuyi_core::story::{Change, StoryState};

/// What a game adds to playing a scene: its own lines
/// ([`Directive`]s, such as a place behind the talk) and what they have set
/// so far (its [`Stage`](Self::Stage)), and the tokens it fills into the
/// text (the hero's name, say).
pub trait DialogueHooks: Clone + Debug + PartialEq + Eq {
    /// The game's own lines.
    type Directive: Directive;

    /// What the game's lines have set so far: nothing until the first.
    type Stage: Clone + Debug + Default + PartialEq + Eq;

    /// `text` as shown: the game's tokens filled in. The scene keeps them.
    ///
    /// A game with tokens of its own and name tokens (`{n:<id>}`) fills
    /// both: its own, and the names with [`Names::substitute`]. A game
    /// with only name tokens plays with [`Named`].
    fn fill<'a>(&self, text: &'a str) -> Cow<'a, str>;

    /// Plays the game's line `directive` on `stage`, when the scene reaches
    /// it (read or skipped).
    fn direct(&self, stage: &mut Self::Stage, directive: &Self::Directive);
}

/// The hooks of a game that adds nothing: no lines of its own, no tokens,
/// not even names: a `{n:<id>}` shows as written. A game with name tokens
/// plays with [`Named`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Plain;

impl DialogueHooks for Plain {
    type Directive = shuyi_assets::dialogue::NoDirective;
    type Stage = ();

    fn fill<'a>(&self, text: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(text)
    }

    fn direct(&self, (): &mut (), directive: &Self::Directive) {
        match *directive {}
    }
}

/// The hooks of a game whose only tokens are the names table's: no lines
/// of its own, and `{n:<id>}` and `{N:<id>}` are filled in with
/// [`Names::substitute`]. It goes with the check's
/// [`NoTokens`](shuyi_assets::dialogue::NoTokens).
///
/// ```
/// use std::sync::Arc;
/// use shuyi_assets::names::Names;
/// use shuyi_ui::dialogue::{DialogueHooks, Named};
///
/// let mut names = Names::default();
/// names.names.insert("smith".into(), "ada brook".into());
/// let hooks = Named::new(Arc::new(names));
/// assert_eq!(hooks.fill("Hello, {n:smith}."), "Hello, ada brook.");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    names: Arc<Names>,
}

impl Named {
    /// The hooks that fill in the names of `names`.
    #[must_use]
    pub fn new(names: Arc<Names>) -> Self {
        Self { names }
    }
}

impl DialogueHooks for Named {
    type Directive = shuyi_assets::dialogue::NoDirective;
    type Stage = ();

    fn fill<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.names.substitute(text)
    }

    fn direct(&self, (): &mut (), directive: &Self::Directive) {
        match *directive {}
    }
}

/// A character standing on one side of the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Placed {
    character: CharacterId,
    expression: String,
}

impl Placed {
    fn portrait(&self) -> Portrait<'_> {
        Portrait {
            character: &self.character,
            expression: &self.expression,
        }
    }
}

/// A portrait on screen: who, with which expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Portrait<'a> {
    /// The character.
    pub character: &'a CharacterId,
    /// Their current expression.
    pub expression: &'a str,
}

impl<'a> Portrait<'a> {
    /// `character`'s portrait, with `expression`.
    pub const fn new(character: &'a CharacterId, expression: &'a str) -> Self {
        Self {
            character,
            expression,
        }
    }
}

/// What the screen shows for the current text box, with the game's tokens
/// filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct View<'a, S> {
    /// The left portrait, if any.
    pub left: Option<Portrait<'a>>,
    /// The right portrait, if any.
    pub right: Option<Portrait<'a>>,
    /// Which side is speaking (`None` for narration, or when finished).
    pub speaker: Option<Side>,
    /// The text box's text (`None` once the scene is finished). While a
    /// choice is open, the text box before it (the line being answered).
    pub text: Option<Cow<'a, str>>,
    /// The location/time caption, if one has been shown.
    pub caption: Option<Cow<'a, str>>,
    /// What the game's own lines have set so far.
    pub stage: &'a S,
    /// Whether the text is narration (no speaker).
    pub narration: bool,
    /// The lead's replies, in menu order, while a choice is open: pick
    /// one with [`DialoguePlayer::choose`].
    pub choices: Option<Vec<Cow<'a, str>>>,
}

/// Where a step is: in the scene, or in a reply's reaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct At {
    /// Index in the scene's steps (for a reaction: of its `Choice`).
    step: usize,
    /// For a reaction: the option and the step's index in it.
    reaction: Option<(usize, usize)>,
}

/// What is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Showing {
    /// A text box: the speech or narration step at `At`.
    Text(At),
    /// The choice at this scene step, answering the text box `At` (if any).
    Choice(usize, Option<At>),
    /// The scene is over.
    Finished,
}

/// A reply being played: its reaction. When the reaction ends the scene
/// goes on after the choice, with the portraits as the reaction left them
/// (the script sets any expression change for the rejoin).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Reaction {
    /// The scene step of the `Choice`.
    choice: usize,
    /// The option picked.
    option: usize,
    /// The next reaction step.
    next: usize,
}

/// Plays a scene: each [`advance`](Self::advance) moves to the next text
/// box (speech or narration), applying the portrait and caption steps in
/// between. At a reply choice it waits for [`choose`](Self::choose), plays
/// that reply's reaction, then rejoins the scene after the choice. The
/// `@music` lines passed on the way are kept for [`take_music`](Self::take_music).
/// It plays the scene as it is for those present when it starts: the
/// lines of an `@if` block whose character isn't there are no part of it,
/// read or skipped. It plays over a story's variables
/// ([`with_story`](Self::with_story)): each `@set` line sets one as the
/// scene reaches it, read or skipped, and each `@if <test>` is tested
/// then. The game's own lines play on its stage as the scene reaches them
/// ([`DialogueHooks::direct`]).
/// Pure: no drawing, no clock, no sound. Cheap to clone (the scene is
/// shared), so a copy can be kept as the scene was at a line (a dialogue
/// log).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialoguePlayer<H: DialogueHooks> {
    /// The scene for those present: it has no `@if` block of one
    /// character, and each `@if <test>` it has passed is replaced by the
    /// part that played.
    scene: Arc<Scene<H::Directive>>,
    /// Who is there, for the tests that ask.
    present: Present,
    /// The story's variables as the scene has left them so far.
    story: StoryState,
    /// The story's variables as the scene started.
    story_start: StoryState,
    /// Fills in the game's tokens and plays its lines.
    hooks: H,
    /// Index of the next scene step (after the text box on screen, or the
    /// open choice's).
    next: usize,
    /// The reply being played, if any.
    reaction: Option<Reaction>,
    showing: Showing,
    /// The last text box shown, for an open choice.
    last_text: Option<At>,
    left: Option<Placed>,
    right: Option<Placed>,
    caption: Option<String>,
    /// The last `@music` line reached and not yet taken.
    music: Option<MusicLine>,
    /// What the game's lines have set so far.
    stage: H::Stage,
}

impl<H: DialogueHooks> DialoguePlayer<H> {
    /// Starts `scene` as it plays for those `present`, at its first text
    /// box, with `hooks` filling its text and playing the game's lines,
    /// over a story with no variables set ([`with_story`](Self::with_story)).
    /// A scene with nothing to say for them is finished at once.
    pub fn new(scene: &Scene<H::Directive>, hooks: H, present: &Present) -> Self {
        Self::with_story(scene, hooks, present, &StoryState::default())
    }

    /// Starts `scene` as [`new`](Self::new) does, over the story `story`:
    /// its `@set` lines change a copy, which [`story`](Self::story) gives,
    /// and its `@if <test>` blocks test it as playback reaches them.
    pub fn with_story(
        scene: &Scene<H::Directive>,
        hooks: H,
        present: &Present,
        story: &StoryState,
    ) -> Self {
        let mut player = Self {
            scene: Arc::new(scene.resolved(present)),
            present: present.clone(),
            story: story.clone(),
            story_start: story.clone(),
            hooks,
            next: 0,
            reaction: None,
            showing: Showing::Finished,
            last_text: None,
            left: None,
            right: None,
            caption: None,
            music: None,
            stage: H::Stage::default(),
        };
        player.step_on();
        player
    }

    /// Starts `scene` as [`new`](Self::new) does, then plays it on to its
    /// text box `text_box` (0 is the first) as if each box before it were
    /// read: every portrait, caption and game line before it applied, and
    /// the last `@music` line reached waiting in
    /// [`pending_music`](Self::pending_music), as after a skip. At the
    /// `n`-th reply choice on the way it takes reply `replies[n]`, the
    /// first when the list has no `n`-th or names no such reply: the text
    /// boxes are those of
    /// [`ParsedScene::text_boxes`](shuyi_assets::dialogue::ParsedScene::text_boxes)
    /// with the same replies. A scene with fewer text boxes is finished.
    pub fn from_text_box(
        scene: &Scene<H::Directive>,
        hooks: H,
        present: &Present,
        text_box: usize,
        replies: &[usize],
    ) -> Self {
        let story = StoryState::default();
        Self::from_text_box_with(scene, hooks, present, &story, text_box, replies)
    }

    /// Starts `scene` over the story `story` and plays it on to its text
    /// box `text_box`, as [`from_text_box`](Self::from_text_box) does: the
    /// `@set` lines before it are played too, so [`story`](Self::story) is
    /// as reading up to that box leaves it, and the text boxes are those of
    /// [`ParsedScene::text_boxes_with`](shuyi_assets::dialogue::ParsedScene::text_boxes_with)
    /// over `story`.
    pub fn from_text_box_with(
        scene: &Scene<H::Directive>,
        hooks: H,
        present: &Present,
        story: &StoryState,
        text_box: usize,
        replies: &[usize],
    ) -> Self {
        let mut player = Self::with_story(scene, hooks, present, story);
        let mut replies = replies.iter().copied();
        // The text boxes shown so far, the one on screen among them.
        let mut shown = usize::from(matches!(player.showing, Showing::Text(_)));
        loop {
            match player.showing {
                Showing::Text(_) if shown > text_box => break,
                Showing::Finished => break,
                Showing::Choice(index, _) => {
                    let count = player.options(index).len();
                    player.choose(replies.next().filter(|&r| r < count).unwrap_or(0));
                }
                Showing::Text(_) => player.step_on(),
            }
            if matches!(player.showing, Showing::Text(_)) {
                shown += 1;
            }
        }
        player
    }

    /// What fills the text and plays the game's lines.
    pub fn hooks(&self) -> &H {
        &self.hooks
    }

    /// What the game's lines have set so far.
    pub fn stage(&self) -> &H::Stage {
        &self.stage
    }

    /// What the game's lines have set so far, for the game to take what it
    /// has played from it.
    pub fn stage_mut(&mut self) -> &mut H::Stage {
        &mut self.stage
    }

    /// `text` as shown: the game's tokens filled in. The scene keeps them.
    ///
    /// A game with tokens of its own and name tokens (`{n:<id>}`) fills
    /// both: its own, and the names with [`Names::substitute`]. A game
    /// with only name tokens plays with [`Named`].
    fn fill<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.hooks.fill(text)
    }

    /// The story's variables as the scene has left them so far.
    pub fn story(&self) -> &StoryState {
        &self.story
    }

    /// What the scene has set so far: the changes from the story it
    /// started over ([`StoryState::changes_since`]). A turn game sends them
    /// as one command when the scene ends; applied to the story the scene
    /// started from, they give [`story`](Self::story).
    pub fn story_changes(&self) -> Vec<Change> {
        self.story.changes_since(&self.story_start)
    }

    /// The id of the scene being played.
    pub fn scene_id(&self) -> &str {
        &self.scene.id
    }

    /// The scene being played: the one it was started with, as it is for
    /// those present, each `@if <test>` it has passed replaced by the part
    /// that played.
    pub fn scene(&self) -> &Scene<H::Directive> {
        &self.scene
    }

    /// The step at `at`.
    fn step(&self, at: At) -> Option<&Step<H::Directive>> {
        let step = self.scene.steps.get(at.step)?;
        match (step, at.reaction) {
            (_, None) => Some(step),
            (Step::Choice { options }, Some((option, i))) => options.get(option)?.steps.get(i),
            _ => None,
        }
    }

    /// The step of the text box on screen (while a choice is open, of the
    /// line being answered).
    fn text_step(&self) -> Option<&Step<H::Directive>> {
        let at = match self.showing {
            Showing::Text(at) => Some(at),
            Showing::Choice(_, before) => before,
            Showing::Finished => None,
        };
        at.and_then(|at| self.step(at))
    }

    /// The options of the choice at scene step `index`.
    fn options(&self, index: usize) -> &[ChoiceOption<H::Directive>] {
        match self.scene.steps.get(index) {
            Some(Step::Choice { options }) => options,
            _ => &[],
        }
    }

    /// What to show now.
    pub fn current(&self) -> View<'_, H::Stage> {
        let (text_at, choices) = match self.showing {
            Showing::Text(at) => (Some(at), None),
            Showing::Choice(index, before) => {
                let options = self.options(index);
                let texts = options.iter().map(|o| self.fill(&o.text));
                (before, Some(texts.collect()))
            }
            Showing::Finished => (None, None),
        };
        let step = text_at.and_then(|at| self.step(at));
        let speaker = match step {
            Some(Step::Say { speaker, .. }) => self.side_of(speaker),
            _ => None,
        };
        View {
            left: self.left.as_ref().map(Placed::portrait),
            right: self.right.as_ref().map(Placed::portrait),
            speaker,
            text: step.and_then(Step::text).map(|t| self.fill(t)),
            caption: self.caption.as_deref().map(|c| self.fill(c)),
            stage: &self.stage,
            narration: matches!(step, Some(Step::Narrate { .. })),
            choices,
        }
    }

    /// The id of the line in the text box (while a choice is open, of the
    /// line being answered); `None` once the scene is finished.
    pub fn line(&self) -> Option<&LineId> {
        match self.text_step() {
            Some(Step::Say { line, .. } | Step::Narrate { line, .. }) => Some(line),
            _ => None,
        }
    }

    /// How the line in the text box is said (while a choice is open, the
    /// line being answered): its own `( … )`, else the `@delivery` in force
    /// where it was written. The player never sees it; a voice actor or a
    /// writer's preview does. `None` for a line with neither, or once the
    /// scene is finished.
    pub fn direction(&self) -> Option<&str> {
        match self.text_step() {
            Some(Step::Say { direction, .. } | Step::Narrate { direction, .. }) => {
                direction.as_deref()
            }
            _ => None,
        }
    }

    /// The id of reply `option` of the open choice, if a choice is open and
    /// has it.
    pub fn reply_line(&self, option: usize) -> Option<&LineId> {
        let Showing::Choice(index, _) = self.showing else {
            return None;
        };
        self.options(index).get(option).map(|o| &o.line)
    }

    /// The lines that can come after the one on screen, in order, so their
    /// voice clips can be loaded in time
    /// ([`Ctx::preload_voices`](crate::Ctx::preload_voices)): those of up to
    /// `ahead` text boxes. At a choice they end with the first line each
    /// reply leads to, however many replies there are. The line a choice
    /// answers is on screen already, so it is left out.
    pub fn coming_lines(&self, ahead: usize) -> Vec<LineId> {
        let mut lines: Vec<LineId> = Vec::new();
        let mut player = self.clone();
        while lines.len() < ahead {
            if let Showing::Choice(index, _) = player.showing {
                for option in 0..player.options(index).len() {
                    let mut reply = player.clone();
                    reply.choose(option);
                    // Replies with no reaction lead to the same line.
                    if let Some(line) = reply.text_box_line().filter(|l| !lines.contains(l)) {
                        lines.push(line.clone());
                    }
                }
                break;
            }
            player.advance();
            match player.text_box_line() {
                Some(line) => lines.push(line.clone()),
                None if player.is_choosing() => {}
                None => break,
            }
        }
        lines
    }

    /// The id of the line in the text box, unless a choice answers it.
    fn text_box_line(&self) -> Option<&LineId> {
        self.line().filter(|_| !self.is_choosing())
    }

    /// The music the scene has asked for and [`take_music`](Self::take_music)
    /// hasn't taken yet, without taking it.
    pub fn pending_music(&self) -> Option<&MusicLine> {
        self.music.as_ref()
    }

    /// Moves to the next text box, applying every portrait, caption and
    /// place step before it. After the last one the scene is finished; advancing a
    /// finished scene does nothing. While a choice is open this does
    /// nothing either: [`choose`](Self::choose) a reply.
    pub fn advance(&mut self) {
        if matches!(self.showing, Showing::Text(_)) {
            self.step_on();
        }
    }

    /// Picks reply `option` of the open choice: plays its reaction, then
    /// the scene after the choice. Does nothing if no choice is open or
    /// there is no such option.
    pub fn choose(&mut self, option: usize) {
        let Showing::Choice(index, _) = self.showing else {
            return;
        };
        if option >= self.options(index).len() {
            return;
        }
        self.reaction = Some(Reaction {
            choice: index,
            option,
            next: 0,
        });
        self.step_on();
    }

    /// Advances until a choice is open or the scene is over (skipping a
    /// scene stops at each choice).
    pub fn skip_to_choice(&mut self) {
        while matches!(self.showing, Showing::Text(_)) {
            let before = (self.next, self.reaction);
            self.step_on();
            // Each text box moves the position on; never spin in place.
            if (self.next, self.reaction) == before {
                break;
            }
        }
    }

    /// The music the scene has asked for since the last call: the last
    /// `@music` line reached, whether the lines before it were read or
    /// skipped. `None` if no `@music` line was reached since.
    pub fn take_music(&mut self) -> Option<MusicLine> {
        self.music.take()
    }

    /// Whether a reply choice is waiting for [`choose`](Self::choose).
    pub fn is_choosing(&self) -> bool {
        matches!(self.showing, Showing::Choice(..))
    }

    /// Whether every text box has been shown and advanced past.
    pub fn is_finished(&self) -> bool {
        self.showing == Showing::Finished
    }

    /// Applies steps up to the next text box or choice.
    fn step_on(&mut self) {
        if let Some(r) = self.reaction {
            for i in r.next.. {
                let at = At {
                    step: r.choice,
                    reaction: Some((r.option, i)),
                };
                self.open_tests(at);
                let Some(step) = self.step(at).cloned() else {
                    break;
                };
                if self.apply(&step, at) {
                    self.reaction = Some(Reaction { next: i + 1, ..r });
                    return;
                }
            }
            // The reaction is over: on with the scene.
            self.reaction = None;
        }
        for index in self.next.. {
            let at = At {
                step: index,
                reaction: None,
            };
            self.open_tests(at);
            let Some(step) = self.scene.steps.get(index).cloned() else {
                break;
            };
            match step {
                // A choice without replies (which the validator rejects)
                // is passed over rather than waiting forever.
                Step::Choice { options } if options.is_empty() => {}
                Step::Choice { .. } => {
                    self.showing = Showing::Choice(index, self.last_text);
                    self.next = index + 1;
                    return;
                }
                _ => {
                    if self.apply(&step, at) {
                        self.next = index + 1;
                        return;
                    }
                }
            }
        }
        self.showing = Showing::Finished;
    }

    /// Puts in place of each `@if <test>` at `at` the part that plays
    /// ([`Self::take_part`]), until what stands there is something else (a
    /// part may start with another block). A block left in place stays, to
    /// be passed over as a step that shows nothing, never spun on.
    fn open_tests(&mut self, at: At) {
        while let Some(block) = self
            .step(at)
            .filter(|s| matches!(s, Step::IfTest { .. }))
            .cloned()
        {
            self.take_part(at);
            if self.step(at) == Some(&block) {
                return;
            }
        }
    }

    /// Tests the `@if <test>` at `at` over the story as it is now, and puts
    /// the part that plays in its place.
    fn take_part(&mut self, at: At) {
        let scene = Arc::make_mut(&mut self.scene);
        let Some(steps) = (match at.reaction {
            None => Some(&mut scene.steps),
            Some((option, _)) => match scene.steps.get_mut(at.step) {
                Some(Step::Choice { options }) => options.get_mut(option).map(|o| &mut o.steps),
                _ => None,
            },
        }) else {
            return;
        };
        let i = at.reaction.map_or(at.step, |(_, i)| i);
        let Some(Step::IfTest {
            test,
            then,
            otherwise,
        }) = steps.get_mut(i)
        else {
            return;
        };
        let present = &self.present;
        let part = if test.holds(&self.story, &|c| present.has(c)) {
            core::mem::take(then)
        } else {
            core::mem::take(otherwise)
        };
        steps.splice(i..=i, part);
    }

    /// Applies `step` (found at `at`). Returns whether it is a text box,
    /// which is now shown.
    fn apply(&mut self, step: &Step<H::Directive>, at: At) -> bool {
        match step {
            Step::Caption { text } => self.caption = Some(text.clone()),
            Step::Place {
                side,
                character,
                expression,
            } => {
                let placed = Some(Placed {
                    character: character.clone(),
                    expression: expression.clone(),
                });
                match side {
                    Side::Left => self.left = placed,
                    Side::Right => self.right = placed,
                }
            }
            Step::Clear { side: Side::Left } => self.left = None,
            Step::Clear { side: Side::Right } => self.right = None,
            Step::Say {
                speaker,
                expression: Some(expression),
                ..
            } => {
                for p in [&mut self.left, &mut self.right].into_iter().flatten() {
                    if &p.character == speaker {
                        p.expression.clone_from(expression);
                    }
                }
            }
            Step::Music(music) => self.music = Some(music.clone()),
            Step::Directive(directive) => self.hooks.direct(&mut self.stage, directive),
            Step::Set { name, value } => {
                let present = &self.present;
                if let Some(value) = value.eval(&self.story, &|c| present.has(c)) {
                    self.story.set(name.clone(), value);
                }
            }
            // The scene was resolved for those present, and `step_on` takes
            // each `@if <test>`'s part before it gets here: no blocks reach
            // this. A step of a later format plays as nothing.
            _ => {}
        }
        if step.text().is_some() {
            self.showing = Showing::Text(at);
            self.last_text = Some(at);
            return true;
        }
        false
    }

    /// The side `character` stands on.
    fn side_of(&self, character: &CharacterId) -> Option<Side> {
        let on = |p: &Option<Placed>| p.as_ref().is_some_and(|p| &p.character == character);
        if on(&self.left) {
            Some(Side::Left)
        } else if on(&self.right) {
            Some(Side::Right)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
