//! Dialogue written back into the text it was read from ([`write_scene`],
//! [`remove_scene`]): only the steps that changed are rewritten, and the
//! author's comments, blank lines, `@delivery` lines and the other scenes
//! stay.

use crate::prelude::*;

use alloc::collections::BTreeMap;
use core::fmt;

use super::parse::REACTION_INDENT;
use super::{
    DialogueFile, Directive, LineId, Lines, PartLines, Scene, Step, if_test, parse_dlg_file,
    print_scene, print_step, undirected, writes_inline,
};
use crate::error::ContentError;

/// Why [`write_scene`] or [`remove_scene`] wrote nothing.
///
/// `#[non_exhaustive]` (ADR-0039 kind 6): a match over it ends with `_`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteError {
    /// The source doesn't parse as a `.dlg` file: its problems.
    Parse(Vec<ContentError>),
    /// The source has no scene with this id.
    NoScene(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Parse(errors) => {
                f.write_str("the source doesn't parse:")?;
                errors.iter().try_for_each(|error| write!(f, "\n  {error}"))
            }
            WriteError::NoScene(id) => write!(f, "the source has no scene \"{id}\""),
        }
    }
}

impl core::error::Error for WriteError {}

/// The dialogue `source` (a `.dlg` file's text, its problems reported
/// under `file`) rewritten to hold `scene`, changing only what differs
/// from the scene with its id in `source` (the first, if two have it):
///
/// - the old steps are lined up with the new ones by their longest common
///   subsequence, compared with their line ids cleared (on a tie the
///   earlier old step is kept). A step that is the same keeps its lines
///   byte for byte; a removed step loses its own lines (its line and the
///   lines continuing it; a block's every line but its comments and blank
///   lines); a new step is written right after the own lines of the step
///   before it (after the line opening its list when it is first). An old
///   and a new step left between the same two kept steps are paired in
///   order, as a changed step, written where the old one was;
/// - a changed `@choice` with as many options, an `@if` on the same
///   character or the same test, is lined up inside: an option's
///   `* tone: text` line is rewritten only if its tone or text changed,
///   and each part's steps as above. `@else` is added before `@endif`
///   when the steps played otherwise appear, and taken out with them when
///   they go. Any other changed block is written whole;
/// - a written speech or narration line names its direction only when it
///   differs from the `@delivery` in force where it stands; a line with no
///   direction under a `@delivery`, or one its ( ) can't hold (a `:` in a
///   speech line's, `):` in a narration line's), is written between a
///   `@delivery` line of its own and one putting the delivery back. A
///   changed line that was continued over several lines is written on
///   one.
///
/// Comment lines, blank lines and the `@delivery` lines between steps are
/// no step's, and stay. New lines end as the file's first line does
/// (`\r\n` too). So `write_scene(file, source, &parsed)` of a scene
/// `source` holds gives `source` back.
///
/// A scene `source` doesn't hold is added at the end, after one blank
/// line, as [`print_scene`] writes it.
///
/// ```
/// use shuyi_assets::dialogue::{NoDirective, parse_dlg, write_scene};
///
/// let source = "# The gate.\n@scene gate\nguard: Halt.\n@end\n";
/// let (scenes, _) = parse_dlg::<NoDirective>("gate.dlg", source);
/// let mut scene = scenes[0].scene.clone();
/// scene.steps.truncate(0);
/// let written = write_scene("gate.dlg", source, &scene).unwrap();
/// assert_eq!(written, "# The gate.\n@scene gate\n@end\n");
/// ```
///
/// # Errors
///
/// [`WriteError::Parse`] if `source` doesn't parse ([`parse_dlg_file`]).
pub fn write_scene<D: Directive>(
    file: &str,
    source: &str,
    scene: &Scene<D>,
) -> Result<String, WriteError> {
    let parsed = parse::<D>(file, source)?;
    let Some(old) = parsed.scenes.iter().find(|p| p.scene.id == scene.id) else {
        return Ok(append_scene(source, scene));
    };
    let start = line_index(old.line);
    let mut writer = Writer::new(source, start);
    let list = OldList {
        open: start,
        steps: &old.scene.steps,
        lines: &old.lines,
    };
    writer.list(&list, &scene.steps, TOP);
    Ok(writer.render(ends_crlf(source)))
}

