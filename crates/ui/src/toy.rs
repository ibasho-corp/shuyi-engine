//! A toy game for the engine's tests of the screens, the context, the
//! frame loop and the test `Harness`: the sample
//! game's actions and keymap file ([`crate::input::sample`]), a palette of
//! the engine's colors (and a grid map's) in two themes, a few lines of
//! text in English and in a debug language, one sound, three tracks and a
//! pool, voiced lines with two variants, one setting of its own, two
//! images, two lights, and its screens: [`Home`], the [`Menu`] over it,
//! the layout [`Picker`] the first key opens, the [`Gallery`] of pictures
//! the Debug key opens ([`hooks`]), a grid map's stage
//! ([`grid::Field`]), a stage that steps core's toy tick simulation
//! ([`tick::DotStage`]), and a stage whose skin paints pictures at run time
//! ([`plasma::PlasmaStage`]).
//!
//! Built for this crate's tests and, with the `toy` feature, for its
//! integration tests.

pub mod grid;
pub mod plasma;
pub mod tick;

use crate::prelude::*;
use alloc::collections::{BTreeMap, BTreeSet};
use core::any::Any;

use serde::{Deserialize, Serialize};
use shuyi_assets::audio::{AudioManifest, CreditRef, MusicCue, SoundCue};
use shuyi_assets::dialogue::{
    DialogueLimits, DialogueTable, LineId, NoDirective, NoTokens, parse_dlg,
};
use shuyi_assets::font::FontTable;
use shuyi_assets::image::{ImageId, ImageInfo, ImageRect, ImageTable, Picture};
use shuyi_assets::keymap::{KeymapDef, Layout};
use shuyi_assets::lang::{Lang, LangCode, PackRules, pack_from_sources};
use shuyi_assets::lighting::Lighting;
use shuyi_assets::palette::PaletteDef;
use shuyi_assets::voice::{self, ClipVariant, Playable};

use crate::ctx::{Ctx, GameData};
use crate::dialogue::text_box::{
    self,
    glyph::{BoxPlace, NarrationAlign},
};
use crate::dialogue::{DialoguePlayer, Plain, Step, TextBox, TextView, WaitView};
use crate::frame::color::EngineColor;
use crate::frame::console::{ConsoleSpec, ScaleMode, TextSize};
use crate::frame::draw::{FocusRow, PanelFrame, PanelKind, PanelLook, TitlePlate};
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Item, Layer, Rect, Sprite};
use crate::frame::key_cap::KeyCapStyle;
use crate::frame::slice::{Borders, NineSlice};
use crate::game::{Game, GameHooks, ScreenHook};
use crate::input::help_keys::HelpKeys;
use crate::screen::{FrameInput, Screen, Transition};
use crate::screens::key_bindings::KeyBindingsScreen;
use crate::screens::key_bindings::KeyRow;
use crate::screens::key_bindings::RowGroup::{self, Optional, Required};
use crate::screens::layout_picker::{self, LayoutPickerScreen, LegendKeys};
use crate::screens::options::{self, OptionRow, RowAction, RowValue};
use crate::settings::{FirstLanguage, GameSettings, Settings};
use crate::storage::Storage;
use crate::text::LineSpacing;
use shuyi_assets::dialogue::{Present, Side};

pub use crate::input::sample::{Action, LEFT_HANDED, RIGHT_HANDED};

/// The toy game's context.
pub type ToyCtx = Ctx<Toy>;

/// The debug language's code.
pub const DEBUG_LANG: &str = "dbg";

/// Which clip of a voiced line plays: its only one, or the low or the high
/// voice's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Voice {
    /// The line's only clip.
    #[default]
    Only,
    /// Said in the low voice.
    Low,
    /// Said in the high voice.
    High,
}

impl ClipVariant for Voice {
    fn suffix(self) -> &'static str {
        match self {
            Self::Only => "",
            Self::Low => ".low",
            Self::High => ".high",
        }
    }

    fn split() -> &'static [Self] {
        &[Self::Low, Self::High]
    }
}

/// The toy's two color themes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    /// Light.
    #[default]
    Day,
    /// Dark.
    Night,
}

/// The toy's own setting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Prefs {
    /// How fast something of the toy's goes.
    pub speed: u8,
    /// The wide set the player picked ([`GameData::wide_font`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide: Option<String>,
    /// The empty rows the player picked between lines
    /// ([`GameData::line_spacing`]).
    #[serde(skip_serializing_if = "is_zero")]
    pub spacing: u8,
}

/// Whether `n` is 0: what a saved setting leaves out.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde asks by reference")]
fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl GameSettings for Prefs {
    type Theme = Theme;

    /// Not the engine's default, so a test tells the two apart.
    const DEFAULT_SCALE: ScaleMode = ScaleMode::Fit;
}

/// The Key bindings screen's rows: every action a player can rebind, with
/// the text key of its label and its group: the required actions, the
/// optional ones, then the dialogue log's own key group.
pub const KEY_ROWS: [KeyRow<Action>; 18] = [
    (Action::CursorUp, "key_bindings.action.cursor_up", Required),
    (
        Action::CursorDown,
        "key_bindings.action.cursor_down",
        Required,
    ),
    (
        Action::CursorLeft,
        "key_bindings.action.cursor_left",
        Required,
    ),
    (
        Action::CursorRight,
        "key_bindings.action.cursor_right",
        Required,
    ),
    (Action::Confirm, "key_bindings.action.confirm", Required),
    (Action::Cancel, "key_bindings.action.cancel", Required),
    (Action::EndTurn, "key_bindings.action.end_turn", Required),
    (Action::Select, "key_bindings.action.select", Optional),
    (
        Action::ConfirmEndTurn,
        "key_bindings.action.confirm_end_turn",
        Optional,
    ),
    (Action::PrevUnit, "key_bindings.action.prev_unit", Optional),
    (Action::NextUnit, "key_bindings.action.next_unit", Optional),
    (Action::Info, "key_bindings.action.info", Optional),
    (
        Action::DangerZone,
        "key_bindings.action.danger_zone",
        Optional,
    ),
    (
        Action::ToggleAutoEnd,
        "key_bindings.action.toggle_auto_end",
        Optional,
    ),
    (Action::Rewind, "key_bindings.action.rewind", Optional),
    (Action::ZoomMap, "key_bindings.action.zoom_map", Optional),
    (Action::Menu, "key_bindings.action.menu", Optional),
    (
        Action::DialogueLog,
        "key_bindings.action.dialogue_log",
        RowGroup::Shared("key_bindings.dialogue_log"),
    ),
];

/// The text keys of the toy's speeds ([`Prefs::speed`]), slowest first.
pub const SPEEDS: [&str; 3] = ["toy.speed.calm", "toy.speed.brisk", "toy.speed.wild"];

