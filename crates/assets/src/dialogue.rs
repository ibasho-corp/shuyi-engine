//! Dialogue scripts (`.dlg` files): scenes of portraits, speech, narration,
//! reply choices and music changes. [`parse_dlg`] turns a file into scenes,
//! [`check_scene`] and [`check_duplicates`] validate them against the
//! game's [`SceneRules`], and [`print_scene`] writes a scene back out.
//! [`write_scene`] writes a changed scene into the file it was read from,
//! keeping its comments and layout, and [`remove_scene`] takes one out.
//! Every line that shows text has a [`LineId`]. Lines in an `@if` block
//! play only while a character is there ([`Present`]), or while a test of
//! the story's variables holds.
//!
//! A story's variables (`shuyi_core::story`, ADR-0184) are declared at a
//! file's top with `@var $name <default>`, before its first scene; a scene sets
//! one with `@set $name = <expression>`, and `@if <test>` tests them when
//! playback reaches it. An `@if` of one character id alone is settled when
//! the scene starts, as before.
//!
//! A game adds directives of its own (a place behind the talk, a cut to a
//! map) with a [`Directive`] type: the parser hands it every `@name` it
//! doesn't know, and a scene keeps the steps it makes in order.
//!
//! As a format (ADR-0007), [`Dlg`] reads a file's scenes
//! ([`DialogueFile`]), and [`scripts_from_parsed`] checks them.
//!
//! The format, for a game that adds no directive:
//!
//! ```text
//! @var $paid false
//!
//! @scene gate_talk
//! @caption The east gate, dusk
//! @left mentor neutral
//! @right scout happy
//! mentor: Is the road clear?
//! scout[sad] (quietly, out of breath): Not since noon.
//!   Riders came over the hill.
//! > Rain begins to fall.
//! @delivery low, keeping out of sight
//! mentor: Then we go by the river.
//! @delivery clear
//! @music storm
//! @choice
//! * earnest: Then we wait.
//!   mentor: Agreed.
//! * wry: Then we pay the ferry.
//!   @set $paid = true
//! @endchoice
//! @if scout
//! scout: I'll keep watch.
//! @else
//! > Nobody keeps watch.
//! @endif
//! @if $paid and scout
//! scout: The ferryman thanks you.
//! @endif
//! @end
//! ```
//!
//! Narration that opens with `(` and holds `):`, such as `(soft): word`,
//! would read as a direction; it is written after an empty one,
//! `> (): (soft): word`, which [`print_scene`] does. Narration that opens
//! with a bracket and holds no `):` is text as it is.
use crate::prelude::*;
use serde::{Deserialize, Serialize};

mod check;
mod line_id;
mod parse;
mod present;
mod walk;
mod write;

use alloc::collections::BTreeMap;
use core::fmt;
use core::marker::PhantomData;

pub use shuyi_core::CharacterId;
use shuyi_core::story::{Expr, StoryDecls, Test, VarName};

pub(crate) use check::{BoxFit, box_fit};
pub use check::{
    NoTokens, SceneRules, Tokens, check_duplicates, check_scene, check_scene_in, lines_at_longest,
    longest_width, token_problems,
};
pub use line_id::{
    Line, LineId, NARRATION_SPEAKER, REPLY_SPEAKER, caption_key, line_hash, scene_of,
};
pub use parse::{
    Lines, ParsedScene, PartLines, bad_id, char_problem, is_id, parse_dlg, parse_dlg_file,
    parse_dlg_file_with,
};
pub use present::{Present, TextBoxAt};
pub use walk::StepAt;
pub use write::{WriteError, remove_scene, write_scene};

use crate::error::{ContentError, codes};
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};

