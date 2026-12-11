//! Walking a scene: [`ParsedScene::walk`] visits every step with the line
//! it came from, inside replies and both parts of every `@if` block, and
//! [`Scene::texts_mut`] visits every text a player reads, to change it.
//! The engine's own passes over a scene's steps go through these (2289).
use crate::prelude::*;

use super::{
    LineId, Lines, NARRATION_SPEAKER, ParsedScene, PartLines, REPLY_SPEAKER, Scene, Step,
    line_id::CAPTION_SPEAKER,
};

/// One step of a scene as [`ParsedScene::walk`] visits it: the step, where
/// it is in the file, and what it is inside.
///
/// `#[non_exhaustive]` (ADR-0039): the walk may tell more about a step as
/// the format grows.
#[derive(Debug)]
#[non_exhaustive]
pub struct StepAt<'a, D> {
    /// The step.
    pub step: &'a Step<D>,
    /// The 1-based line of the file where it starts; 0 for a step whose
    /// line the scene doesn't record (a scene built in code).
    pub line: u32,
    /// How many blocks (`@choice`, `@if` of either kind) it is inside: 0
    /// for a step of the scene itself.
    pub depth: usize,
    /// Whether it is in a reply's reaction, at any depth.
    pub in_reply: bool,
    /// Whether it is in a part of an `@if` block (`Step::If` or
    /// `Step::IfTest`, either part), at any depth.
    pub in_if: bool,
    /// Which part of the innermost block around it the step is in: a
    /// `@choice`'s option by its place in the menu, from 0; an `@if`
    /// block's part played when it holds, 0, or its `@else`, 1. `None`
    /// for a step of the scene itself (depth 0).
    pub part: Option<usize>,
    /// For a block step, where each of its parts is (a `@choice`'s options;
    /// an `@if` block's part played when it holds, then its `@else`'s):
    /// each option's line is its `* tone: text`. Empty for any other step,
    /// and for a block whose parts the scene doesn't record.
    pub parts: &'a [PartLines],
}

impl<D> Clone for StepAt<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for StepAt<'_, D> {}

/// Where the steps of a block part the scene keeps no record of are:
/// nowhere.
pub(super) static NO_LINES: Lines = Lines {
    steps: Vec::new(),
    blocks: Vec::new(),
};

impl<D> ParsedScene<D> {
    /// Calls `f` on every step of the scene once, in file order, with its
    /// line ([`StepAt`]): a block step (`@choice`, `@if` of either kind)
    /// before the steps inside it; a `@choice`'s replies' reactions in
    /// menu order; an `@if` block's steps, then its `@else`'s.
    ///
    /// ```
    /// use shuyi_assets::dialogue::{NoDirective, Step, parse_dlg};
    ///
    /// let source = "@scene gate\n@left mentor neutral\n@if scout\n\
    ///               mentor: Where is the scout?\n@endif\n@end\n";
    /// let (scenes, errors) = parse_dlg::<NoDirective>("gate.dlg", source);
    /// assert!(errors.is_empty());
    /// let mut said = Vec::new();
    /// scenes[0].walk(|at| {
    ///     if let Step::Say { text, .. } = at.step {
    ///         said.push((at.line, at.in_if, text.clone()));
    ///     }
    /// });
    /// assert_eq!(said, [(4, true, "Where is the scout?".to_owned())]);
    /// ```
    pub fn walk<'a>(&'a self, mut f: impl FnMut(StepAt<'a, D>)) {
        let inside = Inside {
            depth: 0,
            in_reply: false,
            in_if: false,
            part: None,
        };
        walk_steps(&self.scene.steps, &self.lines, inside, &mut f);
    }
}

impl<D> Scene<D> {
    /// Calls `f` on every text of the scene a player reads, to change it in
    /// place, in script order: each caption, speech and narration line, and
    /// each reply's label before its reaction's lines, in both parts of
    /// every `@if` block. Nothing else (a direction, a tone, an id) is
    /// visited. Line ids are kept: call [`Scene::assign_line_ids`] after
    /// for ids from the new text.
    ///
    /// ```
    /// use shuyi_assets::dialogue::{NoDirective, parse_dlg};
    ///
    /// let source = "@scene gate\n> It rains \u{2026}\n@end\n";
    /// let (mut scenes, _) = parse_dlg::<NoDirective>("gate.dlg", source);
    /// let scene = &mut scenes[0].scene;
    /// scene.texts_mut(|text| *text = text.replace('\u{2026}', "..."));
    /// assert_eq!(scene.lines()[0].text, "It rains ...");
    /// ```
    pub fn texts_mut(&mut self, mut f: impl FnMut(&mut String)) {
        texts_in_mut(&mut self.steps, &mut |text| f(text.text));
    }