/// The options screen's rows: the engine's text speed, the toy's speed,
/// fullscreen, the frame cap, the theme and the volumes; the layout and the Key bindings
/// screen, and the language; the toy's level while it has one (not a
/// setting), a row that refuses, and Restore defaults.
pub fn option_rows(ctx: &ToyCtx) -> Vec<OptionRow<Toy>> {
    let mut rows: Vec<OptionRow<Toy>> = vec![
        OptionRow::text_speed(),
        OptionRow::new(
            "toy.speed",
            RowValue::<Toy>::choice(
                |_| SPEEDS.to_vec(),
                |ctx| usize::from(ctx.settings().game.speed),
                |ctx, i| {
                    let speed = u8::try_from(i).unwrap_or(0);
                    ctx.preview_settings(|s| s.game.speed = speed)
                },
            ),
        ),
        OptionRow::fullscreen(),
        OptionRow::frame_cap(),
        OptionRow::show_frame_rate(),
        OptionRow::text_size(),
        OptionRow::new(
            "options.row.theme",
            RowValue::<Toy>::choice(
                |_| vec!["toy.theme.day", "toy.theme.night"],
                |ctx| usize::from(ctx.settings().theme == Theme::Night),
                |ctx, i| {
                    let theme = if i == 1 { Theme::Night } else { Theme::Day };
                    ctx.preview_settings(|s| s.theme = theme)
                },
            ),
        ),
        OptionRow::music_volume(),
        OptionRow::sound_volume(),
        OptionRow::motion(),
        OptionRow::shake_strength(),
        OptionRow::flashing(),
        OptionRow::new(
            "options.row.layout",
            RowValue::action(
                |ctx| {
                    let layout = ctx.layout().map(|l| layout_picker::label(ctx, l));
                    Some(layout.unwrap_or_default().to_owned())
                },
                |ctx| RowAction::Open(Box::new(LayoutPickerScreen::change(ctx, &LEGEND))),
                |_| options::HELP_OPEN,
            ),
        )
        .starting_group(),
        OptionRow::new(
            "options.row.key_bindings",
            RowValue::action(
                |_| None,
                |ctx| RowAction::Open(Box::new(KeyBindingsScreen::new(ctx, &KEY_ROWS))),
                |_| options::HELP_OPEN,
            ),
        ),
        OptionRow::language(),
    ];
    if ctx.game.level.is_some() {
        let level = OptionRow::<Toy>::new(
            "toy.level",
            RowValue::<Toy>::choice(
                |_| SPEEDS.to_vec(),
                |ctx| ctx.game.level.unwrap_or(0),
                |ctx, i| {
                    let changed = ctx.game.level != Some(i);
                    ctx.game.level = Some(i);
                    changed
                },
            ),
        );
        rows.push(level.unsaved());
    }
    rows.push(OptionRow::new(
        "toy.locked",
        RowValue::action(
            |_| Some("-".to_owned()),
            |_| RowAction::Refuse(Some("toy.locked.message")),
            |_| "options.help.none",
        ),
    ));
    rows.push(OptionRow::restore_defaults().starting_group());
    rows
}

/// The layout picker's legend: what the toy's keys do, top to bottom.
pub const LEGEND: [(LegendKeys<Action>, &str); 10] = [
    (LegendKeys::Cursor, "layout_picker.legend.move"),
    (
        LegendKeys::All(Action::Confirm),
        "layout_picker.legend.select",
    ),
    (LegendKeys::All(Action::Cancel), "layout_picker.legend.back"),
    (
        LegendKeys::First(Action::PrevUnit),
        "layout_picker.legend.prev_unit",
    ),
    (
        LegendKeys::First(Action::NextUnit),
        "layout_picker.legend.next_unit",
    ),
    (
        LegendKeys::First(Action::Info),
        "layout_picker.legend.unit_info",
    ),
    (
        LegendKeys::First(Action::DangerZone),
        "layout_picker.legend.danger_zone",
    ),
    (
        LegendKeys::First(Action::EndTurn),
        "layout_picker.legend.end_turn",
    ),
    (
        LegendKeys::First(Action::ToggleAutoEnd),
        "layout_picker.legend.auto_end",
    ),
    (
        LegendKeys::First(Action::Rewind),
        "layout_picker.legend.rewind",
    ),
];

/// The toy's one image: a 16×16 card.
pub const CARD: &str = "card.png";

/// The toy's English text.
const ENGLISH: [(&str, &str); 23] = [
    ("talk.next", "{Confirm}"),
    ("toy.speed", "Speed"),
    ("toy.speed.calm", "Calm"),
    ("toy.speed.brisk", "Brisk"),
    ("toy.speed.wild", "Wild"),
    ("toy.size.normal", "Normal"),
    ("toy.size.large", "Large"),
    ("toy.theme.day", "Day"),
    ("toy.theme.night", "Night"),
    ("toy.level", "Level"),
    ("toy.locked", "Locked"),
    ("toy.locked.message", "Not here"),
    ("keys.not_mapped", "! not mapped"),
    ("keys.arrows", "arrows"),
    ("keys.chord_join", "+"),
    ("profile.numbered", "Player {n}"),
    (
        "home.help",
        "{Confirm} opens · {Cancel} quits · {Cursor} {Nope}",
    ),
    ("home.greeting", "Hello, {name}"),
    ("layout_picker.right_handed", "Right-handed"),
    ("layout_picker.left_handed", "Left-handed"),
    ("menu.title", "Menu"),
    ("gallery.help", "{Cancel} back"),
    (
        "toy.turn",
        "{device, select, playdate {Crank} other {Turn}} with {Cursor}",
    ),
];

/// The toy's English text of the engine's screens (the Key bindings
/// screen, the layout picker, the options, the dialogue box).
const SCREENS_ENGLISH: &str = include_str!("toy/en.ron");

/// Every key of the toy's English text.
#[cfg(test)]
pub(crate) fn english_keys() -> Vec<String> {
    let screens: BTreeMap<String, String> =
        ron::from_str(SCREENS_ENGLISH).unwrap_or_else(|e| panic!("toy/en.ron: {e}"));
    let toy = ENGLISH.iter().map(|&(key, _)| key.to_owned());
    screens.into_keys().chain(toy).collect()
}

/// `ctx`'s palette with `key` (`#ffc800`) and `key_bg` (`#28003c`), at
/// colours no other name has: a key's name stands out in it.
#[cfg(test)]
pub(crate) fn key_palette(ctx: &ToyCtx) -> crate::frame::color::Palette {
    use crate::frame::color::{KEY, KEY_BG, Palette};
    let mut def = ctx.game.palette_def().clone();
    def.colors.insert(KEY.to_owned(), [255, 200, 0]);
    def.colors.insert(KEY_BG.to_owned(), [40, 0, 60]);
    let palette = Palette::new::<EngineColor>(&def).unwrap();
    assert!(
        EngineColor::ALL
            .iter()
            .all(|&e| palette.engine(e) == ctx.palette.engine(e))
    );
    palette
}