/// How much text a game's dialogue box and reply menu hold: the limits the
/// checks keep a script to, counted in cells ([`text_width`]).
///
/// Kind 2 of ADR-0039: a game builds it in a `const` with
/// [`DialogueLimits::new`] and the `with_<field>` methods, as it grows (2289
/// gave it [`TextChars`], a character policy):
///
/// ```
/// use shuyi_assets::dialogue::DialogueLimits;
///
/// const LIMITS: DialogueLimits = DialogueLimits::new(40, 3).with_max_text(200);
/// assert_eq!(LIMITS.max_options, 4);
/// ```
///
/// [`text_width`]: crate::lang::text_width
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct DialogueLimits {
    /// Cells per line of the text box.
    pub box_width: usize,
    /// Lines of text the text box shows at once: one page.
    pub box_lines: usize,
    /// Longest text of one speech or narration line.
    pub max_text: usize,
    /// Longest text of a reply choice: it must fit the menu.
    pub max_option: usize,
    /// Fewest replies a `@choice` offers.
    pub min_options: usize,
    /// Most replies a `@choice` offers.
    pub max_options: usize,
    /// Most text steps (speech or narration) in one reply's reaction, so
    /// the scene rejoins quickly.
    pub max_reaction_texts: usize,
    /// Which characters a scene's text may hold ([`TextChars`]): what
    /// [`scripts_from_sources`] and [`scripts_from_files`] parse with.
    pub text_chars: TextChars,
}

impl DialogueLimits {
    /// The limits of a text box `box_width` cells wide that shows
    /// `box_lines` lines at once: a line's text fills one page
    /// (`box_width * box_lines`), a reply holds 30 cells, a `@choice`
    /// offers 2 to 4 replies, and a reaction holds 3 text steps.
    #[must_use]
    pub const fn new(box_width: usize, box_lines: usize) -> Self {
        Self {
            box_width,
            box_lines,
            max_text: box_width * box_lines,
            max_option: 30,
            min_options: 2,
            max_options: 4,
            max_reaction_texts: 3,
            text_chars: TextChars::Any,
        }
    }

    /// These limits with [`Self::max_text`] at `max_text`.
    #[must_use]
    pub const fn with_max_text(mut self, max_text: usize) -> Self {
        self.max_text = max_text;
        self
    }

    /// These limits with [`Self::max_option`] at `max_option`.
    #[must_use]
    pub const fn with_max_option(mut self, max_option: usize) -> Self {
        self.max_option = max_option;
        self
    }

    /// These limits with [`Self::min_options`] at `min_options`.
    #[must_use]
    pub const fn with_min_options(mut self, min_options: usize) -> Self {
        self.min_options = min_options;
        self
    }

    /// These limits with [`Self::max_options`] at `max_options`.
    #[must_use]
    pub const fn with_max_options(mut self, max_options: usize) -> Self {
        self.max_options = max_options;
        self
    }

    /// These limits with [`Self::max_reaction_texts`] at
    /// `max_reaction_texts`.
    #[must_use]
    pub const fn with_max_reaction_texts(mut self, max_reaction_texts: usize) -> Self {
        self.max_reaction_texts = max_reaction_texts;
        self
    }

    /// These limits with [`Self::text_chars`] at `text_chars`.
    #[must_use]
    pub const fn with_text_chars(mut self, text_chars: TextChars) -> Self {
        self.text_chars = text_chars;
        self
    }
}

/// Which characters a scene's text may hold: its speech, narration,
/// replies, captions and directions. Comments are not checked, and ids are
/// always lowercase ASCII ([`is_id`]).
///
/// `#[non_exhaustive]` (ADR-0039 kind 6): a game's match over it ends with
/// `_`. Whether the game's font draws a character is checked once its text
/// and atlas load ([`crate::font::undrawn`]), not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum TextChars {
    /// Every character but a control character: the default.
    #[default]
    Any,
    /// Printable ASCII only (`' '` to `'~'`): each other character is an
    /// error at its column, suggesting its ASCII spelling when it has one
    /// ([`crate::font::ascii_spelling`]: `’` is `'`, `…` is `...`).
    Ascii,
}

impl TextChars {
    /// What is wrong with character `c` in dialogue text under this
    /// policy, if anything ([`char_problem`] for [`TextChars::Any`]).
    ///
    /// ```
    /// use shuyi_assets::dialogue::TextChars;
    ///
    /// assert_eq!(TextChars::Any.problem('\u{2019}'), None);
    /// let problem = TextChars::Ascii.problem('\u{2019}').unwrap();
    /// assert!(problem.ends_with("write ' instead"), "{problem}");
    /// ```
    pub fn problem(self, c: char) -> Option<String> {
        if let Some(problem) = char_problem(c) {
            return Some(problem);
        }
        match self {
            TextChars::Ascii if !(' '..='~').contains(&c) => {
                let shown = crate::font::describe(c);
                let message = format!("{shown} in dialogue text isn't plain ASCII");
                Some(match crate::font::ascii_spelling(c) {
                    Some(spelling) => format!("{message}; write {spelling} instead"),
                    None => message,
                })
            }
            TextChars::Any | TextChars::Ascii => None,
        }
    }
}

