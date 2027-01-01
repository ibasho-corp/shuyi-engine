//! The screens `check` draws ([`GameTools::draw_screens`]): each fault of
//! the text one asks for is an error, once for each key and placeholder,
//! naming each screen that drew it. A character no font of a text run can
//! draw ([`TextRun::missing`]) is a warning, once for each font and
//! character, and so is a screen that panics: a listed screen may need
//! state it wasn't given.
//!
//! [`TextRun::missing`]: shuyi_ui::frame::TextRun::missing

use shuyi_assets::ContentError;
use shuyi_assets::error::codes;
use shuyi_assets::font::FontId;
use shuyi_ui::frame::{Backdrop, GlyphBuffer};
use shuyi_ui::{TextFault, TextSource};

use super::super::codes::Code;
use crate::game::{GameTools, code_of};

/// What drawing the screens found.
pub(super) struct Screens {
    pub(super) errors: Vec<ContentError>,
    pub(super) warnings: Vec<ContentError>,
    /// The line of `limits` when no screen was drawn.
    pub(super) limit: Option<&'static str>,
}

/// `check`'s limit when the game's tools offer no screen to draw.
pub(super) const NONE_DRAWN: &str = "no screen was drawn: the game's tools list none \
                                     (GameTools::draw_screens)";

/// One fault, with the screens that drew it.
struct Found {
    fault: TextFault,
    screens: Vec<String>,
}

/// One character a font can't draw, with the first text seen to hold it and
/// the screens that drew it.
struct Undrawn {
    font: FontId,
    character: char,
    text: String,
    screens: Vec<String>,
}

/// Draws each of `game`'s screens once; the code and message to fail with if
/// its files don't load.
pub(super) fn check(game: &dyn GameTools) -> Result<Screens, (Code, String)> {
    let mut found: Vec<Found> = Vec::new();
    let mut undrawn: Vec<Undrawn> = Vec::new();
    let mut warnings = Vec::new();
    let mut drawn = 0;
    let offered = game.draw_screens(&mut |screen| {
        drawn += 1;
        if let Some(panic) = &screen.panic {
            let place = panic.location.as_deref().unwrap_or("an unknown place");
            let message = format!(
                "the screen `{}` panicked while it was drawn, at {place}: {}",
                screen.name, panic.message
            );
            warnings.push(ContentError::new(screen.name, message).as_warning());
        }
        if let Some(buffer) = screen.buffer {
            keep_undrawn(&mut undrawn, buffer, screen.name);
        }
        for fault in screen.faults {
            keep(&mut found, fault, screen.name);
        }
    });
    let limit = match offered {
        Some(Err(e)) => {
            return Err((code_of(&e), format!("the game's screens don't draw: {e}")));
        }
        Some(Ok(())) if drawn > 0 => None,
        Some(Ok(())) | None => Some(NONE_DRAWN),
    };
    // The file a fault of the text is about: the source language's, as a
    // character no atlas draws is named.
    let file = if found.is_empty() && undrawn.is_empty() {
        String::new()
    } else {
        game.lang().map_or_else(
            |_| "en".to_owned(),
            |l| l.lang.source_lang().code.to_string(),
        )
    };
    warnings.extend(undrawn.iter().map(|u| unfit(&file, u)));
    Ok(Screens {
        errors: found.iter().map(|found| error(&file, found)).collect(),
        warnings,
        limit,
    })
}

/// Adds to `found` what the text runs of `buffer`, its backdrop's scene's
/// too, have no font for.
fn keep_undrawn(found: &mut Vec<Undrawn>, buffer: &GlyphBuffer, screen: &str) {
    let scene = buffer.backdrop().map(Backdrop::scene);
    for run in core::iter::once(buffer)
        .chain(scene)
        .flat_map(GlyphBuffer::texts)
    {
        for &character in &run.missing {
            let font = run.style.font;
            let at = found
                .iter()
                .position(|u| u.font == font && u.character == character);
            let Some(at) = at else {
                found.push(Undrawn {
                    font,
                    character,
                    text: run.text.clone(),
                    screens: vec![screen.to_owned()],
                });
                continue;
            };
            if !found[at].screens.iter().any(|s| s == screen) {
                found[at].screens.push(screen.to_owned());
            }
        }
    }
}