/// The debug language's text: two keys of today's English, one of
/// yesterday's.
const DEBUG_UI: &str = r#"[
    (key: "home.greeting", source: "Hello, {name}", text: "HELLO, {name}"),
    (key: "keys.arrows", source: "arrows", text: "ARROWS"),
    (key: "menu.title", source: "Old menu", text: "OLD MENU"),
]"#;

/// The toy's one scene: two lines.
const SCENE: &str = "\
@scene hall
> The hall is quiet.
guide: Welcome in.
@end
";

/// A palette of the engine's colors, each a shade of `base`, and the grid
/// map's ([`grid::MAP_PALETTE`]).
fn palette(base: u8) -> PaletteDef {
    let engine = EngineColor::ALL
        .iter()
        .zip(0u8..)
        .map(|(c, i)| (c.name().to_owned(), [base, i, i]));
    let map = grid::MAP_PALETTE
        .iter()
        .map(|&(name, rgb)| (name.to_owned(), rgb));
    PaletteDef::new(engine.chain(map).collect())
}

/// The size of [`CARD`].
const CARD_SIZE: ImageInfo = ImageInfo::new(16, 20);

/// A track of `cue`, looped, 10 s long.
fn track(cue: &str) -> MusicCue {
    MusicCue::new(format!("{cue}.ogg"), 10_000, CreditRef::Own)
}

/// The language the voices are wanted in, from the settings and the
/// language text is shown in ([`Toy::voice_lang`]).
pub type VoiceLangHook = fn(&Settings<Prefs>, &LangCode) -> Option<LangCode>;

/// The toy's game data and state.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is its own answer of the game's, which a test flips alone"
)]
pub struct Toy {
    lang: Lang,
    keymap: KeymapDef<Action>,
    /// The cues: the sounds `click` and `stop` (the tick stage's) and the
    /// engine's menu sounds, the looped sound `hum` (the same file), the
    /// track `theme`, four more in the pool `fights`, and a 0.5 s fade.
    pub audio: AudioManifest,
    day: PaletteDef,
    night: PaletteDef,
    /// The scene `hall`.
    pub dialogue: DialogueTable,
    /// Which clip a voiced line plays.
    pub voice: Voice,
    /// The language it wants its voices in ([`GameData::voice_lang`]): it
    /// names none, until a test does.
    pub voice_lang: VoiceLangHook,
    /// What [`GameData::apply_settings`] was told, oldest first: the speed
    /// now, and before (`None` when they were loaded).
    pub applied: Vec<(u8, Option<u8>)>,
    /// The keys the toy kept a player's data under before profiles.
    pub old_keys: Vec<String>,
    /// The layout it uses while the profile in use has none
    /// ([`GameData::default_layout`]): none, so its layout picker opens.
    pub default_layout: Option<Layout>,
    /// Whether it takes a controller ([`GameData::takes_controller`]): it
    /// does, until a test says otherwise.
    pub controller: bool,
    /// Whether it takes a pointer ([`GameData::takes_pointer`]): it does,
    /// until a test says otherwise.
    pub pointer: bool,
    /// Whether it is played with the pointer alone
    /// ([`GameData::is_pointer_only`]): it isn't, until a test says so.
    pub pointer_only: bool,
    /// The images: [`CARD`] and the grid map's tiles ([`grid::TILES`]).
    pub images: ImageTable,
    /// The text fonts ([`GameData::fonts`]): none, until a test adds one.
    pub fonts: FontTable,
    /// The lights a grid map may be in ([`grid::lights`]).
    pub lights: Lighting,
    /// The picture frames it names ([`GameData::nine_slice`]): none, until
    /// a test adds `"panel"` or `"focus"`.
    pub frames: BTreeMap<String, PanelFrame>,
    /// The toy's own level, one of [`SPEEDS`]' worth: an options row that
    /// isn't a setting, shown only while it is `Some`.
    pub level: Option<usize>,
    /// Which language a start shows while the player hasn't picked one
    /// ([`GameData::first_language`]): the engine's default,
    /// [`FirstLanguage::System`].
    pub first_language: FirstLanguage,
    /// The console it starts on ([`GameData::console`]): 40 × 20 cells.
    pub console: ConsoleSpec,
    /// The text sizes the player picks from ([`GameData::text_sizes`]):
    /// one, until [`with_two_text_sizes`](Toy::with_two_text_sizes).
    pub text_sizes: Vec<TextSize>,
    /// Whether it has its day and night palettes as themes.
    themes: bool,
    /// Its key caps' style ([`GameData::key_caps`]): none.
    key_caps: Option<KeyCapStyle>,
    /// What a key's name in its text says ([`GameData::key_text`]): the
    /// engine's [`key_text`](crate::text::key_text).
    key_text: KeyText,
    /// The look of each engine box ([`GameData::panel_look`]): the
    /// engine's, unless [`with_panel_look`](Toy::with_panel_look) says.
    panel_look: PanelLookHook,
    /// How it paints the focused row of an engine box
    /// ([`GameData::focus_row`]): not at all, unless
    /// [`with_focus_row`](Toy::with_focus_row) says.
    focus_row: FocusRowHook,
}