/// A step a game adds to the format: `@<name> <args>`, for a name the
/// engine's own directives don't use. The parser reads it with
/// [`Directive::parse`], a scene keeps it in order as
/// [`Step::Directive`], and the game plays it.
pub trait Directive: Clone + fmt::Debug + PartialEq + Eq {
    /// Reads the line `@<name> <args>` (`args` trimmed): `None` if none of
    /// the game's directives is called `name`; otherwise the step, if one
    /// could be made, and every problem with the line.
    fn parse(name: &str, args: &str) -> Option<Parsed<Self>>;

    /// The line as written, without its `@` (`place market 3,12`): what
    /// [`print_scene`] writes. Parsing it gives the directive back.
    fn print(&self) -> String;

    /// For a directive that stays in force until the next one of its kind
    /// (a place drawn behind the talk), that kind's name, written as the
    /// directive is (`place`): every part of a `@choice` or an `@if` block
    /// must then leave the same one in force. `None` for one that doesn't
    /// stay.
    fn kind(&self) -> Option<&'static str> {
        None
    }
}

/// What [`Directive::parse`] read from one line.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Parsed<D> {
    /// The step, if the line makes one.
    pub step: Option<D>,
    /// What is wrong with the line, if anything.
    pub errors: Vec<String>,
}

impl<D> Parsed<D> {
    /// A good line that makes `step`.
    pub fn step(step: D) -> Self {
        Self {
            step: Some(step),
            errors: Vec::new(),
        }
    }

    /// A line that makes no step, for `error`.
    pub fn error(error: impl Into<String>) -> Self {
        Self {
            step: None,
            errors: vec![error.into()],
        }
    }
}

/// The directives of a game that adds none: there are no such steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoDirective {}

impl Directive for NoDirective {
    fn parse(_name: &str, _args: &str) -> Option<Parsed<Self>> {
        None
    }

    fn print(&self) -> String {
        match *self {}
    }
}

/// A side of the dialogue screen, where one portrait stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    /// The left portrait.
    Left,
    /// The right portrait.
    Right,
}

impl Side {
    /// The side as written in a script: `left` or `right`.
    pub fn name(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
        }
    }

    /// The other side.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

/// One step of a scene, in script order. `D` is the game's own
/// directives.
///
/// `#[non_exhaustive]` (ADR-0039 kind 6): the format grows steps (2140
/// gave it [`Step::Set`] and [`Step::IfTest`]), so a game's match over it
/// ends with `_`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Step<D = NoDirective> {
    /// `@caption <text>`: a location/time caption, shown until the next one.
    Caption {
        /// The caption.
        text: String,
    },
    /// `@left <id> <expression>`: a character enters (or replaces whoever
    /// is) on `side`.
    Place {
        /// Where.
        side: Side,
        /// Who.
        character: CharacterId,
        /// With which expression.
        expression: String,
    },
    /// `@left clear`: the portrait on `side` leaves.
    Clear {
        /// Which side empties.
        side: Side,
    },
    /// `id: text` or `id[expression]: text`: an on-screen character speaks,
    /// first changing expression if one is given.
    Say {
        /// Who speaks.
        speaker: CharacterId,
        /// The speaker's new expression, if it changes.
        expression: Option<String>,
        /// What they say.
        text: String,
        /// How it is said, for a voice or an actor; never shown, and not
        /// part of the line's id.
        direction: Option<String>,
        /// The line's id.
        line: LineId,
    },
    /// `> text`: narration, no speaker.
    Narrate {
        /// The narration.
        text: String,
        /// How it is said, for a voice or an actor; never shown, and not
        /// part of the line's id.
        direction: Option<String>,
        /// The line's id.
        line: LineId,
    },
    /// `@choice` … `@endchoice`: the replies the player picks from, each
    /// with its own reaction steps. Every option rejoins the scene after
    /// the block.
    Choice {
        /// The options, in menu order.
        options: Vec<ChoiceOption<D>>,
    },
    /// `@music <cue>` or `@music stop`: the music changes when playback
    /// reaches this line, and stays so after the scene.
    Music(MusicLine),
    /// A directive of the game's ([`Directive`]).
    Directive(D),
    /// `@if <character>` … `@else` … `@endif`: steps that play only if the
    /// character is there when the scene plays ([`Present`]), and the
    /// steps that play instead if they aren't.
    If {
        /// Who must be there.
        character: CharacterId,
        /// The steps played if they are.
        then: Vec<Step<D>>,
        /// The steps played if they aren't (none without an `@else`).
        otherwise: Vec<Step<D>>,
    },
    /// `@set $name = <expression>`: the story's variable takes the
    /// expression's value when playback reaches this line.
    Set {
        /// The variable.
        name: VarName,
        /// Its new value, worked out over the story as it is then.
        value: Expr,
    },
    /// `@if <test>` … `@else` … `@endif`, for a test that is more than one
    /// character id: steps that play if the test holds when playback
    /// reaches it (after the `@set` lines before it), and the steps that
    /// play instead if it doesn't.
    IfTest {
        /// The test.
        test: Test,
        /// The steps played if it holds.
        then: Vec<Step<D>>,
        /// The steps played if it doesn't (none without an `@else`).
        otherwise: Vec<Step<D>>,
    },
}

