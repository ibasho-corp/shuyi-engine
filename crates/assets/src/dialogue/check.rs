//! Checks on parsed scenes: who is on screen, known characters and
//! expressions, text length, tokens and names written out, reply choices,
//! `@if` blocks, the story's variables (declared, and of the right type),
//! music cues, line ids that clash, and scene ids unique across files. What the game knows (its characters, portraits, tokens and
//! cues) comes from its [`SceneRules`].
use crate::prelude::*;

use alloc::collections::BTreeMap;

use shuyi_core::story::{Expr, StoryDecls, StoryError, Test, VarName};
use shuyi_core::text::{Part, split_tokens};

use super::line_id::line_hash;
use super::parse::{Lines, ParsedScene, PartLines};
use super::{
    CharacterId, ChoiceOption, DialogueLimits, Directive, MusicLine, NARRATION_SPEAKER,
    REPLY_SPEAKER, Side, Step,
};
use crate::error::ContentError;
use crate::font::CellWidths;
use crate::lang::text_width;
use crate::names::{Literals, Names, is_name_id, name_token};
use crate::text::{Filling, most_lines};

/// The `{tokens}` a game fills in itself, besides the names table's
/// (`{n:<id>}`, [`Names`]): a player-named hero's name, say.
pub trait Tokens {
    /// The most cells `{token}` can become, or `None` if it isn't one of
    /// the game's tokens.
    fn longest(&self, token: &str) -> Option<usize>;

    /// What a `{token}` that is neither the game's nor a name token is
    /// told.
    fn unknown(&self, token: &str) -> String {
        format!("unknown token \"{{{token}}}\"; use a name, {{n:<id>}}")
    }

    /// What the name token `{token}` (naming `id`) is told before the
    /// table is asked: a name the game fills in some other way. `None`
    /// for most ids.
    fn reserved_name(&self, _id: &str, _token: &str) -> Option<String> {
        None
    }

    /// What the name token `{token}` is told when `id` isn't in the names
    /// table.
    fn unknown_name(&self, id: &str, token: &str) -> String {
        format!("unknown name id \"{id}\" in {{{token}}}")
    }

    /// What a display name written out in a line (`form`, of name `id`)
    /// is told instead of the usual advice, if the game fills that name in
    /// some other way.
    fn written_name(&self, _id: &str, _form: &str) -> Option<String> {
        None
    }
}

/// The tokens of a game that fills in nothing but names. Play its scenes
/// with `Named` (or `Plain` if its text has no name tokens).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoTokens;

impl Tokens for NoTokens {
    fn longest(&self, _token: &str) -> Option<usize> {
        None
    }
}

/// What [`check_scene`] checks a scene against: the game's limits, tokens
/// and names, and whatever it knows of its characters, portraits and
/// music. A check the game has nothing for passes.
pub trait SceneRules<D> {
    /// How much text the box and the menu hold.
    fn limits(&self) -> &DialogueLimits;

    /// How many cells each character takes, which the limits count: the
    /// font atlas's ([`CellWidths::of`]). One cell for every character,
    /// the default, when the game doesn't say.
    fn widths(&self) -> &CellWidths {
        &CellWidths::NARROW
    }

    /// The game's own `{tokens}`.
    fn tokens(&self) -> &dyn Tokens;

    /// The names table, when it loaded: name tokens and names written out
    /// are checked against it, and every name token counts as its longest
    /// name.
    fn names(&self) -> Option<&Names> {
        None
    }

    /// Whether `character` may be placed and speak.
    fn can_speak(&self, _character: &CharacterId) -> bool {
        true
    }

    /// What is wrong with `character` showing `expression`, if anything.
    fn expression_problem(&self, _character: &CharacterId, _expression: &str) -> Option<String> {
        None
    }

    /// What is wrong with `speaker` saying a line of `cells` cells (at
    /// most, tokens filled in), if anything, beyond the box's limit.
    fn speech_problem(&self, _speaker: &CharacterId, _cells: usize) -> Option<String> {
        None
    }