/// What [`GameData::key_text`] gives for the toy.
type KeyText = fn(&str, HelpKeys<'_, Action>) -> Option<String>;

/// What [`GameData::panel_look`] gives for the toy.
pub type PanelLookHook = fn(&Toy, PanelKind, PanelLook) -> PanelLook;

/// What [`GameData::focus_row`] does for the toy.
pub type FocusRowHook = fn(&ToyCtx, &mut GlyphBuffer, &FocusRow);

/// The whole tile of [`CARD`] for `kind` ([`kind_tile`]), in pixels: what
/// [`marked_focus`] puts behind a focused row. A frame's sprites are cut
/// from its tile's border and middle, never the whole tile.
const fn whole_tile(kind: PanelKind) -> crate::frame::PxRect {
    let tile = kind_tile(kind).cast_signed();
    crate::frame::PxRect::new(tile % 2 * 8, tile / 2 * 4, 8, 4)
}

/// The focused row of each engine box behind the whole tile of [`CARD`]
/// for its kind ([`kind_tile`]), its cells kept: a hook for
/// [`Toy::with_focus_row`], read back by [`marked_rows`].
pub fn marked_focus(ctx: &ToyCtx, buf: &mut GlyphBuffer, row: &FocusRow) {
    let r = row.cells;
    let spec = buf.spec();
    let px = crate::frame::glyph_buffer::cells_to_px(spec, r.x.into(), r.y.into(), r.w.into(), 1);
    let Some(dest) = px else {
        return;
    };
    let card = ctx.game.card();
    buf.add_sprite(Sprite::new(card, whole_tile(row.kind), dest, Layer::Under));
}

/// Where [`marked_focus`] marked a focused row in `buf`, in cells, and
/// the kind of box it was in, in the order they were painted.
pub fn marked_rows(buf: &GlyphBuffer) -> Vec<(PanelKind, Rect)> {
    let spec = buf.spec();
    let (cw, ch) = (i32::from(spec.cell_w), i32::from(spec.cell_h));
    let kinds = [
        PanelKind::Options,
        PanelKind::KeyBindings,
        PanelKind::LayoutPicker,
        PanelKind::Profiles,
        PanelKind::TextBox,
        PanelKind::Question,
        PanelKind::NameEntry,
        PanelKind::Menu,
        PanelKind::Game,
    ];
    buf.items()
        .iter()
        .filter_map(|item| match item {
            Item::Sprite(s) if s.image.path() == CARD => {
                let kind = kinds.into_iter().find(|&k| whole_tile(k) == s.src)?;
                let d = s.dest;
                Some((kind, Rect::new(d.x / cw, d.y / ch, d.w / cw, d.h / ch)))
            }
            _ => None,
        })
        .collect()
}

/// The toy's boxes, each kind told apart: every engine box in a frame
/// of [`CARD`] ([`Toy::card_frame`]), and the text box's speaker on a
/// plate of it too. A hook for [`Toy::with_panel_look`].
pub fn framed_by_kind(toy: &Toy, kind: PanelKind, look: PanelLook) -> PanelLook {
    let framed = look.with_frame(Some(toy.card_frame(kind)));
    if kind == PanelKind::TextBox {
        let plate = TitlePlate::new(toy.card_frame(kind).slice);
        framed.with_plate(Some(plate))
    } else {
        framed
    }
}

/// [`framed_by_kind`] while the toy's speed is past its slowest, the
/// engine's lines otherwise: a look that follows a setting, kept by
/// [`GameData::apply_settings`] ([`Toy::applied`]). A hook for
/// [`Toy::with_panel_look`].
pub fn framed_when_fast(toy: &Toy, kind: PanelKind, look: PanelLook) -> PanelLook {
    if toy.applied.last().is_some_and(|&(speed, _)| speed > 0) {
        framed_by_kind(toy, kind, look)
    } else {
        look
    }
}

/// The sprites of [`CARD`] in `buf` that show over any of the cells
/// `cells`: none over a framed panel's inside cells, whatever its frame.
pub fn card_sprites_over(buf: &GlyphBuffer, cells: Rect) -> Vec<Sprite> {
    let spec = buf.spec();
    let px = crate::frame::glyph_buffer::cells_to_px(
        spec,
        cells.x.into(),
        cells.y.into(),
        cells.w.into(),
        cells.h.into(),
    );
    let Some(px) = px else {
        return Vec::new();
    };
    buf.sprites()
        .into_iter()
        .filter(|s| s.image.path() == CARD && s.clip.intersect(&px).is_some())
        .collect()
}

/// Which tile of [`CARD`] the frame of `kind` is cut from
/// ([`Toy::card_frame`]): 0 to 8, one a kind. The card is two columns of
/// five tiles, each 8 by 4 pixels, tile `t` at `(t % 2 × 8, t / 2 × 4)`.
pub const fn kind_tile(kind: PanelKind) -> u32 {
    match kind {
        PanelKind::Options => 0,
        PanelKind::KeyBindings => 1,
        PanelKind::LayoutPicker => 2,
        PanelKind::Profiles => 3,
        PanelKind::TextBox => 4,
        PanelKind::Question => 5,
        PanelKind::NameEntry => 6,
        PanelKind::Menu => 7,
        PanelKind::Game => 8,
    }
}

/// The tiles of [`CARD`] ([`kind_tile`]) that `buf`'s sprites of the
/// card are cut from, each once: which kinds of box were framed
/// ([`framed_by_kind`]).
pub fn framed_tiles(buf: &GlyphBuffer) -> BTreeSet<u32> {
    let tile = |s: &Sprite| {
        let (x, y) = (u32::try_from(s.src.x).ok()?, u32::try_from(s.src.y).ok()?);
        Some(y / 4 * 2 + x / 8)
    };
    buf.items()
        .iter()
        .filter_map(|item| match item {
            Item::Sprite(s) if s.image.path() == CARD => tile(s),
            _ => None,
        })
        .collect()
}

/// The toy's context ([`ctx`]) with every engine box framed by its kind
/// ([`framed_by_kind`]).
pub fn framed() -> ToyCtx {
    let mut ctx = ctx();
    let game = core::mem::take(&mut ctx.game);
    ctx.game = game.with_panel_look(framed_by_kind);
    ctx
}

/// Each row [`marked_rows`] finds in `buf`: its kind and the text on its
/// cells, all of them (a bar's spaces too).
pub fn marked_text(buf: &GlyphBuffer) -> Vec<(PanelKind, String)> {
    let text = |r: Rect| {
        let cells = (r.x..r.x + r.w).map(|x| buf.get(x, r.y).map_or(' ', |c| c.glyph));
        cells.collect::<String>()
    };
    marked_rows(buf)
        .into_iter()
        .map(|(kind, r)| (kind, text(r)))
        .collect()
}

/// The toy's context ([`ctx`]) with the focused row of every engine box
/// marked ([`marked_focus`]).
pub fn marked() -> ToyCtx {
    let mut ctx = ctx();
    let game = core::mem::take(&mut ctx.game);
    ctx.game = game.with_focus_row(marked_focus);
    ctx
}

/// The background [`recolored`] gives every engine box.
pub const RECOLORED: crate::frame::color::Rgb = crate::frame::color::Rgb::new(10, 20, 30);

/// Every engine box on the background [`RECOLORED`], its lines kept: a
/// hook for [`Toy::with_panel_look`].
pub fn recolored(_: &Toy, _: PanelKind, look: PanelLook) -> PanelLook {
    PanelLook {
        bg: RECOLORED,
        ..look
    }
}

/// The engine's own hook: the look in the toy's named frame, if it has one
/// ([`GameData::panel_look`]'s default, [`named_look`](crate::ctx::named_look)).
fn engine_look(toy: &Toy, _: PanelKind, look: PanelLook) -> PanelLook {
    crate::ctx::named_look(toy, look)
}

impl Toy {
    /// The toy game.
    ///
    /// # Panics
    ///
    /// If its own data doesn't load.
    pub fn new() -> Self {
        Self::with_debug_info(r#"(name: "Debug", made_by: Machine, name_grid: [Latin, Accented])"#)
    }

    /// The toy game, written in `source`.
    #[cfg(test)]
    pub(crate) fn with_source_lang(self, source: shuyi_assets::lang::SourceLang) -> Self {
        Self {
            lang: self.lang.with_source_lang(source),
            ..self
        }
    }

    /// The toy game with the languages `lang` makes of its English text.
    #[cfg(test)]
    pub(crate) fn with_lang(self, lang: impl FnOnce(BTreeMap<String, String>) -> Lang) -> Self {
        let mut english: BTreeMap<String, String> =
            ron::from_str(SCREENS_ENGLISH).unwrap_or_else(|e| panic!("toy/en.ron: {e}"));
        english.extend(ENGLISH.iter().map(|&(k, v)| (k.to_owned(), v.to_owned())));
        Self {
            lang: lang(english),
            ..self
        }
    }

    /// The toy game, its debug language's `lang.ron` written `info`.
    pub(crate) fn with_debug_info(info: &str) -> Self {
        let mut english: BTreeMap<String, String> =
            ron::from_str(SCREENS_ENGLISH).unwrap_or_else(|e| panic!("toy/en.ron: {e}"));
        english.extend(ENGLISH.iter().map(|&(k, v)| (k.to_owned(), v.to_owned())));
        let rules = PackRules::new(
            |_, _| None,
            &NoTokens,
            DialogueLimits::new(40, 3).with_max_text(200),
            &shuyi_assets::font::CellWidths::NARROW,
        );
        let pack = pack_from_sources(
            ("dbg/lang.ron", info),
            ("dbg/ui.ron", DEBUG_UI),
            &english,
            &rules,
        )
        .unwrap_or_else(|e| panic!("{e:?}"));
        let code = LangCode::new(DEBUG_LANG).unwrap_or_default();
        let lang = Lang::new(english, [(code, pack)].into());
        let mut audio = AudioManifest::default();
        audio.music_fade_ms = 500;
        let click = SoundCue::new(vec!["click.wav".to_owned()], 100, CreditRef::Own);
        audio.sounds.insert("click".to_owned(), click.clone());
        audio.sounds.insert(tick::STOP.to_owned(), click.clone());
        let hum = click.clone().with_looped(true);
        audio.sounds.insert("hum".to_owned(), hum);
        // The engine's menu sounds, by their default names.
        let config = crate::audio::AudioConfig::DEFAULT;
        for cue in [
            config.move_cue,
            config.select_cue,
            config.cancel_cue,
            config.cursor_cue,
        ] {
            audio.sounds.insert(cue.to_owned(), click.clone());
        }
        let fights = ["drums", "horns", "pipes", "bells"];
        for cue in ["theme"].iter().chain(&fights) {
            audio.music.insert((*cue).to_owned(), track(cue));
        }
        let fights = fights.map(str::to_owned).to_vec();
        audio.pools.insert("fights".to_owned(), fights);
        let (parsed, errors) = parse_dlg::<NoDirective>("hall.dlg", SCENE);
        assert!(errors.is_empty(), "{errors:?}");
        let dialogue = DialogueTable::new(
            parsed
                .into_iter()
                .map(|p| (p.scene.id.clone(), p.scene))
                .collect(),
        );
        Self {
            lang,
            keymap: crate::input::sample::load_keymap().unwrap_or_else(|e| panic!("{e:?}")),
            audio,
            day: palette(200),
            night: palette(20),
            dialogue,
            voice: Voice::Only,
            voice_lang: |_, _| None,
            applied: Vec::new(),
            old_keys: Vec::new(),
            default_layout: None,
            controller: true,
            pointer: true,
            pointer_only: false,
            images: ImageTable::new([(CARD, CARD_SIZE), (grid::TILES, grid::TILES_SIZE)].into()),
            fonts: FontTable::new(),
            lights: grid::lights(),
            frames: BTreeMap::new(),
            level: None,
            first_language: FirstLanguage::System,
            console: ConsoleSpec::text(40, 20),
            text_sizes: vec![TextSize::new("toy.size.normal", 1)],
            themes: true,
            key_caps: None,
            key_text: crate::text::key_text,
            panel_look: engine_look,
            focus_row: |_, _, _| {},
        }
    }

    /// The toy game offering two text sizes: 80 × 40 cells, and the font
    /// twice as big in 40 × 20, the cells its screens are laid out for.
    #[must_use]
    pub fn with_two_text_sizes(self) -> Self {
        Self {
            console: ConsoleSpec::text(80, 40),
            text_sizes: vec![
                TextSize::new("toy.size.normal", 1),
                TextSize::new("toy.size.large", 2),
            ],
            ..self
        }
    }

    /// The toy game giving its engine boxes the looks `hook` gives
    /// ([`GameData::panel_look`]); [`framed_by_kind`] frames them all.
    #[must_use]
    pub fn with_panel_look(self, hook: PanelLookHook) -> Self {
        Self {
            panel_look: hook,
            ..self
        }
    }

    /// The toy game painting the focused row of its engine boxes as `hook`
    /// does ([`GameData::focus_row`]); [`marked_focus`] marks them all.
    #[must_use]
    pub fn with_focus_row(self, hook: FocusRowHook) -> Self {
        Self {
            focus_row: hook,
            ..self
        }
    }

    /// A frame of [`CARD`] for `kind`: its tile [`kind_tile`]`(kind)`,
    /// its borders 1 pixel, so each kind's sprites show which it is by
    /// their `src` ([`framed_tiles`]).
    pub fn card_frame(&self, kind: PanelKind) -> PanelFrame {
        let tile = kind_tile(kind);
        let rect = ImageRect {
            x: tile % 2 * 8,
            y: tile / 2 * 4,
            w: 8,
            h: 4,
        };
        let picture = Picture {
            image: self.card(),
            rect,
        };
        PanelFrame::new(NineSlice::new(picture, Borders::uniform(1)))
    }

    /// A frame of the whole of [`CARD`] (16 by 16 pixels), cut `border`
    /// pixels in on each side and drawn at `zoom`: a game's named frame
    /// in tests ([`Toy::frames`]).
    pub fn whole_card_frame(&self, border: u32, zoom: u8) -> PanelFrame {
        let picture = Picture {
            image: self.card(),
            rect: ImageRect {
                x: 0,
                y: 0,
                w: 16,
                h: 16,
            },
        };
        PanelFrame::new(NineSlice::new(picture, Borders::uniform(border)).with_zoom(zoom))
    }

    /// The toy game on the palette `day`, as its day theme too.
    #[cfg(test)]
    pub(crate) fn with_palette(self, day: PaletteDef) -> Self {
        Self { day, ..self }
    }

    /// The toy game without themes: [`GameData::theme_def`] gives none.
    #[cfg(test)]
    pub(crate) fn without_themes(self) -> Self {
        Self {
            themes: false,
            ..self
        }
    }

    /// The toy game with key caps in `style`.
    #[cfg(test)]
    pub(crate) fn with_key_caps(self, style: Option<KeyCapStyle>) -> Self {
        Self {
            key_caps: style,
            ..self
        }
    }

    /// The toy game naming keys in its text with `key_text`.
    #[cfg(test)]
    pub(crate) fn with_key_text(self, key_text: KeyText) -> Self {
        Self { key_text, ..self }
    }

    /// The image [`CARD`]'s id.
    ///
    /// # Panics
    ///
    /// If the toy's table lacks it.
    pub fn card(&self) -> ImageId {
        self.images.id(CARD).unwrap_or_else(|| panic!("no {CARD}"))
    }

    /// The ids of the scene's lines, in order.
    pub fn lines(&self) -> Vec<LineId> {
        self.dialogue.scenes["hall"]
            .lines()
            .iter()
            .map(|line| line.id.clone())
            .collect()
    }

    /// A voice manifest with a clip of each `(line, variant)`, saying what
    /// the line says.
    pub fn manifest(&self, clips: &[(usize, &str)]) -> String {
        let lines = self.dialogue.scenes["hall"].lines();
        let clip = |&(i, variant): &(usize, &str)| {
            let line = &lines[i];
            format!(
                "(line: \"{}\", variant: {variant}, spoken: \"{}\", voice: \"v\", \
                 made_by: Recorded(actor: \"a\")),",
                line.id, line.text
            )
        };
        let clips: String = clips.iter().map(clip).collect();
        format!("(clips: [{clips}])")
    }
}

impl Default for Toy {
    fn default() -> Self {
        Self::new()
    }
}

impl GameData for Toy {
    type Action = Action;
    type Colors = EngineColor;
    type Voice = Voice;
    type Settings = Prefs;

    fn lang(&self) -> &Lang {
        &self.lang
    }

    fn keymap_def(&self) -> &KeymapDef<Action> {
        &self.keymap
    }

    fn audio_manifest(&self) -> &AudioManifest {
        &self.audio
    }

    fn palette_def(&self) -> &PaletteDef {
        &self.day
    }

    fn console(&self) -> ConsoleSpec {
        self.console
    }

    fn text_sizes(&self) -> Vec<TextSize> {
        self.text_sizes.clone()
    }

    fn takes_controller(&self) -> bool {
        self.controller
    }

    fn wide_font<'a>(&'a self, settings: &'a Settings<Prefs>, _: &LangCode) -> Option<&'a str> {
        settings.game.wide.as_deref()
    }

    fn line_spacing(&self, settings: &Settings<Prefs>) -> LineSpacing {
        LineSpacing::new(settings.game.spacing)
    }

    fn takes_pointer(&self) -> bool {
        self.pointer
    }

    fn is_pointer_only(&self) -> bool {
        self.pointer_only
    }

    fn fonts(&self) -> &FontTable {
        &self.fonts
    }

    fn theme_def(&self, theme: Theme) -> Option<&PaletteDef> {
        if !self.themes {
            return None;
        }
        match theme {
            Theme::Day => Some(&self.day),
            Theme::Night => Some(&self.night),
        }
    }

    fn key_caps(&self) -> Option<KeyCapStyle> {
        self.key_caps
    }

    fn panel_look(&self, kind: PanelKind, look: PanelLook) -> PanelLook {
        (self.panel_look)(self, kind, look)
    }

    fn nine_slice(&self, name: &str) -> Option<PanelFrame> {
        self.frames.get(name).copied()
    }

    fn focus_row(ctx: &Ctx<Self>, buf: &mut GlyphBuffer, row: &FocusRow) {
        (ctx.game.focus_row)(ctx, buf, row);
    }

    fn key_text(&self, name: &str, keys: HelpKeys<'_, Action>) -> Option<String> {
        (self.key_text)(name, keys)
    }

    fn debug_lang(&self) -> Option<&str> {
        Some(DEBUG_LANG)
    }

    fn first_language(&self) -> FirstLanguage {
        self.first_language.clone()
    }

    fn voice_variant(&self) -> Voice {
        self.voice
    }

    fn voice_lang(&self, now: &Settings<Prefs>, shown: &LangCode) -> Option<LangCode> {
        (self.voice_lang)(now, shown)
    }

    fn voices(&self, manifest: &str) -> Result<Playable<Voice>, String> {
        let manifest =
            voice::from_source::<Voice, NoDirective>("voice.ron", manifest, &self.dialogue)
                .map_err(|errors| {
                    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
                    errors.join("; ")
                })?;
        // A clip says what its line says, whatever its variant.
        Ok(manifest.playable(&self.dialogue, |text, _| Some(text.to_owned())))
    }

    fn apply_settings(&mut self, now: &Settings<Prefs>, before: Option<&Settings<Prefs>>) {
        self.applied
            .push((now.game.speed, before.map(|b| b.game.speed)));
    }

    fn keys_before_profiles(&self) -> Vec<String> {
        self.old_keys.clone()
    }

    fn old_layout_key(&self) -> Option<&'static str> {
        Some("layout")
    }

    fn default_layout(&self) -> Option<Layout> {
        self.default_layout
    }
}

/// The toy's context, with the right-handed layout chosen and debug tools
/// on.
pub fn ctx() -> ToyCtx {
    let mut ctx = first_launch();
    ctx.use_layout(RIGHT_HANDED);
    ctx.debug_tools = true;
    ctx
}

/// [`ctx`] in English alone, its text without `keys`: a game made before
/// the engine's screens showed them.
#[cfg(test)]
pub(crate) fn ctx_without(keys: &[&str]) -> ToyCtx {
    let mut ctx = ctx();
    ctx.game = Toy::default().with_lang(|mut english| {
        english.retain(|key, _| !keys.contains(&key.as_str()));
        Lang::new(english, BTreeMap::new())
    });
    ctx
}

/// The toy's context as on a first launch: no layout chosen.
///
/// # Panics
///
/// If the toy's palette lacks a color.
pub fn first_launch() -> ToyCtx {
    Ctx::new(Toy::default()).unwrap_or_else(|missing| panic!("{missing:?}"))
}

/// The toy's context as a later launch finds it in `storage`: with the
/// layout saved there in use, if one is, and debug tools on.
pub fn launch(storage: Box<dyn Storage>) -> ToyCtx {
    let mut ctx = first_launch().with_storage(storage);
    if let Some(layout) = ctx.saved_layout() {
        ctx.use_layout(layout);
    }
    ctx.debug_tools = true;
    ctx
}

/// Where the toy game has a say in the frame loop: with no layout chosen
/// the first key opens the [`Picker`], and the Debug key opens the
/// [`Gallery`].
pub fn hooks() -> GameHooks<Toy> {
    GameHooks {
        first_key: Some(ScreenHook::new("picker", |_| Box::new(Picker::default()))),
        debug: Some(ScreenHook::new("gallery", |_| Box::new(Gallery))),
        debug_screens: &["gallery"],
    }
}

/// The toy game on `ctx`, at its [`Home`], with its [`hooks`].
pub fn game_on(ctx: ToyCtx) -> Game<Toy> {
    Game::new(ctx, Box::new(Home::default()), hooks())
}

/// The toy game with the right-handed layout chosen ([`ctx`]), at its
/// [`Home`], with its [`hooks`].
pub fn game() -> Game<Toy> {
    game_on(ctx())
}

/// The toy game with the right-handed layout chosen, at its [`Lobby`],
/// with its [`hooks`].
pub fn lobby() -> Game<Toy> {
    Game::new(ctx(), Box::new(Lobby::new()), hooks())
}

/// The toy's lobby: an engine [`Menu`](crate::widgets::Menu) of what the
/// engine's screens offer: the options, the Key bindings screen, a talk
/// ([`Talk`]) and quitting. Nothing cancels it.
#[derive(Debug)]
#[non_exhaustive]
pub struct Lobby {
    /// The menu.
    pub menu: crate::widgets::Menu<LobbyChoice>,
}

/// What an item of the [`Lobby`] stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyChoice {
    /// Opens the options.
    Options,
    /// Opens the Key bindings screen.
    KeyBindings,
    /// Opens the [`Talk`].
    Talk,
    /// Quits.
    Quit,
}