/// What a `@music` line asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MusicLine {
    /// `@music <cue>`: switch to this music cue.
    Cue(String),
    /// `@music stop`: fade the music out.
    Stop,
}

impl MusicLine {
    /// What follows `@music` for [`MusicLine::Stop`].
    pub const STOP: &str = "stop";

    /// What follows `@music` in a script: the cue id, or `stop`.
    pub fn arg(&self) -> &str {
        match self {
            MusicLine::Cue(cue) => cue,
            MusicLine::Stop => Self::STOP,
        }
    }
}

/// One reply the player can pick: `* <tone>: <text>`, then its reaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChoiceOption<D = NoDirective> {
    /// The reply's tone (`earnest`, `wry`…), for writers; not shown.
    pub tone: String,
    /// What is said, shown in the menu.
    pub text: String,
    /// The reply's id.
    pub line: LineId,
    /// The reaction: steps played after picking this option (no choices).
    pub steps: Vec<Step<D>>,
}

impl<D> ChoiceOption<D> {
    /// The reply `text`, of tone `tone`, whose reaction is `steps`; its
    /// id is the default [`LineId`] until a pass of the
    /// languages gives it one.
    #[must_use]
    pub fn new(tone: impl Into<String>, text: impl Into<String>, steps: Vec<Step<D>>) -> Self {
        Self {
            tone: tone.into(),
            text: text.into(),
            line: LineId::default(),
            steps,
        }
    }

    /// This reply, its id `line`.
    #[must_use]
    pub fn with_line(self, line: LineId) -> Self {
        Self { line, ..self }
    }
}

impl<D> Step<D> {
    /// The text of a text step (one text box): a `Say` or `Narrate`.
    pub fn text(&self) -> Option<&str> {
        match self {
            Step::Say { text, .. } | Step::Narrate { text, .. } => Some(text),
            Step::Caption { .. }
            | Step::Place { .. }
            | Step::Clear { .. }
            | Step::Choice { .. }
            | Step::Music(_)
            | Step::Directive(_)
            | Step::If { .. }
            | Step::Set { .. }
            | Step::IfTest { .. } => None,
        }
    }

    /// Whether the step is, or has inside it, a speech or narration line.
    pub fn has_text(&self) -> bool {
        let any = |steps: &[Step<D>]| steps.iter().any(Step::has_text);
        match self {
            Step::Choice { options } => options.iter().any(|o| any(&o.steps)),
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => any(then) || any(otherwise),
            _ => self.text().is_some(),
        }
    }
}

/// One scene: `@scene <id>` … `@end`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Scene<D = NoDirective> {
    /// Scene id, unique across every dialogue file.
    pub id: String,
    /// Its steps, in order.
    pub steps: Vec<Step<D>>,
}

impl<D> Scene<D> {
    /// The scene `id`, its steps `steps`.
    #[must_use]
    pub fn new(id: impl Into<String>, steps: Vec<Step<D>>) -> Self {
        Self {
            id: id.into(),
            steps,
        }
    }
}

impl<D> Default for Scene<D> {
    fn default() -> Self {
        Self {
            id: String::new(),
            steps: Vec::new(),
        }
    }
}