/// The dialogue `source` (its problems reported under `file`) without the
/// scene `id` (the first, if two have it): its lines from `@scene` to
/// `@end`, the comments inside it with them, and the one blank line after
/// them if there is one. The comments above its `@scene` and every other
/// line stay.
///
/// # Errors
///
/// [`WriteError::Parse`] if `source` doesn't parse ([`parse_dlg_file`]);
/// [`WriteError::NoScene`] if it has no scene `id`.
pub fn remove_scene<D: Directive>(
    file: &str,
    source: &str,
    id: &str,
) -> Result<String, WriteError> {
    let parsed = parse::<D>(file, source)?;
    let scene = parsed
        .scenes
        .iter()
        .find(|p| p.scene.id == id)
        .ok_or_else(|| WriteError::NoScene(id.to_owned()))?;
    let lines: Vec<&str> = source.split('\n').collect();
    let start = line_index(scene.line);
    let end = scene_end(&lines, start);
    // When the blank line is the last element (no line end after it), it
    // is put back below.
    let blank_after = lines
        .get(end + 1)
        .is_some_and(|line| line.trim().is_empty());
    let last = if blank_after { end + 1 } else { end };
    let mut kept: Vec<&str> = lines[..start].to_vec();
    kept.extend(&lines[last + 1..]);
    if last + 1 == lines.len() {
        // The scene ended the file with no line end: the line before it
        // keeps its own.
        kept.push("");
    }
    Ok(kept.join("\n"))
}

/// `source` parsed, or its problems.
fn parse<D: Directive>(file: &str, source: &str) -> Result<DialogueFile<D>, WriteError> {
    let (parsed, errors) = parse_dlg_file::<D>(file, source);
    if errors.is_empty() {
        Ok(parsed)
    } else {
        Err(WriteError::Parse(errors))
    }
}

/// `source` with `scene` added at its end, after one blank line.
fn append_scene<D: Directive>(source: &str, scene: &Scene<D>) -> String {
    let crlf = ends_crlf(source);
    let eol = if crlf { "\r\n" } else { "\n" };
    let printed = print_scene(scene);
    let printed = if crlf {
        printed.replace('\n', eol)
    } else {
        printed
    };
    if source.is_empty() {
        return printed;
    }
    let mut out = source.to_owned();
    if !out.ends_with('\n') {
        out.push_str(eol);
    }
    let last = out[..out.len() - 1].rsplit('\n').next().unwrap_or("");
    if !last.trim().is_empty() {
        out.push_str(eol);
    }
    out.push_str(&printed);
    out
}

/// Whether `source`'s first line ends with `\r\n`.
fn ends_crlf(source: &str) -> bool {
    source
        .split_once('\n')
        .is_some_and(|(first, _)| first.ends_with('\r'))
}

/// The 0-based index of the 1-based line `n`.
fn line_index(n: u32) -> usize {
    usize::try_from(n).map_or(0, |n| n.saturating_sub(1))
}

/// A line's indent and its text without it and without its line end, as
/// the parser reads it.
fn split_indent(raw: &str) -> (usize, &str) {
    let line = raw.trim_end();
    let body = line.trim_start_matches(' ');
    (line.len() - body.len(), body)
}

/// Whether the line `raw` is blank or a `#` comment: no step's.
fn is_note(raw: &str) -> bool {
    let (_, body) = split_indent(raw);
    body.is_empty() || body.starts_with('#')
}

/// The first word of a line's text (`@endif` of `@endif`).
fn first_word(body: &str) -> &str {
    body.split(' ').next().unwrap_or("")
}

/// The index of the `@end` of the scene whose `@scene` is line `start`.
fn scene_end(lines: &[&str], start: usize) -> usize {
    // Its `@scene` line is no `@end`.
    (start..lines.len())
        .find(|&i| first_word(split_indent(lines[i]).1) == "@end")
        .unwrap_or(start)
}