impl Lobby {
    /// The lobby's items, top to bottom.
    pub const ITEMS: [&str; 4] = ["Options", "Key bindings", "Talk", "Quit"];

    /// What the [`ITEMS`](Self::ITEMS) stand for, in their order.
    const CHOICES: [LobbyChoice; 4] = [
        LobbyChoice::Options,
        LobbyChoice::KeyBindings,
        LobbyChoice::Talk,
        LobbyChoice::Quit,
    ];

    /// The lobby, on its first item.
    pub fn new() -> Self {
        let items = Self::ITEMS
            .iter()
            .zip(Self::CHOICES)
            .map(|(&i, choice)| crate::widgets::MenuItem::new(i).with_value(choice));
        Self {
            menu: crate::widgets::Menu::new(items.collect()).without_cancel(),
        }
    }
}

impl Default for Lobby {
    fn default() -> Self {
        Self::new()
    }
}

impl Screen<Toy> for Lobby {
    fn name(&self) -> &'static str {
        "lobby"
    }

    /// Its menu's.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(crate::input::ui_actions(
            crate::widgets::Menu::<()>::ACTIONS,
        ))
    }

    /// The keys, then the pointer ([`Menu::point`](crate::widgets::Menu::point)).
    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        use crate::widgets::MenuEvent::Chosen;
        let mut chosen = None;
        for &action in &input.actions {
            if let Some(Chosen(choice)) = self.menu.handle_with_sound(action, &mut ctx.audio) {
                chosen = Some(choice);
                break;
            }
        }
        if chosen.is_none()
            && let Some(Chosen(choice)) =
                self.menu.point_with_sound(input.pointer(), &mut ctx.audio)
        {
            chosen = Some(choice);
        }
        match chosen {
            Some(LobbyChoice::Options) => {
                // A fade through the background (ADR-0230), seen with idle
                // motion on.
                let background = ctx.palette.engine(EngineColor::Background);
                let fade = crate::frame::transition::TransitionLook::fade(400, background);
                ctx.transition_look(fade);
                Transition::Push(Box::new(options::OptionsScreen::new(option_rows)))
            }
            Some(LobbyChoice::KeyBindings) => {
                // A dissolve, cell by cell (ticket 4105).
                let dissolve = crate::frame::transition::TransitionLook::dissolve(400);
                ctx.transition_look(dissolve);
                Transition::Push(Box::new(KeyBindingsScreen::new(ctx, &KEY_ROWS)))
            }
            Some(LobbyChoice::Talk) => Transition::Push(Box::new(Talk::new(ctx, "hall"))),
            Some(LobbyChoice::Quit) => Transition::Quit,
            None => Transition::None,
        }
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let bg = ctx.palette.engine(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
        crate::widgets::menu::glyph::paint(ctx, &self.menu.view(), buf, 1, 1);
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// Where a [`Talk`]'s text box goes: the bottom seven rows of the toy's
/// console.
pub const TALK_BOX: BoxPlace = BoxPlace {
    frame: Rect::new(0, 13, 40, 7),
    text_x: 2,
    text_y: 15,
    narration: NarrationAlign::Centered,
};

/// A scene of the toy's, read in the engine's text box: Confirm reveals the
/// page, then goes on; holding it types faster; Cancel leaves. Pops when
/// the scene ends.
#[derive(Debug)]
#[non_exhaustive]
pub struct Talk {
    /// The scene playing.
    pub player: DialoguePlayer<Plain>,
    /// Its text box.
    pub text: TextBox,
}

impl Talk {
    /// Cells per line of the box.
    const WIDTH: usize = 34;
    /// Lines per page.
    const LINES: usize = 3;

    /// The toy's scene `id`, everyone there (an empty scene if it hasn't
    /// one).
    pub fn new(ctx: &ToyCtx, id: &str) -> Self {
        let scene = ctx.game.dialogue.get(id).cloned().unwrap_or_default();
        let player = DialoguePlayer::new(&scene, Plain, &Present::Everyone);
        let text = Self::text_of(&player, ctx);
        Self { player, text }
    }

    fn text_of(player: &DialoguePlayer<Plain>, ctx: &ToyCtx) -> TextBox {
        let text = player.current().text.unwrap_or_default();
        let mut text = TextBox::new(&text, Self::WIDTH, Self::LINES, ctx.widths());
        text.set_line_spacing(ctx.line_spacing());
        text
    }

    /// What its text box shows.
    pub fn view(&self, ctx: &ToyCtx) -> TextView {
        let waiting = self.text.is_revealed().then(|| WaitView {
            key: ctx.text_styled("talk.next", &[]),
            log_hint: None,
            marker: self.text.marker_lit(),
        });
        TextView {
            narration: self.player.current().narration,
            lines: self.text.page_lines().to_vec(),
            spacing: self.text.line_spacing(),
            shown: self.text.shown(),
            choices: None,
            skip: None,
            waiting,
        }
    }
}

impl Screen<Toy> for Talk {
    fn name(&self) -> &'static str {
        "talk"
    }

    /// Confirm reads on (held, faster), Cancel leaves.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Confirm, Action::Cancel])
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if self.player.is_finished() {
            return Transition::Pop;
        }
        for &action in &input.actions {
            match action {
                Action::Cancel => return Transition::Pop,
                // The last page read: the next line.
                Action::Confirm if self.text.confirm() == Step::Done => {
                    self.player.advance();
                    if self.player.is_finished() {
                        return Transition::Pop;
                    }
                    self.text = Self::text_of(&self.player, ctx);
                }
                _ => {}
            }
        }
        // The player may change the spacing while the box is open.
        self.text.set_line_spacing(ctx.line_spacing());
        self.text.hold(input.is_held(Action::Confirm), input.dt());
        self.text
            .type_on(input.dt(), ctx.settings().text_speed.chars_per_s());
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        // Whoever speaks, by their id, if they stand on a side.
        let view = self.player.current();
        let speaking = match view.speaker {
            Some(Side::Left) => view.left,
            Some(Side::Right) => view.right,
            None => None,
        };
        let speaker = speaking.map(|p| p.character.0.as_str());
        text_box::glyph::paint(ctx, buf, TALK_BOX, &self.view(ctx), speaker);
    }

    fn is_overlay(&self) -> bool {
        true
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// The toy's root screen: Confirm opens the [`Menu`] over it, Cancel quits.
/// It draws `H` in its top-left cell.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Home {
    /// How many frames it has seen.
    pub frames: usize,
}

