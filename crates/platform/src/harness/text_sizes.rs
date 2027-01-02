//! Whether each screen of a game fits each text size the game offers
//! ([`check_text_sizes`]).

use core::fmt;

use shuyi_assets::lang::{Lang, LangCode, TextPart};
use shuyi_assets::message::Message;
use shuyi_core::text::{Part, split_tokens};
use shuyi_ui::ctx::IdleMotion;
use shuyi_ui::frame::{Aspect, ConsoleSpec, GlyphBuffer, Rect};
use shuyi_ui::settings::TextSpeed;
use shuyi_ui::{Game, GameData};

use super::Harness;
use crate::alloc_prelude::*;

/// A screen for a check to look at, and how to get to it from the start of
/// the game.
///
/// Kind 2 of ADR-0039: build it with [`ScreenStop::new`].
#[non_exhaustive]
pub struct ScreenStop<G: GameData> {
    /// The screen's name ([`Screen::name`](shuyi_ui::Screen::name)).
    pub screen: &'static str,
    /// The script that opens it from the start.
    pub reach: fn(&mut Harness<G>),
    /// The cells not to read on a console of the size given, which changes
    /// with the text size: a map whose names may leave the frame, say.
    pub skip: fn(ConsoleSpec) -> Vec<Rect>,
}

impl<G: GameData> ScreenStop<G> {
    /// The screen named `screen`, opened by `reach`, every cell of it read.
    pub fn new(screen: &'static str, reach: fn(&mut Harness<G>)) -> Self {
        Self {
            screen,
            reach,
            skip: |_| Vec::new(),
        }
    }

    /// The same stop, the text that starts in the cells `skip` gives for a
    /// console not read.
    #[must_use]
    pub fn with_skip(self, skip: fn(ConsoleSpec) -> Vec<Rect>) -> Self {
        Self { skip, ..self }
    }
}

impl<G: GameData> fmt::Debug for ScreenStop<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut shown = f.debug_struct("ScreenStop");
        shown.field("screen", &self.screen).finish_non_exhaustive()
    }
}

/// What [`check_text_sizes`] found.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextSizeProblem {
    /// A stop's script ended on another screen, so the stop's own wasn't
    /// looked at.
    Missed {
        /// The stop's screen.
        screen: &'static str,
        /// The text size, by its label's text key
        /// ([`TextSize::label`](shuyi_ui::frame::console::TextSize::label)).
        size: &'static str,
        /// The console it was looked at on, in columns and rows, for a
        /// game whose console grows ([`GameData::aspect`]).
        console: Option<(u16, u16)>,
        /// The screen on top instead; empty when none is open.
        shown: &'static str,
    },
    /// Text the frame doesn't show whole: cut to its cells, or drawn past
    /// an edge.
    Lost {
        /// The stop's screen.
        screen: &'static str,
        /// The text size, by its label's text key.
        size: &'static str,
        /// The console it was looked at on, in columns and rows of the
        /// game's own cells (before the text size), for a game whose
        /// console grows ([`GameData::aspect`]).
        console: Option<(u16, u16)>,
        /// The column the text starts in, past the frame's edge too.
        x: i32,
        /// The row it is on, past the frame's edge too.
        y: i32,
        /// The whole text.
        text: String,
        /// The text key it is from, when exactly one gives it.
        key: Option<String>,
    },
}

impl fmt::Display for TextSizeProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Missed {
            screen,
            size,
            console,
            ..
        }
        | Self::Lost {
            screen,
            size,
            console,
            ..
        }) = self;
        write!(f, "{screen} at {size}")?;
        if let Some((cols, rows)) = console {
            write!(f, " on {cols} × {rows} cells")?;
        }
        match self {
            Self::Missed { shown, .. } => {
                let shown = if shown.is_empty() { "no screen" } else { shown };
                write!(f, ": its script ended on {shown}")
            }
            Self::Lost {
                x, y, text, key, ..
            } => {
                write!(f, ": no room for {text:?} at column {x}, row {y}")?;
                match key {
                    Some(key) => write!(f, " (text key {key})"),
                    None => Ok(()),
                }
            }
        }
    }
}