/// The `@delivery` in force after each line from the `@scene` on line
/// `start`, by line index, as the parser keeps it: `@delivery` sets it, a
/// block's parts each start from the one in force where it opened, and the
/// block puts that one back when it closes. Every `@` line of a source that
/// parses is a directive: one can't be indented as a continuation. Each
/// delivery is a part of its `@delivery` line, never a copy.
fn deliveries<'a>(lines: &[&'a str], start: usize) -> Vec<Option<&'a str>> {
    let mut after = vec![None; lines.len()];
    let mut current: Option<&str> = None;
    // The blocks open, innermost last: whether each is a `@choice`, and the
    // delivery in force where it opened.
    let mut blocks: Vec<(bool, Option<&str>)> = Vec::new();
    for (i, raw) in lines.iter().enumerate().skip(start) {
        let (indent, body) = split_indent(raw);
        let note = body.is_empty() || body.starts_with('#');
        if !note && indent == 0 {
            // In a `@choice`, an option or `@endchoice`: the reply before it
            // is over.
            if let Some((_, outer)) = blocks.iter().rev().find(|(choice, _)| *choice) {
                current = *outer;
            }
        }
        match first_word(body) {
            "@delivery" => {
                let args = body["@delivery".len()..].trim();
                current = (args != "clear").then_some(args);
            }
            "@choice" => blocks.push((true, current)),
            "@if" => blocks.push((false, current)),
            "@else" => {
                if let Some((_, outer)) = blocks.last() {
                    current = *outer;
                }
            }
            "@endchoice" | "@endif" => {
                if let Some((_, outer)) = blocks.pop() {
                    current = outer;
                }
            }
            _ => {}
        }
        after[i] = current;
    }
    after
}

/// Where a list of steps stands: the indent of its lines, and whether it
/// is in a `@choice` (a reply's reaction, or an `@if` block in one).
#[derive(Clone, Copy)]
struct Place {
    indent: &'static str,
    in_choice: bool,
}

/// A scene's own steps, or an `@if` block's in one.
const TOP: Place = Place {
    indent: "",
    in_choice: false,
};

/// A reply's reaction, or an `@if` block's steps in one.
const REACTION: Place = Place {
    indent: "  ",
    in_choice: true,
};

/// A list of steps as `source` has it.
struct OldList<'a, D> {
    /// The index of the line opening it: the `@scene`, the option, the
    /// `@if` or the `@else`.
    open: usize,
    /// Its steps.
    steps: &'a [Step<D>],
    /// Where they are.
    lines: &'a Lines,
}

/// Where one step of the source is.
struct Span {
    /// The index of its first line.
    start: usize,
    /// The index of its last own line: its last continuation line, or a
    /// block's `@endchoice` or `@endif`.
    last: usize,
    /// Whether it is a block.
    block: bool,
}

/// How the old steps of a list become the new ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    /// The old step stays as it is.
    Keep(usize),
    /// The old step becomes the new one.
    Change(usize, usize),
    /// The old step goes.
    Remove(usize),
    /// The new step is added.
    Add(usize),
}

/// Most cells of the table [`common_pairs`] fills: lists that would need
/// more (two of about 2,000 steps that differ at the start) are lined up
/// item by item ([`same_places`]), in bounded memory.
const MOST_CELLS: usize = 1 << 22;