    /// What is wrong with `@music <cue>`, if anything.
    fn music_problem(&self, _cue: &str) -> Option<String> {
        None
    }

    /// The game's own checks on `parsed`, which
    /// [`scripts_from_sources`](super::scripts_from_sources) runs after
    /// [`check_scene`].
    fn scene_problems(&self, _parsed: &ParsedScene<D>) -> Vec<ContentError> {
        Vec::new()
    }
}

/// Who stands on the left and right.
type Screen<'a> = [Option<&'a CharacterId>; 2];

/// Checks one scene against `rules`, replaying it to know who is on
/// screen at each line, as [`check_scene_in`] does for a story that
/// declares no variable.
pub fn check_scene<D: Directive>(
    parsed: &ParsedScene<D>,
    rules: &impl SceneRules<D>,
) -> Vec<ContentError> {
    check_scene_in(parsed, rules, &StoryDecls::new())
}

/// Checks one scene against `rules` and the story's variables `story`,
/// replaying it to know who is on screen at each line: each variable an
/// `@set` or an `@if <test>` names must be declared, and of the type its
/// use needs.
pub fn check_scene_in<D: Directive>(
    parsed: &ParsedScene<D>,
    rules: &impl SceneRules<D>,
    story: &StoryDecls,
) -> Vec<ContentError> {
    let mut c = Checker {
        file: &parsed.file,
        rules,
        story,
        limits: *rules.limits(),
        widths: rules.widths(),
        tokens: rules.tokens(),
        names: rules.names(),
        longest_name: rules.names().map(|names| names.longest(rules.widths())),
        literals: rules.names().map(Literals::of),
        hashes: BTreeMap::new(),
        errors: Vec::new(),
    };
    let mut state = State::default();
    c.steps(&parsed.scene.steps, &parsed.lines, &mut state);
    if !parsed.scene.steps.iter().any(Step::has_text) {
        c.err(
            parsed.line,
            format!("scene \"{}\" has no speech or narration", parsed.scene.id),
        );
    }
    c.errors
}

/// The most speech and narration lines `steps` can play: an `@if` block
/// counts as its longer part.
fn texts<D>(steps: &[Step<D>]) -> usize {
    let count = |step: &Step<D>| match step {
        Step::If {
            then, otherwise, ..
        }
        | Step::IfTest {
            then, otherwise, ..
        } => texts(then).max(texts(otherwise)),
        _ => usize::from(step.text().is_some()),
    };
    steps.iter().map(count).sum()
}

/// What the replay knows at a point of the scene: who is on screen, the
/// caption, and the game's directives in force, by kind
/// ([`Directive::kind`]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct State<'a, D> {
    screen: Screen<'a>,
    caption: Option<&'a str>,
    in_force: BTreeMap<&'static str, &'a D>,
}

impl<D> Default for State<'_, D> {
    fn default() -> Self {
        Self {
            screen: [None; 2],
            caption: None,
            in_force: BTreeMap::new(),
        }
    }
}

impl<D: PartialEq> State<'_, D> {
    /// The first kind (by name) of directive that `self` and `other` leave
    /// different ones of in force.
    fn other_directive(&self, other: &Self) -> Option<&'static str> {
        let mut kinds: Vec<&'static str> = self
            .in_force
            .keys()
            .chain(other.in_force.keys())
            .copied()
            .collect();
        kinds.sort_unstable();
        kinds
            .into_iter()
            .find(|kind| self.in_force.get(kind) != other.in_force.get(kind))
    }
}

struct Checker<'a, R> {
    file: &'a str,
    rules: &'a R,
    /// The story's variables.
    story: &'a StoryDecls,
    limits: DialogueLimits,
    /// How many cells each character takes.
    widths: &'a CellWidths,
    tokens: &'a dyn Tokens,
    names: Option<&'a Names>,
    /// The width of the longest name of `names`, found once for the scene
    /// rather than for each line.
    longest_name: Option<usize>,
    /// The literal forms of `names`, found once for the scene too.
    literals: Option<Literals<'a>>,
    /// The first line of the scene with each line-id hash: its source
    /// line, speaker and text.
    hashes: BTreeMap<String, (u32, String, String)>,
    errors: Vec<ContentError>,
}

