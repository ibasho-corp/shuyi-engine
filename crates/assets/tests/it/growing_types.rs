//! The file types, inputs and views a game builds, moved under ADR-0039
//! before the first release (ticket 3902, ADR-0195), built from outside the
//! crate as a game builds them: through their constructors and `with_`
//! methods, with a `_` arm on each enum a game matches.

use std::collections::{BTreeMap, BTreeSet};

use shuyi_assets::bitmap::convert::{Lines as ArtLines, Method};
use shuyi_assets::credits::{CreditEntry, CreditGroup, Credits, Places};
use shuyi_assets::dialogue::{
    ChoiceOption, LineId, Lines as StepLines, MusicLine, NoDirective, PartLines, Scene, Step,
};
use shuyi_assets::font::CellWidths;
use shuyi_assets::grid_map::{GridMap, Legend, MapLook};
use shuyi_assets::image::ImageRect;
use shuyi_assets::keymap::{ChordDef, CrankDef, RepeatDef};
use shuyi_assets::lang::{LangFile, PackSources};
use shuyi_assets::lighting::{Light, Lighting};
use shuyi_assets::names::Names;
use shuyi_assets::onebit::{Base, Pattern, PatternMapDef, RolePatterns};
use shuyi_assets::palette::PaletteDef;
use shuyi_assets::tileset::{CornerLayer, Layer, MIXES, TileLayer};
use shuyi_assets::tip::{TipLimits, TipRules, TipTable, from_source};
use shuyi_assets::voice::{MadeBy, VoiceClip, VoiceManifest};
use shuyi_core::{Grid, Pos, TerrainId};

/// A game's key repeat, in a `const` item as a game writes it.
const REPEAT: RepeatDef = RepeatDef::DEFAULT.with_delay_ms(170).with_interval_ms(40);

/// A game's tip box, in a `const` item.
const LIMITS: TipLimits = TipLimits::new(12, 2).with_title_chars(6).with_how_lines(1);

/// A picture style's dark lines and the style, in `const` items as a
/// game's picture tool writes them.
const LINES: ArtLines = ArtLines::darker_by(0.3).with_dark(0.15);
const STYLE: Method = Method::BAYER
    .with_curve(0.8)
    .with_stretch(0.0)
    .with_levels(5)
    .with_lines(LINES);

/// A rectangle of the tileset's image, `n` pixels in from its corner.
const fn rect(n: u32) -> ImageRect {
    ImageRect {
        x: n,
        y: n,
        w: 16,
        h: 16,
    }
}

#[test]
fn the_keymap_settings_are_built_through_their_constructors() {
    assert_eq!(ChordDef::new(120).window_ms, 120);
    assert_eq!(ChordDef::new(80), ChordDef::default());
    assert_eq!(CrankDef::new(30).notch_degrees, 30);
    assert_eq!(CrankDef::new(45), CrankDef::default());

    assert_eq!((REPEAT.delay_ms, REPEAT.interval_ms), (170, 40));
    assert_eq!(RepeatDef::DEFAULT, RepeatDef::default());
    assert_eq!(
        (RepeatDef::DEFAULT.delay_ms, RepeatDef::DEFAULT.interval_ms),
        (300, 55)
    );
}

#[test]
fn the_look_files_are_built_through_their_constructors() {
    let lights = Lighting::new(BTreeMap::from([(
        "dusk".to_owned(),
        Light::new(0.3, [1.0, 0.8, 0.6]),
    )]));
    assert_eq!(lights.get("dusk"), Some(Light::new(0.3, [1.0, 0.8, 0.6])));
    assert_eq!(lights.names(), "\"dusk\"");

    let palette = PaletteDef::new(BTreeMap::from([("ink".to_owned(), [200, 0, 0])]));
    assert_eq!(palette.get("ink"), Some([200, 0, 0]));

    let black = RolePatterns::of(Pattern::new(Base::Black));
    let map = PatternMapDef::new(BTreeMap::from([("ink".to_owned(), black)]));
    assert_eq!(map.get("ink"), Some(&black));
    assert!(map.distinct.is_empty() && map.text.is_empty());
}