/// Every scene of every dialogue file, by id. Build it with
/// [`DialogueTable::new`] or [`Default`] (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DialogueTable<D = NoDirective> {
    /// Scenes by id.
    pub scenes: BTreeMap<String, Scene<D>>,
    /// The file each scene was written in, by scene id (empty for a table
    /// not read from files).
    pub files: BTreeMap<String, String>,
}

impl<D> Default for DialogueTable<D> {
    fn default() -> Self {
        Self {
            scenes: BTreeMap::new(),
            files: BTreeMap::new(),
        }
    }
}

impl<D> DialogueTable<D> {
    /// The table of `scenes`, by id, read from no file (`files` starts
    /// empty).
    #[must_use]
    pub const fn new(scenes: BTreeMap<String, Scene<D>>) -> Self {
        Self {
            scenes,
            files: BTreeMap::new(),
        }
    }

    /// The scene with id `id`.
    pub fn get(&self, id: &str) -> Option<&Scene<D>> {
        self.scenes.get(id)
    }
}

/// Every scene of every dialogue file, with where each was written: what
/// checks that need more of the game's data run on once that is loaded.
///
/// `#[non_exhaustive]` (ADR-0039 kind 3): it grows (2140 gives it the story's
/// variables), so it is built with `default()` or by
/// [`scripts_from_parsed`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Scripts<D = NoDirective> {
    /// The scenes, by id.
    pub table: DialogueTable<D>,
    /// The scenes as written, in file order.
    pub parsed: Vec<ParsedScene<D>>,
    /// The story's variables, as every file's `@var` lines declare them.
    pub story: StoryDecls,
}

impl<D> Default for Scripts<D> {
    fn default() -> Self {
        Self {
            table: DialogueTable::default(),
            parsed: Vec::new(),
            story: StoryDecls::new(),
        }
    }
}

/// The scenes of one `.dlg` file as written, each with where it is: what
/// the `.dlg` format ([`Dlg`]) reads. [`scripts_from_parsed`] checks them
/// against the game's rules, once its characters, names and music are
/// loaded.
///
/// `#[non_exhaustive]` (ADR-0039 kind 3): it grows (2140 gives it the story's
/// variables), so it is built with [`DialogueFile::new`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DialogueFile<D = NoDirective> {
    /// Its scenes, in file order.
    pub scenes: Vec<ParsedScene<D>>,
    /// The file's name, for error messages (empty for a file not read).
    pub file: String,
    /// The story's variables its `@var` lines declare.
    pub story: StoryDecls,
    /// The 1-based line of each variable's `@var`.
    pub var_lines: BTreeMap<VarName, u32>,
}

impl<D> DialogueFile<D> {
    /// The file of `scenes`, in file order, that declares no variable,
    /// named as its first scene's file.
    pub fn new(scenes: Vec<ParsedScene<D>>) -> Self {
        let file = scenes.first().map_or_default(|s| s.file.clone());
        Self {
            scenes,
            file,
            story: StoryDecls::new(),
            var_lines: BTreeMap::new(),
        }
    }
}

impl<D: 'static> AssetKind for DialogueFile<D> {
    const NAME: &str = "dialogue";
}

/// The `.dlg` format (`dlg`, `.dlg`) of a game whose own directives are
/// `D`: a file's scenes, with every syntax and structure error
/// [`parse_dlg`] finds. The checks that need the game's rules are
/// [`scripts_from_parsed`]'s.
pub struct Dlg<D = NoDirective> {
    /// The characters a scene's text may hold.
    text_chars: TextChars,
    directives: PhantomData<fn() -> D>,
}

impl<D> Dlg<D> {
    /// The format, for a game's directives `D`, whose text holds any
    /// character but a control character ([`TextChars::Any`]).
    pub const fn new() -> Self {
        Self {
            text_chars: TextChars::Any,
            directives: PhantomData,
        }
    }

    /// This format, reading text with the character policy `text_chars`:
    /// give it the game's [`DialogueLimits::text_chars`], so the format
    /// finds what [`scripts_from_sources`] does.
    ///
    /// ```
    /// use shuyi_assets::dialogue::{Dlg, NoDirective, TextChars};
    ///
    /// const DLG: Dlg<NoDirective> = Dlg::new().with_text_chars(TextChars::Ascii);
    /// # let _ = DLG;
    /// ```
    #[must_use]
    pub const fn with_text_chars(mut self, text_chars: TextChars) -> Self {
        self.text_chars = text_chars;
        self
    }
}