/// Cells `text` can take once every token is filled in, at most
/// ([`text_width`], a wide character of `widths` two cells): the game's
/// `tokens` at their longest ([`Tokens::longest`]) and every name token
/// as `longest_name` (the longest name in the table, so a rename can't
/// push the line over its limit). Unknown tokens, and name tokens without
/// a table, count as written.
pub fn longest_width(
    text: &str,
    tokens: &dyn Tokens,
    longest_name: Option<usize>,
    widths: &CellWidths,
) -> usize {
    split_tokens(text)
        .map(|part| match part {
            Part::Text(t) | Part::Unclosed(t) => text_width(t, widths),
            Part::Token(t) => token_cells(t, tokens, longest_name, widths),
        })
        .sum()
}

/// Cells `{token}` takes at its longest, as [`longest_width`] counts it.
fn token_cells(
    token: &str,
    tokens: &dyn Tokens,
    longest_name: Option<usize>,
    widths: &CellWidths,
) -> usize {
    filled_cells(token, tokens, longest_name).unwrap_or(text_width(token, widths) + 2)
}

/// The most cells of what `{token}` is filled in with; `None` for one left
/// as written.
fn filled_cells(token: &str, tokens: &dyn Tokens, longest_name: Option<usize>) -> Option<usize> {
    match (name_token(token), longest_name) {
        (Some(_), Some(longest)) => Some(longest),
        _ => tokens.longest(token),
    }
}

/// The most lines `text` takes in a box `width` cells wide ([`word_wrap`],
/// a wide character of `widths` two cells), whatever its tokens are filled
/// in with: each with any text no wider than [`longest_width`] counts it.
/// So a line that fits the box here fits it with any player's name of up
/// to `longest_name` cells. Unknown tokens, and name tokens without a
/// table, count as written.
///
/// While every word fits the box, the worst is a name as long as the
/// longest that never breaks. In Japanese text it stays with the character
/// before it too, as a name that starts with `ー` or a small kana does.
///
/// A word wider than the box, its token filled in, is cut, and there a
/// name that breaks can take more lines: in 9 cells, `{n:a}cb.` takes two
/// with a name of nine letters and three with `x yyyxyxy` (`x`,
/// `yyyxyxycb`, `.`). The count is the most of all names.
///
/// It is exact for one token: some text of that width takes as many lines.
/// Two tokens count each at its own worst, one name or not. Left out is a
/// text that ends with an opening bracket or a no-break space, which no
/// name does.
///
/// [`word_wrap`]: crate::text::word_wrap
pub fn lines_at_longest(
    text: &str,
    tokens: &dyn Tokens,
    longest_name: Option<usize>,
    width: usize,
    widths: &CellWidths,
) -> usize {
    let mut parts = Vec::new();
    for part in split_tokens(text) {
        match part {
            Part::Text(t) | Part::Unclosed(t) => parts.push(Filling::Text(t)),
            Part::Token(t) => match filled_cells(t, tokens, longest_name) {
                Some(cells) => parts.push(Filling::Any(cells)),
                None => parts.extend(["{", t, "}"].map(Filling::Text)),
            },
        }
    }
    most_lines(&parts, width, widths)
}

/// How a speech or narration line fits the text box ([`box_fit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoxFit {
    /// Within `max_text`, and on one page of the box.
    Fits,
    /// Wider than `max_text`, in cells ([`longest_width`]).
    Long { cells: usize },
    /// Narrow enough, but more than `box_lines` lines of `box_width`
    /// ([`lines_at_longest`]).
    Lines { lines: usize },
}

