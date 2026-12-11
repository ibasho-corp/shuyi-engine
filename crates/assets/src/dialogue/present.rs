//! Who is there when a scene plays. An `@if` block's steps play only for a
//! character who is [`Present`]; [`Scene::resolved`] gives the scene as it
//! plays for those present. Who that is, and which scripts must keep someone
//! inside an `@if` block, is the game's to say. [`Scene::conditions`] lists
//! who a scene's blocks test, and [`ParsedScene::text_boxes_with`] where
//! each text box it plays is in its file, over a story's variables too.
use crate::prelude::*;

use alloc::collections::BTreeSet;

use shuyi_core::story::{StoryState, Test};

use super::walk::{NO_LINES, each_step};
use super::{CharacterId, ChoiceOption, Lines, ParsedScene, Scene, Step};

/// Who is there when a scene plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Present {
    /// Everyone: every `@if` block plays its first part (a scene viewer; a
    /// scene played outside a story).
    Everyone,
    /// Only these characters.
    Only(BTreeSet<CharacterId>),
}

impl Present {
    /// Only `characters`.
    pub fn only(characters: impl IntoIterator<Item = CharacterId>) -> Self {
        Self::Only(characters.into_iter().collect())
    }

    /// Whether `character` is there.
    pub fn has(&self, character: &CharacterId) -> bool {
        match self {
            Present::Everyone => true,
            Present::Only(characters) => characters.contains(character),
        }
    }
}

impl<D: Clone> Scene<D> {
    /// The scene as it plays for those `present`: every `@if` block of one
    /// character id replaced by the steps of the part that holds, in
    /// reactions and in other blocks too. An `@if <test>` block stays, to
    /// be tested when playback reaches it, its parts resolved. The lines
    /// keep their ids.
    #[must_use]
    pub fn resolved(&self, present: &Present) -> Scene<D> {
        Scene {
            id: self.id.clone(),
            steps: resolved(&self.steps, present),
        }
    }
}

impl<D> Scene<D> {
    /// Whether the scene has a speech or narration line to play, whichever
    /// reply is picked. Run on a [`Scene::resolved`] scene: one with
    /// nothing left to say for those present isn't played.
    pub fn has_text(&self) -> bool {
        self.steps.iter().any(Step::has_text)
    }

    /// Every character an `@if` block of the scene tests (an `@if <test>`'s
    /// bare ids too, and those a `@set` value asks about), in reactions and
    /// in other blocks too, each once, in the order they first appear: who
    /// a preview offers to send away, to see each part played.
    pub fn conditions(&self) -> Vec<CharacterId> {
        let mut found = Vec::new();
        conditions(&self.steps, &mut found);
        found
    }
}

/// Adds the characters the `@if` blocks and `@set` values of `steps` ask
/// about to `found`, those not in it yet.
fn conditions<D>(steps: &[Step<D>], found: &mut Vec<CharacterId>) {
    each_step(steps, |step| {
        let asked = match step {
            Step::Set { value, .. } => value.characters(),
            Step::If { character, .. } => vec![character],
            Step::IfTest { test, .. } => test.characters(),
            _ => Vec::new(),
        };
        for character in asked {
            if !found.contains(character) {
                found.push(character.clone());
            }
        }
    });
}

impl<D> Scene<D> {
    /// Every `@if <test>` of the scene, in reactions and in other blocks
    /// too, in script order: what a preview reads the variables to switch
    /// from.
    pub fn tests(&self) -> Vec<&Test> {
        let mut found = Vec::new();
        tests(&self.steps, &mut found);
        found
    }
}

/// Adds the tests of the `@if <test>` blocks of `steps` to `found`.
fn tests<'a, D>(steps: &'a [Step<D>], found: &mut Vec<&'a Test>) {
    each_step(steps, |step| {
        if let Step::IfTest { test, .. } = step {
            found.push(test);
        }
    });
}

/// One text box of a scene as it plays: where its line is, and the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextBoxAt<'a, D> {
    /// The 1-based line of the file where its step starts.
    pub line: u32,
    /// The speech or narration step.
    pub step: &'a Step<D>,
}