impl<D> Default for Dlg<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D> fmt::Debug for Dlg<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Dlg")
    }
}

impl<D: Directive + 'static> TextFormat for Dlg<D> {
    type Asset = DialogueFile<D>;

    fn id(&self) -> &'static str {
        "dlg"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["dlg"]
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        _cx: &DecodeCx<'_>,
    ) -> Result<DialogueFile<D>, Vec<ContentError>> {
        let (parsed, errors) = parse_dlg_file_with(file.shown(), text, self.text_chars);
        if errors.is_empty() {
            Ok(parsed)
        } else {
            Err(errors)
        }
    }
}

/// Like [`scripts_from_sources`], for files given as `(file name,
/// source)` where a `None` source is a file that isn't valid UTF-8 (an
/// error).
pub fn scripts_from_files<D: Directive>(
    files: &[(String, Option<&str>)],
    rules: &impl SceneRules<D>,
) -> Result<Scripts<D>, Vec<ContentError>> {
    let mut sources = Vec::new();
    let mut errors = Vec::new();
    for (file, source) in files {
        match source {
            Some(source) => sources.push((file, *source)),
            None => errors.push(
                ContentError::new(file, "file is not valid UTF-8").with_code(codes::NOT_TEXT),
            ),
        }
    }
    match scripts_from_sources(&sources, rules) {
        Ok(scripts) if errors.is_empty() => Ok(scripts),
        Ok(_) => Err(errors),
        Err(e) => {
            errors.extend(e);
            Err(errors)
        }
    }
}

/// Parses and validates dialogue files given as `(file name, source)`
/// pairs, each scene with [`check_scene`] and the game's own
/// [`SceneRules::scene_problems`], then the scene ids across files. Text
/// is held to the rules' [`DialogueLimits::text_chars`]. Reports every
/// problem, ordered by file and line.
pub fn scripts_from_sources<D: Directive, F: AsRef<str>>(
    files: &[(F, &str)],
    rules: &impl SceneRules<D>,
) -> Result<Scripts<D>, Vec<ContentError>> {
    let mut parsed = Vec::new();
    let mut errors = Vec::new();
    let text_chars = rules.limits().text_chars;
    for (file, source) in files {
        let (file, e) = parse_dlg_file_with(file.as_ref(), source, text_chars);
        errors.extend(e);
        parsed.push(file);
    }
    ScriptsCheck::with_errors(parsed, errors).finish(rules)
}

/// Validates scenes already parsed (`files`, from the `.dlg` format
/// [`Dlg`], in file order) as [`scripts_from_sources`] does: each scene
/// with [`check_scene`] and the game's own [`SceneRules::scene_problems`],
/// then the scene ids across files.
pub fn scripts_from_parsed<D: Directive>(
    files: impl IntoIterator<Item = DialogueFile<D>>,
    rules: &impl SceneRules<D>,
) -> Result<Scripts<D>, Vec<ContentError>> {
    ScriptsCheck::new(files).finish(rules)
}

/// [`scripts_from_parsed`] one scene at a time, for a game that must hand
/// control back to its platform between them (a handheld's update
/// callback, which its OS ends when it runs too long): [`Self::new`], then
/// [`Self::check_next`] as many times as [`Self::unchecked`] says, then
/// [`Self::finish`]. The scripts and the errors are the same.
pub struct ScriptsCheck<D = NoDirective> {
    /// The scenes, in file order.
    scenes: Vec<ParsedScene<D>>,
    /// The story's variables, every file's declarations merged.
    story: StoryDecls,
    /// How many of them are checked.
    checked: usize,
    /// The problems found so far.
    errors: Vec<ContentError>,
}

impl<D: Directive> ScriptsCheck<D> {
    /// The check of the scenes of `files` (from the `.dlg` format [`Dlg`],
    /// in file order), none checked yet. Their story variables are merged:
    /// one declared in two files with two defaults is an error.
    pub fn new(files: impl IntoIterator<Item = DialogueFile<D>>) -> Self {
        Self::with_errors(files, Vec::new())
    }