/// How `text`, a speech or narration line, fits the text box of `limits`
/// once every token is filled in as its longest (`tokens`, and every name
/// token as `longest_name`), a wide character of `widths` two cells. The
/// width comes first: a text both too wide and on too many lines is
/// [`BoxFit::Long`]. The one rule of an English line ([`check_scene`]) and
/// a language pack's.
pub(crate) fn box_fit(
    text: &str,
    tokens: &dyn Tokens,
    longest_name: Option<usize>,
    limits: &DialogueLimits,
    widths: &CellWidths,
) -> BoxFit {
    let cells = longest_width(text, tokens, longest_name, widths);
    if cells > limits.max_text {
        return BoxFit::Long { cells };
    }
    let lines = lines_at_longest(text, tokens, longest_name, limits.box_width, widths);
    if lines > limits.box_lines {
        BoxFit::Lines { lines }
    } else {
        BoxFit::Fits
    }
}

/// What is wrong with name token `{token}`, if anything: its id must be in
/// the names table, and not one the game fills in itself.
fn name_token_problem(token: &str, tokens: &dyn Tokens, names: Option<&Names>) -> Option<String> {
    let id = name_token(token).map_or("", |t| t.id);
    if let Some(problem) = tokens.reserved_name(id, token) {
        Some(problem)
    } else if !is_name_id(id) || names.is_some_and(|n| n.get(id).is_none()) {
        Some(tokens.unknown_name(id, token))
    } else {
        None
    }
}

/// What is wrong with the `{...}` of `text`, in order: each must be one of
/// the game's `tokens` or a name token with an id in `names` (any valid id
/// without a table), and every `{` must close. The rule for a script and
/// for every language pack's dialogue text.
pub fn token_problems(text: &str, tokens: &dyn Tokens, names: Option<&Names>) -> Vec<String> {
    split_tokens(text)
        .filter_map(|part| match part {
            Part::Token(t) if name_token(t).is_some() => name_token_problem(t, tokens, names),
            Part::Token(t) if tokens.longest(t).is_none() => Some(tokens.unknown(t)),
            Part::Unclosed(_) => Some("\"{\" has no closing \"}\"".to_owned()),
            Part::Text(_) | Part::Token(_) => None,
        })
        .collect()
}

fn slot(side: Side) -> usize {
    match side {
        Side::Left => 0,
        Side::Right => 1,
    }
}

impl<R> Checker<'_, R> {
    fn err(&mut self, line: u32, message: String) {
        self.errors
            .push(ContentError::new(self.file, message).at(line, None));
    }

    /// Reports a line (`speaker` saying `text`) whose id hash an earlier,
    /// different line of the scene has: their ids would depend on their
    /// order. A repeat of the same line is fine (it gets `_2`).
    fn line_id(&mut self, line: u32, speaker: &str, text: &str) {
        let hash = line_hash(speaker, text);
        match self.hashes.get(&hash) {
            None => {
                self.hashes
                    .insert(hash, (line, speaker.to_owned(), text.to_owned()));
            }
            Some((_, s, t)) if s == speaker && t == text => {}
            Some((first, _, t)) => {
                let message = format!(
                    "this line and line {first} (\"{t}\") get the same line id hash \
                     {hash}; reword one of them"
                );
                self.err(line, message);
            }
        }
    }

    /// [`longest_width`] of `text`, with the names of the table.
    fn len(&self, text: &str) -> usize {
        longest_width(text, self.tokens, self.longest_name, self.widths)
    }

    /// Reports a display name from the names table written out in `text`
    /// instead of its token, which a rename would leave behind.
    fn literal_names(&mut self, line: u32, text: &str) {
        let (Some(names), Some(literals)) = (self.names, &self.literals) else {
            return;
        };
        let Some((id, form)) = literals.find_in(text) else {
            return;
        };
        let message = self.tokens.written_name(id, form).unwrap_or_else(|| {
            let name = names.get(id).unwrap_or(form);
            format!(
                "\"{form}\" is written out; write {{n:{id}}} (\"{name}\") so a rename reaches this line"
            )
        });
        self.err(line, message);
    }

    /// Reports every `{...}` in `text` that isn't one of the game's tokens
    /// or a name token with a known id ([`token_problems`]).
    fn tokens(&mut self, line: u32, text: &str) {
        for message in token_problems(text, self.tokens, self.names) {
            self.err(line, message);
        }
    }
}