/// The ops that make `new` of `old`: their longest common subsequence
/// kept (on a tie, the earlier old item), and the items between two kept
/// ones paired in order. The common start is kept first, so lists that
/// are the same fill no table.
fn align<T: PartialEq>(old: &[T], new: &[T]) -> Vec<Op> {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let (old_rest, new_rest) = (&old[start..], &new[start..]);
    let cells = (old_rest.len() + 1).saturating_mul(new_rest.len() + 1);
    let rest = if cells <= MOST_CELLS {
        common_pairs(old_rest, new_rest)
    } else {
        same_places(old_rest, new_rest)
    };
    let kept = (0..start)
        .map(|k| (k, k))
        .chain(rest.into_iter().map(|(i, j)| (start + i, start + j)));
    let (n, m) = (old.len(), new.len());
    let mut ops = Vec::new();
    let (mut from_old, mut from_new) = (0, 0);
    for (i, j) in kept.chain([(n, m)]) {
        let paired = (i - from_old).min(j - from_new);
        ops.extend((0..paired).map(|k| Op::Change(from_old + k, from_new + k)));
        ops.extend((from_old + paired..i).map(Op::Remove));
        ops.extend((from_new + paired..j).map(Op::Add));
        if i < n {
            ops.push(Op::Keep(i));
        }
        from_old = i + 1;
        from_new = j + 1;
    }
    ops
}

/// The pairs of indices of `old` and `new` their longest common
/// subsequence keeps, the earlier old item on a tie.
fn common_pairs<T: PartialEq>(old: &[T], new: &[T]) -> Vec<(usize, usize)> {
    let (n, m) = (old.len(), new.len());
    let width = m + 1;
    // `common[i * width + j]`: the longest common subsequence of `old[i..]`
    // and `new[j..]`.
    let mut common = vec![0_u32; (n + 1) * width];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            common[i * width + j] = if old[i] == new[j] {
                common[(i + 1) * width + j + 1] + 1
            } else {
                common[(i + 1) * width + j].max(common[i * width + j + 1])
            };
        }
    }
    let mut kept = Vec::new();
    let (mut i, mut j) = (0, 0);
    // Each turn moves on in `old`, in `new` or in both: at most one turn
    // an item.
    for _ in old.iter().chain(new) {
        if i == n || j == m {
            break;
        }
        let here = i * width + j;
        if old[i] == new[j] {
            kept.push((i, j));
            i += 1;
            j += 1;
        } else if common[here] > common[here + 1] {
            // Here is the larger of below and right: skipping `new[j]`
            // would lose a kept pair, so `old[i]` goes.
            i += 1;
        } else {
            j += 1;
        }
    }
    kept
}

/// The pairs of indices of `old` and `new` that are alike at the same
/// place: from their common end, and from their start up to it.
fn same_places<T: PartialEq>(old: &[T], new: &[T]) -> Vec<(usize, usize)> {
    let end = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (skip_old, skip_new) = (old.len() - end, new.len() - end);
    let alike = (0..skip_old.min(skip_new)).filter(|&k| old[k] == new[k]);
    alike
        .map(|k| (k, k))
        .chain((0..end).map(|k| (skip_old + k, skip_new + k)))
        .collect()
}

/// `step` with its line ids cleared, to compare.
fn bare<D: Clone>(step: &Step<D>) -> Step<D> {
    let mut step = step.clone();
    clear_ids(&mut step);
    step
}

/// Clears the line ids of `step` and every step in it.
fn clear_ids<D>(step: &mut Step<D>) {
    match step {
        Step::Say { line, .. } | Step::Narrate { line, .. } => *line = LineId::default(),
        Step::Choice { options } => {
            for option in options {
                option.line = LineId::default();
                option.steps.iter_mut().for_each(clear_ids);
            }
        }
        Step::If {
            then, otherwise, ..
        }
        | Step::IfTest {
            then, otherwise, ..
        } => then.iter_mut().chain(otherwise).for_each(clear_ids),
        _ => {}
    }
}

/// Whether `step` is a block, with parts.
fn is_block<D>(step: &Step<D>) -> bool {
    matches!(
        step,
        Step::Choice { .. } | Step::If { .. } | Step::IfTest { .. }
    )
}

/// The lines `step` is written as at `indent`, where the `@delivery` in
/// force is `delivery`.
fn written<D: Directive>(step: &Step<D>, indent: &str, delivery: Option<&str>) -> Vec<String> {
    let mut out = String::new();
    write_step(&mut out, step, indent, delivery);
    out.split_terminator('\n').map(str::to_owned).collect()
}

