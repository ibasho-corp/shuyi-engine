//! A corner recipe built in code, from outside the crate: a tool's own
//! data in place of a `.corners.ron` file (ticket 3807).

use shuyi_assets::corners::recipe::{self, Make, Recipe, Tile};
use shuyi_assets::image::{Image, ImageRect};

#[test]
fn a_generated_recipe_built_in_code_makes_its_sheet() {
    let terrain = |path: &str| match path {
        "tiles/terrain.png" => Ok(Image::filled(16, 8, [1, 2, 3, 255])),
        _ => Err("no such file".to_owned()),
    };
    let tile = Tile::new("tiles/terrain.png", ImageRect::cell((1, 0), (8, 8), (0, 0)));
    assert_eq!((tile.at, tile.size), ((8, 0), (8, 8)));
    let make = Make::Generated {
        tile,
        wobble: None,
        rim: None,
    };
    let sheet = Recipe::from_make("art/water", make).sheet(terrain).unwrap();
    let written = recipe::parse(
        "art/water",
        r#"(make: Generated(tile: (image: "tiles/terrain.png", at: (8, 0), size: (8, 8))),
            out: "water.png")"#,
    )
    .unwrap();
    assert_eq!(written.sheet(terrain), Ok(sheet.clone()));
    assert_eq!((sheet.width, sheet.height), (64, 16));
    assert_eq!(sheet.pixel(63, 15), Some([1, 2, 3, 255]));

    // A tile outside its picture names the recipe.
    let outside = Make::Generated {
        tile: Tile::new("tiles/terrain.png", ImageRect::cell((2, 0), (8, 8), (0, 0))),
        wobble: None,
        rim: None,
    };
    let e = Recipe::from_make("art/water", outside).sheet(terrain);
    let want = "art/water:1: the tile, 8×8 pixels at (16, 0), lies outside tiles/terrain.png, \
                16×8 pixels";
    assert_eq!(e, Err(want.to_owned()));
}