impl<R> Checker<'_, R> {
    /// Checks `steps`, written at `lines`, applying them to `state`.
    fn steps<'s, D: Directive>(
        &mut self,
        steps: &'s [Step<D>],
        lines: &Lines,
        state: &mut State<'s, D>,
    ) where
        R: SceneRules<D>,
    {
        let mut blocks = lines.blocks.iter();
        for (step, &line) in steps.iter().zip(&lines.steps) {
            match step {
                Step::Choice { options } => {
                    if let Some(parts) = blocks.next() {
                        self.choice(line, options, parts, state);
                    }
                }
                Step::If {
                    character,
                    then,
                    otherwise,
                } => {
                    if let Some(parts) = blocks.next() {
                        if !self.rules.can_speak(character) {
                            self.err(line, format!("unknown character \"{}\"", character.0));
                        }
                        let words = Branch::Character(&character.0);
                        self.branch(line, &words, [then, otherwise], parts, state);
                    }
                }
                Step::IfTest {
                    test,
                    then,
                    otherwise,
                } => {
                    if let Some(parts) = blocks.next() {
                        self.test(line, test);
                        let words = Branch::Test(test);
                        self.branch(line, &words, [then, otherwise], parts, state);
                    }
                }
                _ => self.step(step, line, state),
            }
        }
    }

    /// Checks the test of an `@if <test>` on `line`: its variables are
    /// declared and of the right types, it is true or false, and its
    /// characters can speak.
    fn test<D>(&mut self, line: u32, test: &Test)
    where
        R: SceneRules<D>,
    {
        for error in test.check(self.story) {
            self.err(line, error.to_string());
        }
        self.known_characters::<D>(line, test.characters());
    }

    /// Reports each of `characters`, asked about on `line`, that can't
    /// speak.
    fn known_characters<D>(&mut self, line: u32, characters: Vec<&CharacterId>)
    where
        R: SceneRules<D>,
    {
        for character in characters {
            if !self.rules.can_speak(character) {
                self.err(line, format!("unknown character \"{}\"", character.0));
            }
        }
    }

    /// Checks an `@if` block on `line` (testing what `words` says) and
    /// applies it to `state`: its two parts leave the screen, the caption
    /// and the directives in force the same.
    fn branch<'s, D: Directive>(
        &mut self,
        line: u32,
        words: &Branch<'_>,
        branches: [&'s [Step<D>]; 2],
        parts: &[PartLines],
        state: &mut State<'s, D>,
    ) where
        R: SceneRules<D>,
    {
        let mut after = [state.clone(), state.clone()];
        for ((steps, part), after) in branches.into_iter().zip(parts).zip(&mut after) {
            self.steps(steps, &part.lines, after);
        }
        let [with, without] = after;
        // Reported where the part without them starts, if it is written.
        let at = parts.get(1).map_or(line, |p| p.line);
        let (when, otherwise, both) = words.words();
        if with.screen != without.screen {
            self.err(
                at,
                format!(
                    "{when} {}; {otherwise}, {}; an @if block must leave the same \
                     characters on screen either way",
                    describe(with.screen),
                    describe(without.screen)
                ),
            );
        } else if with.caption != without.caption {
            self.err(
                at,
                format!(
                    "this @if block leaves a different caption {both}; \
                     it must leave the same caption either way"
                ),
            );
        } else if let Some(kind) = with.other_directive(&without) {
            self.err(
                at,
                format!(
                    "this @if block leaves a different @{kind} {both}; \
                     it must leave the same {kind} either way"
                ),
            );
        }
        *state = with;
    }

    /// Checks one step (not a block) on `line` and applies it to `state`.
    fn step<'s, D: Directive>(&mut self, step: &'s Step<D>, line: u32, state: &mut State<'s, D>)
    where
        R: SceneRules<D>,
    {
        if let Some(text) = step.text() {
            self.tokens(line, text);
            self.literal_names(line, text);
            let limits = &self.limits;
            match box_fit(text, self.tokens, self.longest_name, limits, self.widths) {
                BoxFit::Fits => {}
                BoxFit::Long { cells } => {
                    let message =
                        format!("text is {cells} cells; the limit is {}", limits.max_text);
                    self.err(line, message);
                }
                BoxFit::Lines { lines } => {
                    let message = format!(
                        "text takes {lines} lines of {} cells; the box shows {}",
                        limits.box_width, limits.box_lines
                    );
                    self.err(line, message);
                }
            }
        }
        match step {
            Step::Caption { text } => {
                self.tokens(line, text);
                self.literal_names(line, text);
                state.caption = Some(text);
            }
            Step::Place {
                side,
                character,
                expression,
            } => {
                if !self.rules.can_speak(character) {
                    self.err(line, format!("unknown character \"{}\"", character.0));
                }
                if let Some(message) = self.rules.expression_problem(character, expression) {
                    self.err(line, message);
                }
                if state.screen[slot(side.other())] == Some(character) {
                    self.err(
                        line,
                        format!(
                            "\"{}\" is already on the {}; a character can't be on both sides",
                            character.0,
                            side.other().name()
                        ),
                    );
                }
                state.screen[slot(*side)] = Some(character);
            }
            Step::Clear { side } => state.screen[slot(*side)] = None,
            Step::Say {
                speaker,
                expression,
                text,
                ..
            } => {
                self.line_id(line, &speaker.0, text);
                if !self.rules.can_speak(speaker) {
                    self.err(line, format!("unknown character \"{}\"", speaker.0));
                } else if !state.screen.contains(&Some(speaker)) {
                    self.err(
                        line,
                        format!(
                            "\"{}\" speaks but is not on screen; place them with @left or @right first",
                            speaker.0
                        ),
                    );
                }
                let problem = expression
                    .as_deref()
                    .and_then(|e| self.rules.expression_problem(speaker, e));
                if let Some(message) = problem {
                    self.err(line, message);
                }
                let len = self.len(text);
                if let Some(message) = self.rules.speech_problem(speaker, len) {
                    self.err(line, message);
                }
            }
            Step::Music(MusicLine::Cue(cue)) => {
                if let Some(message) = self.rules.music_problem(cue) {
                    self.err(line, message);
                }
            }
            Step::Narrate { text, .. } => self.line_id(line, NARRATION_SPEAKER, text),
            Step::Directive(directive) => {
                if let Some(kind) = directive.kind() {
                    state.in_force.insert(kind, directive);
                }
            }
            Step::Set { name, value } => self.set::<D>(line, name, value),
            Step::Choice { .. }
            | Step::If { .. }
            | Step::IfTest { .. }
            | Step::Music(MusicLine::Stop) => {}
        }
    }

    /// Checks `@set <name> = <value>` on `line`: the variable is declared,
    /// the value is of its type, and the characters it asks about can
    /// speak.
    fn set<D>(&mut self, line: u32, name: &VarName, value: &Expr)
    where
        R: SceneRules<D>,
    {
        self.known_characters::<D>(line, value.characters());
        let declared = self.story.kind(name.as_str());
        match (declared, value.kind_in(self.story)) {
            (None, _) => {
                let error = StoryError::Undeclared(name.clone());
                self.err(line, error.to_string());
            }
            (Some(_), Err(errors)) => {
                for error in errors {
                    self.err(line, error.to_string());
                }
            }
            (Some(want), Ok(found)) if want != found => {
                let message = format!("{name} is {}; `{value}` is {}", want.name(), found.name());
                self.err(line, message);
            }
            (Some(_), Ok(_)) => {}
        }
    }

    /// Checks a `@choice` block on `line` and applies it to `state`: every
    /// option must leave the screen as the first one does.
    fn choice<'s, D: Directive>(
        &mut self,
        line: u32,
        options: &'s [ChoiceOption<D>],
        parts: &[PartLines],
        state: &mut State<'s, D>,
    ) where
        R: SceneRules<D>,
    {
        let DialogueLimits {
            min_options: min,
            max_options: max,
            max_option,
            max_reaction_texts,
            ..
        } = self.limits;
        let n = options.len();
        if !(min..=max).contains(&n) {
            let needs = match max - min {
                0 => format!("{min}"),
                1 => format!("{min} or {max}"),
                _ => format!("{min} to {max}"),
            };
            self.err(line, format!("@choice has {n} options; it needs {needs}"));
        }
        let mut first: Option<State<'s, D>> = None;
        for (option, part) in options.iter().zip(parts) {
            let at = part.line;
            self.line_id(at, REPLY_SPEAKER, &option.text);
            self.tokens(at, &option.text);
            self.literal_names(at, &option.text);
            let len = self.len(&option.text);
            if len > max_option {
                self.err(
                    at,
                    format!(
                        "option text is {len} cells; the limit is {max_option}, so it fits the menu"
                    ),
                );
            }
            let texts = texts(&option.steps);
            if texts > max_reaction_texts {
                self.err(
                    at,
                    format!(
                        "reaction has {texts} speech or narration lines; the limit is \
                         {max_reaction_texts}, so the scene rejoins quickly"
                    ),
                );
            }
            let mut after = state.clone();
            self.steps(&option.steps, &part.lines, &mut after);
            let Some(f) = &first else {
                first = Some(after);
                continue;
            };
            if f.screen != after.screen {
                self.err(
                    at,
                    format!(
                        "after this reaction {}; after the first option's {}; every option \
                         must leave the same characters on screen",
                        describe(after.screen),
                        describe(f.screen)
                    ),
                );
            } else if f.caption != after.caption {
                self.err(
                    at,
                    "this reaction leaves a different caption from the first option's; every \
                     option must leave the same caption"
                        .to_owned(),
                );
            } else if let Some(kind) = f.other_directive(&after) {
                self.err(
                    at,
                    format!(
                        "this reaction leaves a different @{kind} from the first option's; \
                         every option must leave the same {kind}"
                    ),
                );
            }
        }
        if let Some(f) = first {
            *state = f;
        }
    }
}