impl<D> ParsedScene<D> {
    /// [`text_boxes_with`](Self::text_boxes_with) over a story with no
    /// variables set.
    pub fn text_boxes(&self, present: &Present, replies: &[usize]) -> Vec<TextBoxAt<'_, D>> {
        self.text_boxes_with(present, &StoryState::default(), replies)
    }

    /// The scene's text boxes (its speech and narration lines), in the
    /// order they play for those `present` from the story `story`, with
    /// where each is: each `@set` passed sets its variable, and each
    /// `@if <test>` is tested as playback reaches it. At the `n`-th reply
    /// choice reached, the reply `replies[n]` is taken, the first when the
    /// list has no `n`-th or names no such reply. A choice with no replies
    /// is passed over, as the player passes it.
    pub fn text_boxes_with(
        &self,
        present: &Present,
        story: &StoryState,
        replies: &[usize],
    ) -> Vec<TextBoxAt<'_, D>> {
        let mut walk = Walk {
            present,
            story: story.clone(),
            replies: replies.iter().copied(),
        };
        let mut out = Vec::new();
        walk.text_boxes(&self.scene.steps, &self.lines, &mut out);
        out
    }

    /// [`text_box_at_with`](Self::text_box_at_with) over a story with no
    /// variables set.
    pub fn text_box_at(&self, line: u32, present: &Present, replies: &[usize]) -> Option<usize> {
        self.text_box_at_with(line, present, &StoryState::default(), replies)
    }

    /// Which of [`text_boxes_with`](Self::text_boxes_with) the file's line
    /// `line` falls in: the last one that starts on it or before it (a
    /// line that goes on below its first, a portrait or music line after
    /// it), the first for a line before them all. `None` for a scene that
    /// has no text box for those `present` from `story`.
    pub fn text_box_at_with(
        &self,
        line: u32,
        present: &Present,
        story: &StoryState,
        replies: &[usize],
    ) -> Option<usize> {
        let boxes = self.text_boxes_with(present, story, replies);
        if boxes.is_empty() {
            return None;
        }
        Some(boxes.iter().rposition(|b| b.line <= line).unwrap_or(0))
    }
}

/// A walk through a scene as it plays: who is there, the story as the
/// steps passed have left it, and the replies to take.
struct Walk<'p, R> {
    present: &'p Present,
    story: StoryState,
    replies: R,
}

impl<R: Iterator<Item = usize>> Walk<'_, R> {
    /// Adds the text boxes of `steps`, found at `lines`, to `out`, as they
    /// play.
    fn text_boxes<'a, D>(
        &mut self,
        steps: &'a [Step<D>],
        lines: &Lines,
        out: &mut Vec<TextBoxAt<'a, D>>,
    ) {
        let mut blocks = lines.blocks.iter();
        for (i, step) in steps.iter().enumerate() {
            let line = lines.steps.get(i).copied().unwrap_or(0);
            let mut parts = || blocks.next().map_or(&[][..], Vec::as_slice);
            let (part, steps) = match step {
                Step::Say { .. } | Step::Narrate { .. } => {
                    out.push(TextBoxAt { line, step });
                    continue;
                }
                Step::Set { name, value } => {
                    let present = |c: &CharacterId| self.present.has(c);
                    if let Some(value) = value.eval(&self.story, &present) {
                        self.story.set(name.clone(), value);
                    }
                    continue;
                }
                Step::Choice { options } => {
                    let parts = parts();
                    if options.is_empty() {
                        continue;
                    }
                    let pick = self
                        .replies
                        .next()
                        .filter(|&r| r < options.len())
                        .unwrap_or(0);
                    (parts.get(pick), &options[pick].steps[..])
                }
                Step::If {
                    character,
                    then,
                    otherwise,
                } => {
                    let holds = self.present.has(character);
                    part_of(parts(), holds, then, otherwise)
                }
                Step::IfTest {
                    test,
                    then,
                    otherwise,
                } => {
                    let holds = test.holds(&self.story, &|c| self.present.has(c));
                    part_of(parts(), holds, then, otherwise)
                }
                _ => continue,
            };
            let lines = part.map_or(&NO_LINES, |p| &p.lines);
            self.text_boxes(steps, lines, out);
        }
    }
}

/// The part of an `@if` block that plays (`then` if it `holds`), and where
/// it is among `parts`.
fn part_of<'a, 'p, D>(
    parts: &'p [super::PartLines],
    holds: bool,
    then: &'a [Step<D>],
    otherwise: &'a [Step<D>],
) -> (Option<&'p super::PartLines>, &'a [Step<D>]) {
    if holds {
        (parts.first(), then)
    } else {
        (parts.get(1), otherwise)
    }
}

/// `steps` with every `@if` block of one character replaced by the part
/// that holds for those `present`, and the parts of each `@if <test>`
/// resolved.
fn resolved<D: Clone>(steps: &[Step<D>], present: &Present) -> Vec<Step<D>> {
    let mut out = Vec::with_capacity(steps.len());
    for step in steps {
        match step {
            Step::If {
                character,
                then,
                otherwise,
            } => {
                let part = if present.has(character) {
                    then
                } else {
                    otherwise
                };
                out.extend(resolved(part, present));
            }
            Step::IfTest {
                test,
                then,
                otherwise,
            } => out.push(Step::IfTest {
                test: test.clone(),
                then: resolved(then, present),
                otherwise: resolved(otherwise, present),
            }),
            Step::Choice { options } => {
                let option = |o: &ChoiceOption<D>| ChoiceOption {
                    steps: resolved(&o.steps, present),
                    ..o.clone()
                };
                out.push(Step::Choice {
                    options: options.iter().map(option).collect(),
                });
            }
            other => out.push(other.clone()),
        }
    }
    out
}