    /// The check of the scenes of `files`, the problems found reading them
    /// in `errors`.
    fn with_errors(
        files: impl IntoIterator<Item = DialogueFile<D>>,
        mut errors: Vec<ContentError>,
    ) -> Self {
        let mut scenes = Vec::new();
        let mut story = StoryDecls::new();
        let mut first: BTreeMap<VarName, (String, u32)> = BTreeMap::new();
        for file in files {
            for (name, default) in file.story.vars {
                let line = file.var_lines.get(&name).copied().unwrap_or(0);
                let earlier = first.get(&name).zip(story.vars.get(&name));
                if let Some(((at, at_line), was)) = earlier {
                    if *was != default {
                        let message = redeclared(&name, &default, was, at, *at_line);
                        errors.push(ContentError::new(&file.file, message).at(line, None));
                    }
                    continue;
                }
                first.insert(name.clone(), (file.file.clone(), line));
                story.vars.insert(name, default);
            }
            scenes.extend(file.scenes);
        }
        Self {
            scenes,
            story,
            checked: 0,
            errors,
        }
    }

    /// How many scenes are left to check.
    pub fn unchecked(&self) -> usize {
        self.scenes.len() - self.checked
    }

    /// Checks the next scene with [`check_scene`] and the game's own
    /// [`SceneRules::scene_problems`], if one is left.
    pub fn check_next(&mut self, rules: &impl SceneRules<D>) {
        if let Some(scene) = self.scenes.get(self.checked) {
            self.errors.extend(scene_errors(scene, rules, &self.story));
            self.checked += 1;
        }
    }

    /// [`Scripts`] of the scenes, or every problem with them, ordered by
    /// file and line: those [`Self::check_next`] found, and the scene ids
    /// across files. The scenes not checked yet are checked with `rules`
    /// first.
    ///
    /// # Errors
    ///
    /// Every problem found, if there is one.
    pub fn finish(self, rules: &impl SceneRules<D>) -> Result<Scripts<D>, Vec<ContentError>> {
        let mut errors = self.errors;
        for scene in &self.scenes[self.checked..] {
            errors.extend(scene_errors(scene, rules, &self.story));
        }
        let scenes = self.scenes;
        errors.extend(check_duplicates(&scenes));
        if errors.is_empty() {
            let table = DialogueTable {
                scenes: scenes
                    .iter()
                    .map(|p| (p.scene.id.clone(), p.scene.clone()))
                    .collect(),
                files: scenes
                    .iter()
                    .map(|p| (p.scene.id.clone(), p.file.clone()))
                    .collect(),
            };
            Ok(Scripts {
                table,
                parsed: scenes,
                story: self.story,
            })
        } else {
            errors.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
            Err(errors)
        }
    }
}

/// What `$name`, declared with `default`, is told when `was` declared it at
/// `file`:`line` with another default.
pub(crate) fn redeclared(
    name: &VarName,
    default: &shuyi_core::story::Value,
    was: &shuyi_core::story::Value,
    file: &str,
    line: u32,
) -> String {
    format!(
        "{name} is declared here as {default} and at {file}:{line} as {was}; declare it with one default"
    )
}

/// What [`check_scene_in`] and the game's own
/// [`SceneRules::scene_problems`] find in `scene`.
fn scene_errors<D: Directive>(
    scene: &ParsedScene<D>,
    rules: &impl SceneRules<D>,
    story: &StoryDecls,
) -> Vec<ContentError> {
    let mut errors = check_scene_in(scene, rules, story);
    errors.extend(rules.scene_problems(scene));
    errors
}

/// Writes the `@var` line of each variable of `story`, in name order:
/// what a file declares at its top. Parsing the result gives `story` back
/// ([`parse_dlg_file`]) when each text default is printable ASCII, as a
/// `.dlg` literal is; a default built in code with any other character
/// (`StoryDecls::text("$town", "café")`) is written as it is and doesn't
/// read back.
pub fn print_vars(story: &StoryDecls) -> String {
    story
        .vars
        .iter()
        .fold(String::new(), |mut out, (name, default)| {
            for part in ["@var ", name.as_str(), " ", &default.to_string(), "\n"] {
                out.push_str(part);
            }
            out
        })
}

/// Writes `scene` in `.dlg` format (one line per step, reactions indented
/// under their option, an `@if` block's lines as far in as its `@if`),
/// ending with `@end` and a newline. Parsing the result gives `scene`
/// back.
pub fn print_scene<D: Directive>(scene: &Scene<D>) -> String {
    let mut out = format!("@scene {}\n", scene.id);
    for step in &scene.steps {
        print_step(&mut out, step, "");
    }
    out.push_str("@end\n");
    out
}