#[test]
fn a_tile_layer_is_built_through_its_constructor_and_its_sides_added() {
    let plain = TileLayer::new(BTreeSet::from([TerrainId(2)]), rect(0));
    assert_eq!(plain.of, BTreeSet::from([TerrainId(2)]));
    assert!(plain.beside.is_empty() && plain.sides.iter().all(Option::is_none));
    assert_eq!(plain.picture(0b0101), rect(0));

    let mut sides = [None; MIXES];
    sides[0b0101] = Some(rect(16));
    let bridge = plain.with_sides(BTreeSet::from([TerrainId(1)]), sides);
    assert_eq!(bridge.beside, BTreeSet::from([TerrainId(1)]));
    assert_eq!(bridge.tile, rect(0));
    assert_eq!(
        (bridge.picture(0b0101), bridge.picture(0b1010)),
        (rect(16), rect(0))
    );
}

#[test]
fn the_files_a_loader_reads_are_built_through_their_constructors() {
    let file = LangFile::new("en/ui.ron", Some("[]"));
    assert_eq!((file.path, file.source), ("en/ui.ron", Some("[]")));

    let places = Places::new("base/audio/audio.ron", "private");
    assert_eq!(
        (places.audio_manifest, places.private_root),
        ("base/audio/audio.ron", "private")
    );

    let info = ("xx/lang.ron", r#"(name: "Xx", made_by: Machine)"#);
    let bare = PackSources::new(info, ("xx/ui.ron", "[]"));
    assert_eq!((bare.info, bare.ui.0), (info, "xx/ui.ron"));
    assert!(bare.data.is_none() && bare.dialogue.is_empty());
    let full = bare
        .with_data(("xx/data.ron", "[]"))
        .with_dialogue(vec![("xx/dialogue/a.ron", "[]")]);
    assert_eq!(full.data, Some(("xx/data.ron", "[]")));
    assert_eq!(full.dialogue, [("xx/dialogue/a.ron", "[]")]);
}

#[test]
fn a_scene_and_its_replies_are_built_through_their_constructors() {
    let said: Step = Step::Caption {
        text: "Dawn.".into(),
    };
    let reply = ChoiceOption::new("wry", "Sure.", vec![said.clone()]);
    assert_eq!(
        (reply.tone.as_str(), reply.text.as_str(), reply.steps.len()),
        ("wry", "Sure.", 1)
    );
    assert_eq!(
        reply.line,
        ChoiceOption::<NoDirective>::new("", "", Vec::new()).line
    );
    let named = reply.clone().with_line(LineId::new("gate_wry"));
    assert_eq!(
        (&named.line, &named.text),
        (&LineId::new("gate_wry"), &reply.text)
    );

    let scene = Scene::new(
        "gate",
        vec![
            said,
            Step::Choice {
                options: vec![reply],
            },
        ],
    );
    assert_eq!((scene.id.as_str(), scene.steps.len()), ("gate", 2));

    let at = StepLines::new(vec![3], Vec::new());
    let part = PartLines::new(7, at.clone());
    assert_eq!((part.line, part.lines.steps.as_slice()), (7, &[3][..]));
    let block = StepLines::new(vec![2, 4], vec![vec![part]]);
    assert_eq!(block.blocks[0][0].lines, at);
}

#[test]
fn names_credits_and_voices_are_built_through_their_constructors() {
    let names = Names::new(BTreeMap::from([(
        "place.gate".to_owned(),
        "the Gate".to_owned(),
    )]));
    assert_eq!(names.get("place.gate"), Some("the Gate"));

    let song = CreditEntry::new(
        CreditGroup::Music,
        "Dawn",
        "Ann",
        "CC0-1.0",
        "https://example.org",
    );
    assert_eq!(
        (song.group, song.title.as_str(), song.author.as_str()),
        (CreditGroup::Music, "Dawn", "Ann")
    );
    assert_eq!(
        (song.license.as_str(), song.source.as_str()),
        ("CC0-1.0", "https://example.org")
    );
    let credits = Credits::new(vec![song.clone()]);
    assert_eq!(
        credits.in_group(CreditGroup::Music).collect::<Vec<_>>(),
        [&song]
    );

    let clip = VoiceClip::new(
        LineId::new("gate_1"),
        (),
        "Halt.",
        Some("stern".to_owned()),
        "guard",
        MadeBy::Recorded {
            actor: "Ann".to_owned(),
        },
    );
    assert_eq!(
        (
            clip.spoken.as_str(),
            clip.direction.as_deref(),
            clip.voice.as_str()
        ),
        ("Halt.", Some("stern"), "guard")
    );
    assert_eq!(clip.line, LineId::new("gate_1"));
    let manifest = VoiceManifest::new(vec![clip.clone()]);
    assert_eq!(manifest.clips, [clip]);
}

#[test]
fn a_grid_map_is_built_through_its_constructor() {
    let tiles = Grid::filled(2, 1, TerrainId(0));
    let features = BTreeMap::from([(Pos::new(1, 0), 'c')]);
    let map = GridMap::new("Field", tiles.clone(), features.clone());
    assert_eq!(
        (map.name.as_str(), &map.tiles, &map.features),
        ("Field", &tiles, &features)
    );
    assert_eq!(
        (map.legend.clone(), map.look.clone()),
        (Legend::default(), MapLook::default())
    );

    let mut legend = Legend::default();
    legend.names.insert('.', "grass".to_owned());
    legend.terrains.insert('.', TerrainId(0));
    let mut look = MapLook::default();
    look.light = "dusk".to_owned();
    let drawn = map.with_legend(legend.clone()).with_look(look.clone());
    assert_eq!((drawn.legend, drawn.look), (legend, look));
}

#[test]
fn tips_are_built_through_their_constructors() {
    assert_eq!(
        (
            LIMITS.line_chars,
            LIMITS.text_lines,
            LIMITS.title_chars,
            LIMITS.how_lines
        ),
        (12, 2, 6, 1)
    );
    let bare = TipLimits::new(12, 2);
    assert_eq!((bare.title_chars, bare.how_lines), (12, 0));

    let rules = TipRules::new(LIMITS, &CellWidths::NARROW, &|_| true, &|_| None, "calm");
    assert_eq!((rules.limits, rules.default_face), (LIMITS, "calm"));
    assert!((rules.placeholder)("Jump") && (rules.face_problem)("sad").is_none());
    let source = r#"(tips: [(id: "jump", trigger: "jumped", title: "Jump", text: "Up.")])"#;
    let table = from_source::<String>("tips.ron", source, &rules).unwrap();
    let built = TipTable::new(table.tips.clone());
    assert_eq!(built.tips.len(), 1);
    assert_eq!(built, table);
}

#[test]
fn a_picture_method_is_built_in_a_const_from_bayer() {
    assert_eq!((LINES.contrast, LINES.dark), (0.3, 0.15));
    assert_eq!(ArtLines::darker_by(0.3).dark, 0.0);
    assert_eq!(
        (STYLE.curve, STYLE.stretch, STYLE.levels, STYLE.lines),
        (0.8, 0.0, 5, Some(LINES))
    );
}

/// The key of a group's heading, as a credits screen writes it.
fn heading(group: CreditGroup) -> &'static str {
    match group {
        CreditGroup::Music => "credits.group.music",
        CreditGroup::Art => "credits.group.art",
        _ => "credits.group.other",
    }
}

#[test]
fn a_game_matches_the_moved_enums_with_a_wildcard_arm() {
    assert_eq!(heading(CreditGroup::Music), "credits.group.music");
    assert_eq!(heading(CreditGroup::Fonts), "credits.group.other");

    let music = |line: Option<&MusicLine>| match line {
        Some(MusicLine::Cue(cue)) => cue.clone(),
        Some(MusicLine::Stop) => "stop".to_owned(),
        Some(_) | None => String::new(),
    };
    assert_eq!(music(Some(&MusicLine::Cue("dawn".into()))), "dawn");
    assert_eq!(music(Some(&MusicLine::Stop)), "stop");

    let kind = |layer: &Layer| match layer {
        Layer::Corners(_) => "corners",
        Layer::Tiles(_) => "tiles",
        _ => "newer",
    };
    let shore = Layer::Corners(CornerLayer::new(BTreeSet::new(), [None; MIXES]));
    let bridge = Layer::Tiles(TileLayer::new(BTreeSet::new(), rect(0)));
    assert_eq!((kind(&shore), kind(&bridge)), ("corners", "tiles"));
}
