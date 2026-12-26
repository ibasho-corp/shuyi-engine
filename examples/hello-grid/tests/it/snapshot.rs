//! Pictures of the stage as `cargo shuyi frame-png` paints them, with the
//! game's font and tileset, checked as snapshots: your piece picked up and
//! its path steered, in each look. Review a change with `cargo insta
//! review`; the `.png` beside each `.snap` is the picture.

use hello_grid::MapLook;
use hello_grid::tools::{HelloTools, Start};
use shuyi_cli::frame_png;
use shuyi_cli::prelude::{Capture, GameArg, GameTools, Script, Step, encode_png, sheet};

/// The stage in `look`, your piece picked up and steered up and right.
fn picture(look: MapLook) -> Vec<u8> {
    let mut h = Start {
        stage: true,
        look,
        seed: 0,
        preview: false,
    }
    .harness();
    h.keys("Enter Up Right Right");
    let image = hello_grid::tools::picture(&h, 1).unwrap_or_else(|e| panic!("{e}"));
    encode_png(image.width, image.height, &image.rgba).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_stage_in_glyphs() {
    insta::assert_binary_snapshot!("stage_glyphs.png", picture(MapLook::Glyphs));
}

#[test]
fn the_stage_in_tiles() {
    insta::assert_binary_snapshot!("stage_tiles.png", picture(MapLook::Tiles));
}

/// Your piece picked up, steered up and right and sent, as 8 frames 3
/// frames apart (`frame-png --every 0.05 --count 8 --columns 4`): it on
/// its way, each frame under its time.
#[test]
fn the_walk_as_a_sheet() {
    let script = Script::new(vec![Step::Keys("Enter Up Right Right Enter".to_owned())]);
    let options = [GameArg {
        flag: "--stage".to_owned(),
        value: None,
    }];
    let capture = Capture::new(8).and_then(|c| c.every(3)).unwrap();
    let shots = HelloTools.frames(&options, &script, None, capture).unwrap();
    assert!(shots.iter().all(|shot| shot.shows == "stage"));
    let sheet = sheet::build(&shots, capture.every, Some(4)).unwrap();
    let png = encode_png(sheet.width, sheet.height, &sheet.rgba).unwrap();
    insta::assert_binary_snapshot!("walk_sheet.png", png);
}

#[test]
fn the_title_and_the_end_as_text() {
    let h = crate::title(0);
    insta::assert_snapshot!("title", h.snapshot());
    assert_eq!(crate::title_on("desktop", 0).snapshot(), h.snapshot());
    // On the web, where the tab closes the game, the menu has no Quit.
    insta::assert_snapshot!("title_web", crate::title_on("web", 0).snapshot());
    let mut h = crate::title(7);
    h.keys("Enter Backspace");
    crate::play_out(&mut h, crate::to_the_goal);
    insta::assert_snapshot!("end", h.snapshot());
}

#[test]
fn frame_png_paints_what_the_harness_shows() {
    let script = Script::new(vec![Step::Keys("Enter Up Right Right".to_owned())]);
    let options = [GameArg {
        flag: "--stage".to_owned(),
        value: None,
    }];
    let shot = HelloTools.frame(&options, &script, None).unwrap();
    assert_eq!(shot.shows, "stage");
    let png = encode_png(shot.image.width, shot.image.height, &shot.image.rgba).unwrap();
    assert_eq!(png, picture(MapLook::Glyphs));
    // Twice the size with a scale of 2; the game's options are checked.
    let big = HelloTools.frame(&options, &script, Some(2)).unwrap();
    assert_eq!((big.image.width, big.image.height), (768, 768));
    let seed = |value: &str| GameArg {
        flag: "--seed".to_owned(),
        value: Some(value.to_owned()),
    };
    assert!(HelloTools.frame(&[seed("x")], &script, None).is_err());
    assert!(
        HelloTools
            .frame(&[seed("3")], &Script::default(), None)
            .is_ok()
    );
    let unknown = GameArg {
        flag: "--light".to_owned(),
        value: None,
    };
    assert!(HelloTools.frame(&[unknown], &script, None).is_err());
    assert_eq!(HelloTools.frame_options().len(), 4);
    let usage = frame_png::usage("cargo shuyi", HelloTools.frame_options(), "");
    assert!(usage.contains("--tiles"), "{usage}");
    assert!(usage.contains("--preview"), "{usage}");
    let lang = HelloTools.lang().unwrap();
    assert_eq!(lang.lang.source_text("title.name"), Some("Hello, Grid"));
}