/// Looks at the screen of each of `stops` at each text size the game
/// offers ([`Ctx::text_sizes`](shuyi_ui::Ctx::text_sizes)), and gives the
/// text with no room there: cut to its cells, or drawn past an edge
/// ([`GlyphBuffer::lost_text`]; of a text run,
/// [`TextRun::cut`](shuyi_ui::frame::TextRun::cut)). A stop whose script
/// ends on another screen is a problem too. In the order of `stops`, each
/// at every size.
///
/// A game whose console grows ([`GameData::aspect`]) is looked at on its
/// smallest console, its widest, its tallest and its largest at each size,
/// and a problem names the one it is on. The script runs on that console
/// too, whatever the display.
///
/// Each look is at a game fresh from `start`, in the size from its first
/// frame on, with text boxes showing their text at once
/// ([`TextSpeed::Instant`]) and no idle motion. It reads the last frame the
/// stop's script leaves, the screens that show under the top one too.
///
/// ```
/// use shuyi_platform::harness::{Harness, ScreenStop, check_text_sizes};
/// use shuyi_ui::toy;
///
/// let stops = [
///     ScreenStop::new("home", |_| {}),
///     ScreenStop::new("menu", |h| {
///         h.keys("f");
///     }),
/// ];
/// let problems = check_text_sizes(|| Harness::new(toy::game()), &stops);
/// let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
/// assert!(problems.is_empty(), "{}", problems.join("\n"));
/// ```
pub fn check_text_sizes<G: GameData>(
    start: impl Fn() -> Harness<G>,
    stops: &[ScreenStop<G>],
) -> Vec<TextSizeProblem> {
    let mut problems = Vec::new();
    for stop in stops {
        let mut first = start();
        let sizes = first.ctx().text_sizes();
        let consoles = consoles(first.game_mut());
        for (picked, size) in (0u8..).zip(&sizes) {
            for &console in &consoles {
                look(start(), stop, (picked, size.label), console, &mut problems);
            }
        }
    }
    problems
}

/// The smallest, the widest, the tallest and the largest console of `game`,
/// each once, in columns and rows of its own cells: one that never grows
/// has its own alone.
fn consoles<G: GameData>(game: &mut Game<G>) -> Vec<(u16, u16)> {
    let most = u16::MAX;
    let mut consoles = Vec::new();
    for (cols, rows) in [(0, 0), (most, 0), (0, most), (most, most)] {
        // Held to the game's bounds.
        game.set_frame_cells(cols, rows);
        let held = game.frame_cells();
        if !consoles.contains(&held) {
            consoles.push(held);
        }
    }
    consoles
}

