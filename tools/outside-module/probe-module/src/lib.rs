//! A module from outside Shuyi Engine's workspace (ticket 3518): it tries
//! each way in an outside crate has, as an outside author writes it, so a
//! gap shows before the first release freezes the API.
//!
//! - [`Probe`], a [`Module`] of any game (`impl<G: GameData> Module<G>`):
//!   it declares two hooks, keeps a [`ProbeState`] on the context, which
//!   screens read with [`Ctx::module_state`], and adds an entry to the
//!   debug menu.
//! - [`ProbeDef`], a kind of asset, read from a `.probe` file by
//!   [`ProbeText`], with the import settings [`Shout`]; [`formats`] adds
//!   both to a game's [`Formats`].
//!
//! Nothing in a game uses it: CI builds it against each commit of the
//! engine, and `probe-game` installs it.

use serde::Deserialize;
use shuyi::assets::format::RegisterError;
use shuyi::assets::import_settings::ImportSettings;
use shuyi::assets::{AssetKind, AssetPath, ContentError, DecodeCx, Formats, TextFormat};
use shuyi::prelude::{Ctx, EngineColor, GameData, GlyphBuffer, Hook, Install, Module, Transition};
use shuyi::ui::debug::DebugEntry;

/// The module's name, as `Game::modules` lists it.
pub const NAME: &str = "probe";

/// The start of the label of its entry on the debug menu, which
/// [`debug_label`] ends with the greeting it was made with.
pub const DEBUG_LABEL: &str = "Probe: count again";

/// The label of its entry on the debug menu, for a probe made with
/// `greeting`: two probes with different files each name their own.
#[must_use]
pub fn debug_label(greeting: &str) -> String {
    format!("{DEBUG_LABEL} ({greeting})")
}

/// What a `.probe` file holds: a greeting, and named lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProbeDef {
    /// The line after `greeting =`.
    pub greeting: String,
    /// Every other `name = value` line, in the file's order.
    pub lines: Vec<(String, String)>,
}

impl AssetKind for ProbeDef {
    const NAME: &str = "probe";
}

/// How a `.probe` file is read: the import settings of the `shout` step
/// (ADR-0057), in the file's `.meta` or a folder's `_folder.meta`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shout {
    /// Whether every value is read in capitals.
    pub shout: bool,
}

impl ImportSettings for Shout {
    const SECTION: &str = "shout";
}

/// The `.probe` text format: a first line `probe`, then `name = value`
/// lines, one of them `greeting`. A blank line and a line starting `#`
/// are skipped.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProbeText;

/// The first line of every `.probe` file.
const HEADER: &str = "probe";

impl TextFormat for ProbeText {
    type Asset = ProbeDef;

    fn id(&self) -> &'static str {
        "probe-text"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["probe"]
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<ProbeDef, Vec<ContentError>> {
        let settings: Shout = cx.import_settings(file)?;
        let shown = file.shown();
        let mut lines = text.lines().zip(1_u32..);
        if lines.next().map(|(first, _)| first.trim()) != Some(HEADER) {
            return Err(vec![
                ContentError::new(shown, "a probe file starts with the line `probe`").at(1, None),
            ]);
        }
        let mut def = ProbeDef::default();
        let mut errors = Vec::new();
        for (line, number) in lines {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((name, value)) = line.split_once('=') else {
                errors.push(
                    ContentError::new(shown, format!("`{line}` is not `name = value`"))
                        .at(number, None),
                );
                continue;
            };
            let value = if settings.shout {
                value.trim().to_uppercase()
            } else {
                value.trim().to_owned()
            };
            match name.trim() {
                "greeting" => def.greeting = value,
                name => def.lines.push((name.to_owned(), value)),
            }
        }
        if def.greeting.is_empty() && errors.is_empty() {
            errors.push(ContentError::new(
                shown,
                "a probe file has a `greeting` line",
            ));
        }
        if errors.is_empty() {
            Ok(def)
        } else {
            Err(errors)
        }
    }
}

/// Adds the module's format and import settings to `formats`: what a
/// game's `formats()` calls (`[package.metadata.shuyi]`'s `formats`).
///
/// # Errors
///
/// If `formats` has either already, or a format of its id or extension.
pub fn formats(formats: &mut Formats) -> Result<(), RegisterError> {
    formats.register(ProbeText)?;
    formats.register_import_settings::<Shout>()
}

/// What the module keeps on the context, where screens read it
/// ([`Ctx::module_state`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProbeState {
    /// The greeting of the file it was made with.
    pub greeting: String,
    /// The frames counted since it was installed, or since its debug
    /// entry was last chosen.
    pub frames: u32,
    /// How many times its debug entry was chosen.
    pub counted_again: u32,
}

/// The module: it counts frames before each update, draws its greeting
/// over the screens, and lists one entry on the debug menu.
#[derive(Debug, Clone)]
pub struct Probe {
    def: ProbeDef,
}

impl Probe {
    /// The module, greeting with `def`'s greeting.
    #[must_use]
    pub fn new(def: ProbeDef) -> Self {
        Self { def }
    }
}

/// Its entry on the debug menu, labelled `label`: starts the count over.
fn count_again<G: GameData>(label: String) -> DebugEntry<G> {
    DebugEntry::named(
        move |_| label.clone(),
        |ctx: &mut Ctx<G>| {
            if let Some(state) = ctx.module_state_mut::<ProbeState>() {
                state.frames = 0;
                state.counted_again += 1;
            }
            Transition::None
        },
    )
}

impl<G: GameData> Module<G> for Probe {
    fn name(&self) -> &'static str {
        NAME
    }

    fn install(&mut self, install: &mut Install<'_, G>) {
        install.hook(Hook::BeforeUpdate);
        install.hook(Hook::DrawOver);
        install.state(ProbeState {
            greeting: self.def.greeting.clone(),
            ..ProbeState::default()
        });
        // The closure carries the probe's own label, made from its file.
        let label = debug_label(&self.def.greeting);
        install.debug_entry(move || count_again::<G>(label.clone()));
    }

    fn before_update(&mut self, ctx: &mut Ctx<G>, _dt: f32) {
        if let Some(state) = ctx.module_state_mut::<ProbeState>() {
            state.frames += 1;
        }
    }

    fn draw_over(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        let Some(state) = ctx.module_state::<ProbeState>() else {
            return;
        };
        let ink = ctx.palette.engine(EngineColor::Text);
        let paper = ctx.palette.engine(EngineColor::Panel);
        let bottom = i32::from(buf.height()) - 1;
        buf.print(0, bottom, &state.greeting, ink, paper);
    }
}

#[cfg(test)]
mod tests;