/// What an `@if` block tests, for its errors.
enum Branch<'a> {
    /// Whether this character is there.
    Character(&'a str),
    /// A test.
    Test(&'a Test),
}

impl Branch<'_> {
    /// When its first part plays, when its second does, and both: `with
    /// "scout" here`, `without` and `with "scout" here and without`.
    fn words(&self) -> (String, String, String) {
        match self {
            Branch::Character(c) => (
                format!("with \"{c}\" here"),
                "without".to_owned(),
                format!("with \"{c}\" here and without"),
            ),
            Branch::Test(test) => (
                format!("when \"{test}\" holds"),
                "otherwise".to_owned(),
                format!("when \"{test}\" holds and when not"),
            ),
        }
    }
}

/// Who is on `screen`, in words: `scout is on the left and nobody on the
/// right`.
fn describe(screen: Screen) -> String {
    fn name(c: Option<&CharacterId>) -> &str {
        c.map_or("nobody", |c| c.0.as_str())
    }
    format!(
        "{} is on the left and {} on the right",
        name(screen[0]),
        name(screen[1])
    )
}

/// One error for each scene whose id an earlier scene (in any file)
/// already has.
pub fn check_duplicates<D>(scenes: &[ParsedScene<D>]) -> Vec<ContentError> {
    let mut first: BTreeMap<&str, &ParsedScene<D>> = BTreeMap::new();
    let mut errors = Vec::new();
    for s in scenes {
        if let Some(f) = first.get(s.scene.id.as_str()) {
            errors.push(
                ContentError::new(
                    &s.file,
                    format!(
                        "duplicate scene id \"{}\"; first used at {}:{}",
                        s.scene.id, f.file, f.line
                    ),
                )
                .at(s.line, None),
            );
        } else {
            first.insert(&s.scene.id, s);
        }
    }
    errors
}