impl Screen<Toy> for Home {
    fn name(&self) -> &'static str {
        "home"
    }

    /// Confirm opens the menu, Cancel quits.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Confirm, Action::Cancel])
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.frames += 1;
        for action in &input.actions {
            match action {
                Action::Confirm => return Transition::Push(Box::new(Menu)),
                Action::Cancel => return Transition::Quit,
                _ => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let text = ctx.palette.engine(EngineColor::Text);
        buf.set(
            0,
            0,
            Cell::new('H', text, ctx.palette.engine(EngineColor::Panel)),
        );
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }
}

/// An overlay: Cancel closes it, Confirm clicks. It draws `M` in the
/// second cell.
#[derive(Debug)]
pub struct Menu;

impl Screen<Toy> for Menu {
    fn name(&self) -> &'static str {
        "menu"
    }

    /// Confirm clicks, Cancel closes.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Confirm, Action::Cancel])
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        for action in &input.actions {
            match action {
                Action::Cancel => return Transition::Pop,
                Action::Confirm => ctx.audio.play_sound("click"),
                _ => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let text = ctx.palette.engine(EngineColor::Highlight);
        buf.set(
            1,
            0,
            Cell::new('M', text, ctx.palette.engine(EngineColor::Panel)),
        );
    }

    fn is_overlay(&self) -> bool {
        true
    }
}