    /// [`Scene::texts_mut`] with each text's line id: `Some` for a line
    /// (speech, narration, a reply), in the order of [`Scene::lines`], and
    /// `None` for a caption, which has no id. A pass that keeps something
    /// per line (a voice plan, a translation) changes the lines alone.
    ///
    /// ```
    /// use shuyi_assets::dialogue::{NoDirective, parse_dlg};
    ///
    /// let source = "@scene gate\n@caption Dawn\n> Dawn\n@end\n";
    /// let (mut scenes, _) = parse_dlg::<NoDirective>("gate.dlg", source);
    /// let scene = &mut scenes[0].scene;
    /// scene.texts_with_ids_mut(|id, text| {
    ///     if id.is_some() {
    ///         text.push('!');
    ///     }
    /// });
    /// assert_eq!(scene.lines()[0].text, "Dawn!");
    /// ```
    pub fn texts_with_ids_mut(&mut self, mut f: impl FnMut(Option<&LineId>, &mut String)) {
        texts_in_mut(&mut self.steps, &mut |text| {
            f(text.id.as_deref(), text.text);
        });
    }
}

/// What the steps of a list are inside.
#[derive(Clone, Copy)]
struct Inside {
    depth: usize,
    in_reply: bool,
    in_if: bool,
    part: Option<usize>,
}

/// Calls `f` on each of `steps` (found at `lines`, which are `inside`) and
/// the steps inside them, as [`ParsedScene::walk`] says.
fn walk_steps<'a, D>(
    steps: &'a [Step<D>],
    lines: &'a Lines,
    inside: Inside,
    f: &mut impl FnMut(StepAt<'a, D>),
) {
    let mut blocks = lines.blocks.iter();
    for (index, step) in steps.iter().enumerate() {
        let is_block = matches!(
            step,
            Step::Choice { .. } | Step::If { .. } | Step::IfTest { .. }
        );
        let parts = if is_block {
            blocks.next().map_or(&[][..], Vec::as_slice)
        } else {
            &[]
        };
        f(StepAt {
            step,
            line: lines.steps.get(index).copied().unwrap_or(0),
            depth: inside.depth,
            in_reply: inside.in_reply,
            in_if: inside.in_if,
            part: inside.part,
            parts,
        });
        let part = |number: usize| parts.get(number).map_or(&NO_LINES, |p| &p.lines);
        let deeper = Inside {
            depth: inside.depth + 1,
            ..inside
        };
        match step {
            Step::Choice { options } => {
                let reply = Inside {
                    in_reply: true,
                    ..deeper
                };
                for (number, option) in options.iter().enumerate() {
                    let reply = Inside {
                        part: Some(number),
                        ..reply
                    };
                    walk_steps(&option.steps, part(number), reply, f);
                }
            }
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => {
                let branch = Inside {
                    in_if: true,
                    ..deeper
                };
                walk_steps(
                    then,
                    part(0),
                    Inside {
                        part: Some(0),
                        ..branch
                    },
                    f,
                );
                walk_steps(
                    otherwise,
                    part(1),
                    Inside {
                        part: Some(1),
                        ..branch
                    },
                    f,
                );
            }
            _ => {}
        }
    }
}

/// Calls `f` on every step of `steps` and the steps inside them, in the
/// order of [`ParsedScene::walk`], for a pass that needs no lines.
pub(super) fn each_step<'a, D>(steps: &'a [Step<D>], mut f: impl FnMut(&'a Step<D>)) {
    let inside = Inside {
        depth: 0,
        in_reply: false,
        in_if: false,
        part: None,
    };
    walk_steps(steps, &NO_LINES, inside, &mut |at| f(at.step));
}

/// One text a player reads, as [`texts_in_mut`] visits it.
pub(super) struct TextMut<'a> {
    /// Who says it: a character id, [`NARRATION_SPEAKER`],
    /// [`REPLY_SPEAKER`], or `@caption` for a caption.
    pub speaker: &'a str,
    /// The text.
    pub text: &'a mut String,
    /// Its line id; `None` for a caption, which has none.
    pub id: Option<&'a mut LineId>,
}

/// Calls `f` on every text of `steps` a player reads, in the order of
/// [`Scene::texts_mut`].
pub(super) fn texts_in_mut<D>(steps: &mut [Step<D>], f: &mut impl FnMut(TextMut<'_>)) {
    for step in steps {
        match step {
            Step::Caption { text } => f(TextMut {
                speaker: CAPTION_SPEAKER,
                text,
                id: None,
            }),
            Step::Say {
                speaker,
                text,
                line,
                ..
            } => f(TextMut {
                speaker: &speaker.0,
                text,
                id: Some(line),
            }),
            Step::Narrate { text, line, .. } => f(TextMut {
                speaker: NARRATION_SPEAKER,
                text,
                id: Some(line),
            }),
            Step::Choice { options } => {
                for o in options {
                    f(TextMut {
                        speaker: REPLY_SPEAKER,
                        text: &mut o.text,
                        id: Some(&mut o.line),
                    });
                    texts_in_mut(&mut o.steps, f);
                }
            }
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => {
                texts_in_mut(then, f);
                texts_in_mut(otherwise, f);
            }
            Step::Place { .. }
            | Step::Clear { .. }
            | Step::Music(_)
            | Step::Directive(_)
            | Step::Set { .. } => {}
        }
    }
}