/// Appends `step`'s lines to `out` at `indent`, where the `@delivery` in
/// force is `delivery`: a line names its direction only when it differs
/// from it. A line with none under it, or one its ( ) can't hold (a `:`
/// in a speech line's, `):` in a narration line's), is written between a
/// `@delivery` line of its own and one putting `delivery` back.
fn write_step<D: Directive>(
    out: &mut String,
    step: &Step<D>,
    indent: &str,
    delivery: Option<&str>,
) {
    match step {
        Step::Say { direction, .. } | Step::Narrate { direction, .. } => {
            let own = direction.as_deref();
            match own {
                _ if own == delivery => print_step(out, &undirected(step), indent),
                Some(own) if writes_inline(step, own) => print_step(out, step, indent),
                // No direction under a delivery, or one the line's ( )
                // can't hold: the delivery of this line alone.
                _ => {
                    for part in [indent, "@delivery ", own.unwrap_or("clear"), "\n"] {
                        out.push_str(part);
                    }
                    print_step(out, &undirected(step), indent);
                    for part in [indent, "@delivery ", delivery.unwrap_or("clear"), "\n"] {
                        out.push_str(part);
                    }
                }
            }
        }
        Step::Choice { options } => {
            for part in [indent, "@choice\n"] {
                out.push_str(part);
            }
            for option in options {
                for part in [indent, "* ", &option.tone, ": ", &option.text, "\n"] {
                    out.push_str(part);
                }
                for step in &option.steps {
                    write_step(out, step, REACTION.indent, delivery);
                }
            }
            for part in [indent, "@endchoice\n"] {
                out.push_str(part);
            }
        }
        Step::If {
            character,
            then,
            otherwise,
        } => write_if(out, &character.0, [then, otherwise], indent, delivery),
        Step::IfTest {
            test,
            then,
            otherwise,
        } => write_if(out, &if_test(test), [then, otherwise], indent, delivery),
        _ => print_step(out, step, indent),
    }
}

/// Appends an `@if <test>` block's lines to `out` at `indent`, its two
/// parts `[then, otherwise]`, where the `@delivery` in force is
/// `delivery`.
fn write_if<D: Directive>(
    out: &mut String,
    test: &str,
    [then, otherwise]: [&[Step<D>]; 2],
    indent: &str,
    delivery: Option<&str>,
) {
    for part in [indent, "@if ", test, "\n"] {
        out.push_str(part);
    }
    for step in then {
        write_step(out, step, indent, delivery);
    }
    if !otherwise.is_empty() {
        for part in [indent, "@else\n"] {
            out.push_str(part);
        }
    }
    for step in otherwise {
        write_step(out, step, indent, delivery);
    }
    for part in [indent, "@endif\n"] {
        out.push_str(part);
    }
}

/// The edits of one scene of a source, made as its old steps are lined up
/// with the new ones, then rendered.
struct Writer<'a> {
    /// The source's lines, each without its `\n` (a `\r` before it stays).
    lines: Vec<&'a str>,
    /// The `@delivery` in force after each line of the scene.
    after: Vec<Option<&'a str>>,
    /// The lines taken out.
    dropped: Vec<bool>,
    /// The lines written in place of a line.
    replaced: BTreeMap<usize, Vec<String>>,
    /// The lines written before a line.
    before: BTreeMap<usize, Vec<String>>,
    /// The lines written after a line.
    inserted: BTreeMap<usize, Vec<String>>,
}

impl<'a> Writer<'a> {
    /// The writer of the scene of `source` whose `@scene` is the line
    /// `start`.
    fn new(source: &'a str, start: usize) -> Self {
        let lines: Vec<&str> = source.split('\n').collect();
        let after = deliveries(&lines, start);
        Self {
            dropped: vec![false; lines.len()],
            lines,
            after,
            replaced: BTreeMap::new(),
            before: BTreeMap::new(),
            inserted: BTreeMap::new(),
        }
    }