/// The layout picker: Up and Down choose a layout, Confirm picks it and
/// closes; nothing cancels it. It draws `P` in the third cell and the
/// chosen layout's name on the second row.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Picker {
    /// The layout the cursor is on: 0 right-handed, 1 left-handed.
    pub focus: usize,
}

impl Picker {
    /// The layouts, in the order shown.
    pub const LAYOUTS: [Layout; 2] = [RIGHT_HANDED, LEFT_HANDED];
}

impl Screen<Toy> for Picker {
    fn name(&self) -> &'static str {
        "picker"
    }

    /// Up and Down choose, Confirm picks.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::CursorUp, Action::CursorDown, Action::Confirm])
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        for action in &input.actions {
            match action {
                Action::CursorUp | Action::CursorDown => self.focus = 1 - self.focus,
                Action::Confirm => {
                    if let Err(e) = ctx.choose_layout(Self::LAYOUTS[self.focus]) {
                        panic!("saving the layout: {e}");
                    }
                    return Transition::Pop;
                }
                _ => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let text = ctx.palette.engine(EngineColor::Text);
        let panel = ctx.palette.engine(EngineColor::Panel);
        buf.set(2, 0, Cell::new('P', text, panel));
        let name = if self.focus == 0 {
            "layout_picker.right_handed"
        } else {
            "layout_picker.left_handed"
        };
        buf.print(0, 1, ctx.text(name), text, panel);
    }

    fn is_overlay(&self) -> bool {
        true
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// A debug tool showing pictures: the [`CARD`] whole at twice its size in
/// the top-left corner, and again half off the right edge, so a snapshot
/// lists one whole and one clipped. Its help line names the Cancel key
/// of the device used last; Cancel closes it.
#[derive(Debug)]
pub struct Gallery;

impl Screen<Toy> for Gallery {
    fn name(&self) -> &'static str {
        "gallery"
    }

    /// Cancel closes it.
    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Cancel])
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.actions.contains(&Action::Cancel) {
            return Transition::Pop;
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let card = ctx.game.card();
        let src = Rect::new(0, 0, 16, 16);
        let right = buf.pixel_bounds().w - 16;
        for dest in [Rect::new(0, 0, 32, 32), Rect::new(right, 0, 32, 32)] {
            buf.add_sprite(Sprite::new(card, src, dest, Layer::Over));
        }
        let text = ctx.palette.engine(EngineColor::Text);
        let panel = ctx.palette.engine(EngineColor::Panel);
        let last = i32::from(buf.height()) - 1;
        buf.print(0, last, &ctx.text_with("gallery.help", &[]), text, panel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `toy/en.ron` is read as a plain map, not through
    /// `english_from_source`, so its texts are checked as messages here
    /// (ADR-0127).
    #[test]
    fn every_english_text_is_a_message() {
        let screens: BTreeMap<String, String> = ron::from_str(SCREENS_ENGLISH).unwrap();
        let toy = ENGLISH
            .iter()
            .map(|&(key, text)| (key.to_owned(), text.to_owned()));
        for (key, text) in screens.into_iter().chain(toy) {
            let parsed = shuyi_assets::message::Message::parse(&text);
            assert!(parsed.is_ok(), "{key}: {parsed:?}");
        }
    }

    /// The overrides tests turn on start as the toy has always been: its
    /// day and night themes, no key caps, the engine's names of keys.
    #[test]
    fn the_overrides_start_as_the_toy_and_each_changes_its_own() {
        let toy = Toy::new();
        assert_eq!(toy.theme_def(Theme::Day), Some(&toy.day));
        assert_eq!(toy.theme_def(Theme::Night), Some(&toy.night));
        assert_eq!(toy.key_caps(), None);
        let keymap = crate::input::Keymap::layout_picker(toy.keymap_def());
        let keys = HelpKeys::new(&keymap, crate::input::Device::Keyboard);
        for name in ["Confirm", "Move", "nothing"] {
            assert_eq!(
                toy.key_text(name, keys),
                crate::text::key_text(name, keys),
                "{name}"
            );
        }
        let mut night = toy.night.clone();
        night.colors.remove("text");
        let changed = Toy::new()
            .with_palette(night.clone())
            .without_themes()
            .with_key_caps(Some(KeyCapStyle::default()))
            .with_key_text(|_, _| Some("a key".to_owned()));
        assert_eq!(changed.palette_def(), &night);
        assert_eq!(changed.theme_def(Theme::Day), None);
        assert_eq!(changed.key_caps(), Some(KeyCapStyle::default()));
        assert_eq!(changed.key_text("Confirm", keys).as_deref(), Some("a key"));
    }
}
