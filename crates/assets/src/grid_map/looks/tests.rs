//! Tests of a map's look against the lights and the tilesets.

use alloc::collections::BTreeMap;

use super::*;
use crate::image::{ImageId, ImageInfo, ImageRect, ImageTable};
use crate::lighting::Light;

/// The id of the tests' one image.
fn image() -> ImageId {
    ImageTable::new(BTreeMap::from([("props.png", ImageInfo::new(64, 64))]))
        .id("props.png")
        .unwrap()
}

/// A farming game's lights: `noon` and `dusk`.
fn lighting() -> Lighting {
    Lighting::new(BTreeMap::from([
        ("noon".to_owned(), Light::PLAIN),
        ("dusk".to_owned(), Light::PLAIN),
    ]))
}

/// A look with a picture for each of `props`.
fn drawn(props: &[&str]) -> Look {
    let mut look = Look::default();
    for &prop in props {
        let rect = ImageRect::cell((0, 0), (16, 16), (0, 0));
        look.props.insert(prop.to_owned(), rect);
    }
    look
}

fn tileset(own: &[&str]) -> TerrainTiles {
    TerrainTiles::new(image(), (16, 16), drawn(own))
}

/// The map whose header's look is `look`.
fn village(look: &str) -> String {
    format!(
        "(\n  name: \"Village\",\n  legend: {{ '.': \"soil\" }},\n  features: {{ (19, 5): Chest(gold: 5), (1, 1): Door }},\n  look: {look},\n)\n---\n....\n"
    )
}

/// The errors of the one map with look `look`, against `village`'s one
/// tileset, as (line, column, message).
fn check(look: &str, tiles: &TerrainTiles) -> Vec<(u32, u32, String)> {
    let source = village(look);
    check_looks(
        [("maps/village.map", source.as_str())],
        &lighting(),
        &[("village", tiles)],
    )
    .into_iter()
    .map(|e| {
        assert_eq!(e.file, "maps/village.map");
        assert_eq!(e.code, Some(codes::UNKNOWN_NAME));
        (e.line.unwrap(), e.column.unwrap(), e.message)
    })
    .collect()
}

#[test]
fn a_look_the_game_has_gives_no_error() {
    let look = "(light: \"dusk\", props: { (19, 5): \"lamp\" })";
    assert_eq!(check(look, &tileset(&["lamp"])), []);
    assert_eq!(check("()", &tileset(&[])), []);
}

#[test]
fn an_unknown_light_is_reported_at_its_name_listing_the_lights() {
    let message = "look: light \"dsuk\" is not a light; the lights are \"dusk\", \"noon\"";
    assert_eq!(
        check("(light: \"dsuk\")", &tileset(&[])),
        [(5, 17, message.to_owned())]
    );
    let look = MapLook::new(DEFAULT_TILES, "dsuk");
    assert_eq!(look.light_problem(&lighting()), Some(message.to_owned()));
    assert_eq!(MapLook::default().light_problem(&lighting()), None);
    assert_eq!(
        MapLook::default().light_problem(&Lighting::default()),
        Some("look: light \"noon\" is not a light; the lights are none".to_owned())
    );
}

#[test]
fn an_unknown_prop_is_reported_at_its_tile_in_props_listing_the_looks_props() {
    let message = "look: prop \"lamp\" at (19, 5) is not a prop of tileset \"village\"'s look \
                   \"outdoor\" (its props: \"well\")";
    // Both spacings, and `props` over several lines: not the feature at
    // the same tile.
    for (place, column) in [("(19, 5)", 5), ("(19,5)", 5)] {
        let look = format!("(props: {{\n    (0, 0): \"well\",\n    {place}: \"lamp\",\n  }})");
        assert_eq!(
            check(&look, &tileset(&["well"])),
            [(7, column, message.to_owned())],
            "{place}"
        );
    }
}

#[test]
fn prop_problems_gives_each_lacked_name_with_its_tile() {
    let mut look = MapLook::default();
    look.props.insert((2, 0), "lamp".to_owned());
    look.props.insert((1, 3), "well".to_owned());
    look.props.insert((0, 1), "sign".to_owned());
    assert_eq!(
        look.prop_problems(&drawn(&["well"])),
        [
            (
                (0, 1),
                "look: prop \"sign\" at (0, 1) is not a prop of the look (its props: \"well\")"
                    .to_owned()
            ),
            (
                (2, 0),
                "look: prop \"lamp\" at (2, 0) is not a prop of the look (its props: \"well\")"
                    .to_owned()
            ),
        ]
    );
    assert_eq!(look.prop_problems(&drawn(&["lamp", "sign", "well"])), []);
    assert!(
        look.prop_problems(&drawn(&[]))[0]
            .1
            .ends_with("(its props: none)")
    );
}

#[test]
fn a_tileset_is_asked_only_if_it_has_the_maps_look() {
    let look = "(tiles: \"indoor\", props: { (0, 0): \"lamp\" })";
    let mut tiles = tileset(&[]);
    assert_eq!(check(look, &tiles), []);
    tiles.looks.insert("indoor".to_owned(), drawn(&["lamp"]));
    assert_eq!(check(look, &tiles), []);
    tiles.looks.insert("indoor".to_owned(), drawn(&[]));
    assert_eq!(check(look, &tiles).len(), 1);
    // A tileset's look of the default name stands before its own.
    let mut tiles = tileset(&[]);
    tiles
        .looks
        .insert(DEFAULT_TILES.to_owned(), drawn(&["lamp"]));
    assert_eq!(check("(props: { (0, 0): \"lamp\" })", &tiles), []);
}

#[test]
fn a_header_that_does_not_read_is_reported() {
    let errors = check_looks(
        [("maps/broken.map", "(\n  look: 3,\n)\n---\n")],
        &lighting(),
        &[],
    );
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].file, "maps/broken.map");
    assert_eq!(errors[0].line, Some(2));
}