/// Looks at `stop` in the fresh game `h`, at the text size `picked` of its
/// list, named `size`, on a console of `cols × rows` of its own cells.
fn look<G: GameData>(
    mut h: Harness<G>,
    stop: &ScreenStop<G>,
    (picked, size): (u8, &'static str),
    (cols, rows): (u16, u16),
    problems: &mut Vec<TextSizeProblem>,
) {
    let ctx = h.ctx_mut();
    ctx.idle_motion = IdleMotion::Off;
    ctx.preview_settings(|s| {
        s.text_size = picked;
        s.text_speed = TextSpeed::Instant;
    });
    // The console is the size's before the script opens a screen, and
    // stays so while it runs.
    h.app.hold_cells();
    let game = h.game_mut();
    game.set_frame_cells(cols, rows);
    game.redraw();
    let grows = game.ctx().game.aspect() != Aspect::Keep;
    let console = grows.then_some((cols, rows));
    (stop.reach)(&mut h);
    let screen = stop.screen;
    let shown = h.top_screen();
    if shown != screen {
        problems.push(TextSizeProblem::Missed {
            screen,
            size,
            console,
            shown,
        });
        return;
    }
    let game = h.game_mut();
    game.watch_lost_text(true);
    game.redraw();
    let (buffer, ctx) = (game.buffer(), game.ctx());
    let skip = (stop.skip)(buffer.spec());
    for (x, y, text) in lost(buffer) {
        if skip.iter().any(|cells| cells.contains(x, y)) {
            continue;
        }
        problems.push(TextSizeProblem::Lost {
            screen,
            size,
            console,
            x,
            y,
            key: key_of(ctx.game.lang(), ctx.effective_lang(), &text),
            text,
        });
    }
}

/// The text `buffer` has no room for, and the cell each starts in: what it
/// noted, then its cut text runs that say something.
fn lost(buffer: &GlyphBuffer) -> Vec<(i32, i32, String)> {
    let spec = buffer.spec();
    let (w, h) = (i32::from(spec.cell_w).max(1), i32::from(spec.cell_h).max(1));
    let noted = buffer.lost_text().iter();
    let noted = noted.map(|lost| (lost.x, lost.y, lost.text.clone()));
    let runs = buffer.texts().iter();
    let runs = runs.filter(|run| run.cut && run.text.chars().any(char::is_alphanumeric));
    let runs = runs.map(|run| {
        let (x, y) = (run.rect.x.div_euclid(w), run.rect.y.div_euclid(h));
        (x, y, run.text.clone())
    });
    noted.chain(runs).collect()
}

/// The key of the one text of `lang` that gives `text` in the language
/// `shown` (or in the source, which stands in for a text a pack lacks);
/// `None` when no key does, or more than one. The spaces a painter puts
/// round a text don't count.
fn key_of(lang: &Lang, shown: &LangCode, text: &str) -> Option<String> {
    let text = text.trim();
    let mut found: Option<(TextPart, &str)> = None;
    for (at, message) in lang.texts() {
        let keyed = matches!(
            at.part,
            TextPart::Screen | TextPart::Data | TextPart::Dialogue
        );
        let here = at.lang.is_none_or(|code| code == shown);
        if !(keyed && here && gives(message, text)) {
            continue;
        }
        let this = (at.part, at.key);
        if found.is_some_and(|other| other != this) {
            return None;
        }
        found = Some(this);
    }
    found.map(|(_, key)| key.to_owned())
}

/// Whether the message `message` can show `text`, whatever its
/// placeholders stand for. One with no words of its own gives no text in
/// particular.
fn gives(message: &str, text: &str) -> bool {
    match Message::parse(message) {
        Ok(parsed) => parsed.forms().iter().any(|form| fits(form, text)),
        Err(_) => fits(message, text),
    }
}

/// Whether `text` is `form` with some text in place of each `{name}`.
fn fits(form: &str, text: &str) -> bool {
    let parts: Vec<Part<'_>> = split_tokens(form.trim()).collect();
    let words = |part: &Part<'_>| match part {
        Part::Text(own) | Part::Unclosed(own) => own.chars().any(char::is_alphanumeric),
        Part::Token(_) => false,
    };
    if !parts.iter().any(words) {
        return false;
    }
    let mut rest = text;
    // Whether a placeholder stands before `rest`, so some of it may go.
    let mut open = false;
    for (i, part) in parts.iter().enumerate() {
        let (Part::Text(own) | Part::Unclosed(own)) = *part else {
            open = true;
            continue;
        };
        let after = if open && i + 1 == parts.len() {
            rest.strip_suffix(own).map(|_| "")
        } else if open {
            rest.split_once(own).map(|(_, after)| after)
        } else {
            rest.strip_prefix(own)
        };
        let Some(after) = after else {
            return false;
        };
        rest = after;
        open = false;
    }
    open || rest.is_empty()
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeMap;

    use super::*;

    fn lang(texts: &[(&str, &str)]) -> Lang {
        let texts = texts.iter().map(|&(k, v)| (k.to_owned(), v.to_owned()));
        Lang::new(texts.collect(), BTreeMap::new())
    }

    fn key(texts: &[(&str, &str)], text: &str) -> Option<String> {
        key_of(&lang(texts), &LangCode::default(), text)
    }

    #[test]
    fn the_key_is_the_one_whose_text_it_is() {
        let texts = [
            ("a", "Options"),
            ("b", "Back"),
            ("c", "Leave"),
            ("d", "Leave"),
        ];
        assert_eq!(key(&texts, "Options").as_deref(), Some("a"));
        // As a bar prints it.
        assert_eq!(key(&texts, " Back ").as_deref(), Some("b"));
        assert_eq!(key(&texts, "Option"), None);
        assert_eq!(key(&texts, "Leave"), None, "two keys give it");
    }

    #[test]
    fn a_messages_placeholders_stand_for_any_text() {
        let texts = [
            ("greeting", "Hello, {name}"),
            ("help", "{Confirm} opens · {Cancel} quits"),
            ("only", "{Confirm}"),
            ("days", "{n, plural, one {# day} other {# days}} left"),
        ];
        for (text, expected) in [
            ("Hello, Mei", Some("greeting")),
            ("f opens · d quits", Some("help")),
            ("f opens · d quits it", None),
            ("so f opens", None),
            ("1 day left", Some("days")),
            ("12 days left", Some("days")),
            ("f", None),
        ] {
            assert_eq!(key(&texts, text).as_deref(), expected, "{text}");
        }
    }

    #[test]
    fn a_placeholder_in_the_middle_takes_up_to_the_last_words() {
        assert!(fits("from {a} to {b} now", "from here to there now"));
        assert!(fits("{a} now", "now now"));
        assert!(!fits("from {a} to {b} now", "from here to there"));
        assert!(!fits("from {a} now", "from now"));
        assert!(!fits("now", "now now"));
        // The last words are the last of the text, not their first place.
        assert!(fits("{a} now", "here now now"));
    }

    /// A pack's text counts in its own language, the source's in each.
    #[test]
    fn a_text_of_another_language_gives_no_key() {
        let pack = r#"(
            info: (name: "Français", made_by: Machine),
            ui: { "b": (key: "b", source: "Back", text: "Retour") }, data: {}, lines: {},
        )"#;
        let pack = ron::from_str(pack).unwrap();
        let fr = LangCode::new("fr").unwrap();
        let ui = [("b".to_owned(), "Back".to_owned())];
        let lang = Lang::new(ui.into(), [(fr.clone(), pack)].into());
        let key = |shown: &LangCode, text| key_of(&lang, shown, text);
        assert_eq!(key(&fr, "Retour").as_deref(), Some("b"));
        assert_eq!(key(&LangCode::default(), "Retour"), None);
        assert_eq!(key(&fr, "Back").as_deref(), Some("b"), "the source's");
    }

    #[test]
    fn a_stop_is_shown_by_its_screen() {
        let stop = ScreenStop::<shuyi_ui::toy::Toy>::new("home", |_| {});
        assert_eq!(format!("{stop:?}"), "ScreenStop { screen: \"home\", .. }");
    }
}