    /// The source with the edits made, each new line ending in `\r\n` if
    /// `crlf`.
    fn render(self, crlf: bool) -> String {
        let eol = if crlf { "\r" } else { "" };
        let new = |line: &String| format!("{line}{eol}");
        let mut out: Vec<String> = Vec::new();
        for (i, raw) in self.lines.iter().enumerate() {
            out.extend(self.before.get(&i).into_iter().flatten().map(new));
            match self.replaced.get(&i) {
                Some(lines) => out.extend(lines.iter().map(new)),
                None if !self.dropped[i] => out.push((*raw).to_owned()),
                None => {}
            }
            out.extend(self.inserted.get(&i).into_iter().flatten().map(new));
        }
        out.join("\n")
    }

    /// The `@delivery` in force where the line `i` starts.
    fn delivery_at(&self, i: usize) -> Option<&'a str> {
        i.checked_sub(1).and_then(|before| self.after[before])
    }

    /// Whether the line `i` is blank or a comment.
    fn note(&self, i: usize) -> bool {
        is_note(self.lines[i])
    }

    /// Takes out the own lines of the lines `from..=to`: all but the blank
    /// and comment lines.
    fn drop_own(&mut self, from: usize, to: usize) {
        for i in from..=to {
            if !self.note(i) {
                self.dropped[i] = true;
            }
        }
    }

    /// Where the step `step`, starting on line `start` of a list at
    /// `place`, is.
    fn span<D>(&self, step: &Step<D>, start: usize, place: Place) -> Span {
        let last = match step {
            // Its `@choice` line is no `@endchoice`.
            Step::Choice { .. } => (start..self.lines.len())
                .find(|&i| first_word(split_indent(self.lines[i]).1) == "@endchoice")
                .unwrap_or(start),
            Step::If { .. } | Step::IfTest { .. } => self.endif(start),
            Step::Say { .. } | Step::Narrate { .. } => self.continued(start, place),
            _ => start,
        };
        Span {
            start,
            last,
            block: is_block(step),
        }
    }

    /// The `@endif` closing the `@if` on line `start`.
    fn endif(&self, start: usize) -> usize {
        let mut depth = 0_usize;
        for (i, raw) in self.lines.iter().enumerate().skip(start) {
            match first_word(split_indent(raw).1) {
                "@if" => depth += 1,
                "@endif" => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
        start
    }

    /// The last line continuing the speech or narration on line `start`
    /// of a list at `place` (`start` itself if none does): the indented
    /// lines after it, comment and blank lines between them.
    fn continued(&self, start: usize, place: Place) -> usize {
        let indent = if place.in_choice { REACTION_INDENT } else { 0 };
        let mut last = start;
        for (i, raw) in self.lines.iter().enumerate().skip(start + 1) {
            let (own, body) = split_indent(raw);
            if body.is_empty() || body.starts_with('#') {
                continue;
            }
            if own <= indent {
                break;
            }
            last = i;
        }
        last
    }

    /// Lines up the steps of `old` with `new`, a list at `place`.
    fn list<D: Directive>(&mut self, old: &OldList<'_, D>, new: &[Step<D>], place: Place) {
        let mut blocks = old.lines.blocks.iter();
        let olds: Vec<(Span, Option<&[PartLines]>)> = old
            .steps
            .iter()
            .zip(&old.lines.steps)
            .map(|(step, &n)| {
                let parts = if is_block(step) {
                    blocks.next().map(Vec::as_slice)
                } else {
                    None
                };
                (self.span(step, line_index(n), place), parts)
            })
            .collect();
        let old_bare: Vec<Step<D>> = old.steps.iter().take(olds.len()).map(bare).collect();
        let new_bare: Vec<Step<D>> = new.iter().map(bare).collect();
        let mut anchor = old.open;
        for op in align(&old_bare, &new_bare) {
            match op {
                Op::Keep(i) => anchor = olds[i].0.last,
                Op::Change(i, j) => {
                    let (span, parts) = &olds[i];
                    self.change(&old.steps[i], span, *parts, &new[j], place);
                    anchor = span.last;
                }
                Op::Remove(i) => {
                    let span = &olds[i].0;
                    self.drop_own(span.start, span.last);
                }
                Op::Add(j) => {
                    let lines = written(&new[j], place.indent, self.after[anchor]);
                    self.inserted.entry(anchor).or_default().extend(lines);
                }
            }
        }
    }

    /// Makes the step `old` at `span`, its parts `parts`, the step `new`.
    fn change<D: Directive>(
        &mut self,
        old: &Step<D>,
        span: &Span,
        parts: Option<&[PartLines]>,
        new: &Step<D>,
        place: Place,
    ) {
        match (old, new, parts) {
            (Step::Choice { options: was }, Step::Choice { options: now }, Some(parts))
                if was.len() == now.len() && parts.len() == was.len() =>
            {
                for ((was, now), part) in was.iter().zip(now).zip(parts) {
                    let line = line_index(part.line);
                    if was.tone != now.tone || was.text != now.text {
                        let option = format!("* {}: {}", now.tone, now.text);
                        self.replaced.insert(line, vec![option]);
                    }
                    let list = OldList {
                        open: line,
                        steps: &was.steps,
                        lines: &part.lines,
                    };
                    self.list(&list, &now.steps, REACTION);
                }
            }
            (
                Step::If {
                    character: a,
                    then: was_then,
                    otherwise: was_else,
                },
                Step::If {
                    character: b,
                    then: now_then,
                    otherwise: now_else,
                },
                Some([then, otherwise]),
            ) if a == b => {
                let parts = [then, otherwise];
                self.if_block(
                    span,
                    parts,
                    [was_then, was_else],
                    [now_then, now_else],
                    place,
                );
            }
            (
                Step::IfTest {
                    test: a,
                    then: was_then,
                    otherwise: was_else,
                },
                Step::IfTest {
                    test: b,
                    then: now_then,
                    otherwise: now_else,
                },
                Some([then, otherwise]),
            ) if a == b => {
                let parts = [then, otherwise];
                self.if_block(
                    span,
                    parts,
                    [was_then, was_else],
                    [now_then, now_else],
                    place,
                );
            }
            _ => self.fresh(span, new, place),
        }
    }

    /// Lines up the two parts of the `@if` block at `span` (`parts`, its
    /// steps `was`) with `now`.
    fn if_block<D: Directive>(
        &mut self,
        span: &Span,
        [then, otherwise]: [&PartLines; 2],
        [was_then, was_else]: [&Vec<Step<D>>; 2],
        [now_then, now_else]: [&Vec<Step<D>>; 2],
        place: Place,
    ) {
        let if_line = line_index(then.line);
        let list = OldList {
            open: if_line,
            steps: was_then,
            lines: &then.lines,
        };
        self.list(&list, now_then, place);
        // Without an `@else`, the parser gives its part the `@if`'s line.
        let has_else = otherwise.line != then.line;
        match (has_else, now_else.is_empty()) {
            (true, false) => {
                let list = OldList {
                    open: line_index(otherwise.line),
                    steps: was_else,
                    lines: &otherwise.lines,
                };
                self.list(&list, now_else, place);
            }
            (true, true) if !was_else.is_empty() => {
                let else_line = line_index(otherwise.line);
                self.drop_own(else_line, span.last.saturating_sub(1));
            }
            (false, false) => {
                // The `@else` starts from the delivery in force at the `@if`.
                let delivery = self.after[if_line];
                let mut lines = vec![format!("{}@else", place.indent)];
                for step in now_else {
                    lines.extend(written(step, place.indent, delivery));
                }
                self.before.entry(span.last).or_default().extend(lines);
            }
            _ => {}
        }
    }

    /// Writes `new` whole in place of the step at `span`: in place of its
    /// first line, or of a block's last, after the comment lines it held.
    fn fresh<D: Directive>(&mut self, span: &Span, new: &Step<D>, place: Place) {
        let delivery = self.delivery_at(span.start);
        let lines = written(new, place.indent, delivery);
        self.drop_own(span.start, span.last);
        let at = if span.block { span.last } else { span.start };
        self.replaced.insert(at, lines);
    }
}

#[cfg(test)]
mod tests;