/// Screen names, in words.
fn named(screens: &[String]) -> String {
    let screens: Vec<String> = screens.iter().map(|s| format!("`{s}`")).collect();
    screens.join(", ")
}

/// The warning that says `undrawn`, about `file`.
fn unfit(file: &str, undrawn: &Undrawn) -> ContentError {
    let message = format!(
        "the font `{}` and its fallbacks can't draw {:?} (U+{:04X}) of the text {:?} \
         (drawn by {})",
        undrawn.font.as_str(),
        undrawn.character,
        u32::from(undrawn.character),
        undrawn.text,
        named(&undrawn.screens)
    );
    ContentError::new(file, message)
        .with_code(codes::UNDRAWN_CHARACTER)
        .as_warning()
}

/// Adds `screen`'s `fault` to `found`: a fault of the same kind, text and
/// placeholder is listed once, its screens and the names passed gathered.
fn keep(found: &mut Vec<Found>, mut fault: TextFault, screen: &str) {
    let at = found.iter().position(|known| same(&known.fault, &fault));
    let Some(at) = at else {
        found.push(Found {
            fault,
            screens: vec![screen.to_owned()],
        });
        return;
    };
    let known = &mut found[at];
    if let (Some(names), Some(more)) = (given(&mut known.fault), given(&mut fault)) {
        more.retain(|name| !names.contains(name));
        names.append(more);
    }
    if !known.screens.iter().any(|s| s == screen) {
        known.screens.push(screen.to_owned());
    }
}

/// Whether two faults are one line of the answer.
fn same(a: &TextFault, b: &TextFault) -> bool {
    match (a, b) {
        (TextFault::MissingKey { key: a }, TextFault::MissingKey { key: b }) => a == b,
        (
            TextFault::Unfilled {
                source: a,
                placeholder: p,
                ..
            },
            TextFault::Unfilled {
                source: b,
                placeholder: q,
                ..
            },
        )
        | (
            TextFault::PluralWithNoNumber {
                source: a,
                placeholder: p,
                ..
            },
            TextFault::PluralWithNoNumber {
                source: b,
                placeholder: q,
                ..
            },
        ) => a == b && p == q,
        _ => false,
    }
}

/// The names the screen passed, of a fault that says them.
fn given(fault: &mut TextFault) -> Option<&mut Vec<String>> {
    match fault {
        TextFault::Unfilled { given, .. } | TextFault::PluralWithNoNumber { given, .. } => {
            Some(given)
        }
        _ => None,
    }
}

/// The text a fault is in, in words.
fn in_words(source: &TextSource) -> String {
    match source {
        TextSource::Key(key) => format!("text key `{key}`"),
        TextSource::Text(text) => format!("the text {text:?}"),
        _ => "a text".to_owned(),
    }
}

/// The names a screen passed, in words.
fn passes(given: &[String]) -> String {
    if given.is_empty() {
        return "the screen passes no value".to_owned();
    }
    let names: Vec<String> = given.iter().map(|name| format!("`{name}`")).collect();
    format!("the screen passes {}", names.join(", "))
}

/// The error that says `found`, about `file`.
fn error(file: &str, found: &Found) -> ContentError {
    let screens = named(&found.screens);
    let (code, message) = match &found.fault {
        TextFault::Unfilled {
            source,
            placeholder,
            given,
        } => (
            codes::UNFILLED_PLACEHOLDER,
            format!(
                "{}: nothing fills {{{placeholder}}}: {}",
                in_words(source),
                passes(given)
            ),
        ),
        TextFault::PluralWithNoNumber {
            source,
            placeholder,
            given,
        } => (
            codes::PLURAL_WITH_NO_NUMBER,
            format!(
                "{}: the plural `{placeholder}` has no number, so it always reads as \
                 `other`: {}",
                in_words(source),
                passes(given)
            ),
        ),
        TextFault::MissingKey { key } => (
            codes::MISSING_TEXT_KEY,
            format!("text key `{key}` isn't in the source text"),
        ),
        other => (codes::MISSING_TEXT_KEY, format!("{other:?}")),
    };
    ContentError::new(file, format!("{message} (drawn by {screens})")).with_code(code)
}