/// Appends `step`'s line(s) to `out`, each starting with `indent`.
fn print_step<D: Directive>(out: &mut String, step: &Step<D>, indent: &str) {
    if let Some(direction) = direction(step).filter(|d| !writes_inline(step, d)) {
        // A direction the line's ( ) can't hold is the delivery of that
        // line alone.
        for part in [indent, "@delivery ", direction, "\n"] {
            out.push_str(part);
        }
        print_step(out, &undirected(step), indent);
        for part in [indent, "@delivery clear\n"] {
            out.push_str(part);
        }
        return;
    }
    let line = match step {
        Step::Caption { text } => format!("@caption {text}"),
        Step::Place {
            side,
            character,
            expression,
        } => format!("@{} {} {expression}", side.name(), character.0),
        Step::Clear { side } => format!("@{} clear", side.name()),
        Step::Say {
            speaker,
            expression,
            text,
            direction,
            ..
        } => {
            let expression = expression
                .as_ref()
                .map_or(String::new(), |e| format!("[{e}]"));
            let direction = direction
                .as_ref()
                .map_or(String::new(), |d| format!(" ({d})"));
            format!("{}{expression}{direction}: {text}", speaker.0)
        }
        Step::Narrate {
            text,
            direction: Some(d),
            ..
        } => format!("> ({d}): {text}"),
        // Text that would read as a direction goes after an empty one.
        Step::Narrate { text, .. } if text.starts_with('(') && text.contains("):") => {
            format!("> (): {text}")
        }
        Step::Narrate { text, .. } => format!("> {text}"),
        Step::Music(music) => format!("@music {}", music.arg()),
        Step::Directive(directive) => format!("@{}", directive.print()),
        Step::Set { name, value } => format!("@set {name} = {value}"),
        Step::Choice { options } => {
            out.push_str("@choice\n");
            for o in options {
                for part in ["* ", &o.tone, ": ", &o.text, "\n"] {
                    out.push_str(part);
                }
                for s in &o.steps {
                    print_step(out, s, "  ");
                }
            }
            "@endchoice".to_owned()
        }
        Step::If {
            character,
            then,
            otherwise,
        } => print_if(out, &character.0, then, otherwise, indent),
        Step::IfTest {
            test,
            then,
            otherwise,
        } => print_if(out, &if_test(test), then, otherwise, indent),
    };
    out.push_str(indent);
    out.push_str(&line);
    out.push('\n');
}

/// Whether the speech or narration line `step` can name `direction` in its
/// own ( ): a speech line's ends at the first `:`, a narration line's at
/// the first `):`.
fn writes_inline<D>(step: &Step<D>, direction: &str) -> bool {
    let end = if matches!(step, Step::Say { .. }) {
        ":"
    } else {
        "):"
    };
    !direction.contains(end)
}

/// The direction of the speech or narration line `step`, if it has one.
fn direction<D>(step: &Step<D>) -> Option<&str> {
    match step {
        Step::Say { direction, .. } | Step::Narrate { direction, .. } => direction.as_deref(),
        _ => None,
    }
}

/// `step` with no direction of its own.
fn undirected<D: Clone>(step: &Step<D>) -> Step<D> {
    let mut step = step.clone();
    if let Step::Say { direction, .. } | Step::Narrate { direction, .. } = &mut step {
        *direction = None;
    }
    step
}

/// What follows `@if` for `test`: the test, in parentheses when it would
/// read back as a character's id (`false` or `3` alone).
fn if_test(test: &Test) -> String {
    let test = test.to_string();
    if parse::reads_as_id(&test) {
        format!("({test})")
    } else {
        test
    }
}

/// Appends an `@if <test>` block's lines but its `@endif` to `out`, each
/// starting with `indent`, and gives the `@endif`.
fn print_if<D: Directive>(
    out: &mut String,
    test: &str,
    then: &[Step<D>],
    otherwise: &[Step<D>],
    indent: &str,
) -> String {
    for part in [indent, "@if ", test, "\n"] {
        out.push_str(part);
    }
    for s in then {
        print_step(out, s, indent);
    }
    if !otherwise.is_empty() {
        out.push_str(indent);
        out.push_str("@else\n");
    }
    for s in otherwise {
        print_step(out, s, indent);
    }
    "@endif".to_owned()
}

#[cfg(test)]
pub(crate) mod tests;
