use super::*;
use crate::atlas::tests::png_of;
use crate::bundle::Layer;
use crate::image::{ImageId, ImageTable};
use crate::pack::{Bake, Pack};

/// A `w` × `h` picture whose pixels all differ, some see-through.
fn marked(w: u32, h: u32) -> Image {
    let mut image = Image::filled(w, h, [0; 4]);
    for y in 0..h {
        for x in 0..w {
            let byte = |v: u32| u8::try_from(v % 251).unwrap();
            let alpha = if (x + y) % 7 == 0 { 0 } else { byte(100 + x) };
            image.set_pixel(x, y, [byte(3 * x), byte(5 * y), byte(x * y), alpha]);
        }
    }
    image
}

/// A bundle of `files`.
fn bundle(mut files: Vec<(&str, Vec<u8>)>) -> Bundle {
    // A table layer's paths are in order.
    files.sort_by(|a, b| a.0.cmp(b.0));
    let files: Vec<(&'static str, &'static [u8])> = files
        .into_iter()
        .map(|(path, bytes)| {
            (
                &*Box::leak(path.to_owned().into_boxed_str()),
                &*Box::leak(bytes.into_boxed_slice()),
            )
        })
        .collect();
    Bundle::new(vec![Layer::table(
        "base",
        Box::leak(files.into_boxed_slice()),
    )])
}

/// The bundle of the pack `bytes`.
fn packed(bytes: &'static [u8]) -> Bundle {
    Bundle::new(vec![Pack::open(bytes, "t").unwrap().into_layer("pack")])
}

/// A 64 × 64 and a 64 × 32 picture, each listing sizes.
fn pictures() -> Bundle {
    bundle(vec![
        ("images/gem.png", png_of(&marked(64, 64))),
        ("images/gem.png.meta", b"(sizes: (px: [32, 16]))".to_vec()),
        ("images/wide.png", png_of(&marked(64, 32))),
        ("images/wide.png.meta", b"(sizes: (px: [32]))".to_vec()),
        ("images/plain.png", png_of(&marked(8, 8))),
    ])
}

#[test]
fn the_filter_takes_the_mean_of_each_rectangle() {
    // 2 × 2 into one: the see-through pixel adds no colour.
    let board = [
        [255, 0, 0, 255],
        [0, 255, 0, 0],
        [0, 0, 255, 255],
        [9, 9, 9, 0],
    ];
    assert_eq!(
        downscale(2, 2, board.as_flattened(), (1, 1)),
        [128, 0, 128, 128]
    );
    // An odd side: 3 into 2 is the first pixel, then the other two.
    let row = [[10, 0, 0, 255], [20, 0, 0, 255], [41, 0, 0, 255]];
    assert_eq!(
        downscale(3, 1, row.as_flattened(), (2, 1)),
        [10, 0, 0, 255, 31, 0, 0, 255]
    );
    // Short of its size, a picture reads as nothing, never a panic.
    assert_eq!(downscale(2, 2, &[], (1, 1)), [0; 4]);
}

#[test]
fn a_side_made_longer_repeats_each_pixel() {
    // The window icon may ask for more than the picture has: a rectangle
    // narrower than a pixel is that pixel.
    let (a, b) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    let got = downscale(2, 1, &[a, b].concat(), (4, 1));
    assert_eq!(got, [a, a, b, b].concat());
}

#[test]
fn a_made_size_keeps_the_shape() {
    let made = |w, h, side| made_info(ImageInfo::new(w, h), side);
    assert_eq!(made(64, 32, 32), ImageInfo::new(32, 16));
    assert_eq!(made(32, 64, 32), ImageInfo::new(16, 32));
    assert_eq!(made(64, 64, 16), ImageInfo::new(16, 16));
    // Half a pixel rounds up, and no side is 0.
    assert_eq!(made(64, 33, 32), ImageInfo::new(32, 17));
    assert_eq!(made(4096, 1, 16), ImageInfo::new(16, 1));
}

#[test]
fn the_pick_is_the_smallest_size_not_under_the_rectangle() {
    let sizes = [32, 16];
    let picked = |dest| pick(&sizes, 64, dest);
    assert_eq!(picked(0), Some(16));
    assert_eq!(picked(16), Some(16));
    assert_eq!(picked(17), Some(32));
    assert_eq!(picked(20), Some(32));
    assert_eq!(picked(32), Some(32));
    assert_eq!(picked(33), None);
    assert_eq!(picked(64), None);
    assert_eq!(picked(128), None);
    assert_eq!(pick(&[], 64, 16), None);
    // A size the picture no longer is over, saved smaller, is left.
    assert_eq!(pick(&sizes, 32, 20), None);
}

#[test]
fn the_table_reads_each_picture_s_sizes() {
    let table = ImageTable::load(&pictures(), &[]).unwrap();
    let loaded = table.clone();
    let id = |path| loaded.id(path).unwrap();
    assert_eq!(table.sizes(id("images/gem.png")), [16, 32]);
    assert_eq!(table.sizes(id("images/plain.png")), [0_u32; 0]);
    assert_eq!(table.size_for(id("images/gem.png"), 20), Some(32));
    assert_eq!(table.size_for(id("images/gem.png"), 64), None);
    assert_eq!(table.size_for(id("images/plain.png"), 4), None);
    let formats = Formats::standard();
    assert_eq!(ImageTable::load_with(&pictures(), &formats, &[]), Ok(table));
    assert_eq!(formats.check_import_settings(&pictures()), []);
    // An id of another table's picture.
    let other: ImageId = id("images/gem.png");
    assert_eq!(ImageTable::default().size_for(other, 4), None);
}

#[test]
fn a_table_built_by_hand_takes_sizes() {
    let table = ImageTable::new([("a.png", ImageInfo::new(64, 32))].into())
        .with_sizes("a.png", [64, 16, 0, 32, 16])
        .with_sizes("b.png", [8]);
    let a = table.id("a.png").unwrap();
    assert_eq!(table.sizes(a), [16, 32]);
    let none = table.clone().with_sizes("a.png", [64]);
    assert_eq!(none, table, "nothing under the picture: nothing changes");
}

#[test]
fn a_size_not_under_the_picture_is_an_error_naming_the_file() {
    let files = bundle(vec![
        ("images/_folder.meta", b"(sizes: (px: [16]))".to_vec()),
        ("images/small.png", png_of(&marked(16, 8))),
        ("images/fine.png", png_of(&marked(17, 8))),
    ]);
    let messages = |errors: Vec<ContentError>| crate::error::messages(&errors);
    let want = "base/images/small.png: sizes: 16 isn't smaller than the picture, 16×8 px";
    let table = ImageTable::load(&files, &[]).unwrap_err();
    assert_eq!(messages(table), [want]);
    let baked = Bake::new("t").bake(&Formats::standard(), &files, None);
    assert_eq!(messages(baked.unwrap_err()), [want]);
    assert_eq!(
        SizesSettings::new(vec![0]).checked(ImageInfo::new(8, 8)),
        Err("sizes: a size is greater than 0".to_owned())
    );
}

#[test]
fn a_broken_folder_settings_file_is_said_once() {
    let files = bundle(vec![
        ("images/_folder.meta", b"(sizes: (px: 16))".to_vec()),
        ("images/a.png", png_of(&marked(32, 32))),
        ("images/b.png", png_of(&marked(32, 32))),
    ]);
    assert_eq!(ImageTable::load(&files, &[]).unwrap_err().len(), 1);
}

#[test]
fn a_made_size_is_read_only_if_made_from_these_bytes() {
    let picture = marked(8, 8);
    let source = png_of(&picture);
    let packed = encode(&source, &Image::filled(4, 4, [1, 2, 3, 4]));
    let take = |source: &[u8], packed: Option<&[u8]>, side| {
        made(source, packed, side, || Ok::<_, ()>(picture.clone())).unwrap()
    };
    assert_eq!(
        take(&source, Some(&packed), 4).rgba,
        [1, 2, 3, 4].repeat(16)
    );
    let remade = of(&picture, 4);
    assert_eq!(take(&source, None, 4), remade);
    // Of another source, of another side, cut short, or not one at all.
    assert_eq!(take(b"other", Some(&packed), 4), remade);
    assert_eq!(take(&source, Some(&packed), 2), of(&picture, 2));
    for end in 0..packed.len() {
        assert_eq!(take(&source, Some(&packed[..end]), 4), remade, "{end}");
    }
    assert_eq!(made(&source, None, 4, || Err::<Image, _>("no")), Err("no"));
}

#[test]
fn a_pack_holds_the_sizes_and_checks_them() {
    let formats = Formats::standard();
    let source = pictures();
    let bake = Bake::new("t");
    let baked = bake.bake(&formats, &source, None).unwrap();
    let listed: Vec<(&str, usize)> = baked
        .files
        .iter()
        .filter(|file| file.kinds == ["picture size"])
        .map(|file| (file.path.as_str(), file.source))
        .collect();
    assert_eq!(
        listed,
        [
            ("images/gem.png@16", 0),
            ("images/gem.png@32", 0),
            ("images/wide.png@32", 0),
        ]
    );
    let bytes: &'static [u8] = baked.bytes.leak();
    let pack = packed(bytes);
    assert_eq!(bake.check(&formats, &source, &pack), []);
    // The packed size is the filter's output for the source.
    let picture = marked(64, 64);
    let read = pack.bytes("images/gem.png@32").unwrap();
    let gem = pack.bytes("images/gem.png").unwrap();
    let got = made(&gem, Some(&read), 32, || Err::<Image, _>("unread")).unwrap();
    assert_eq!(got.rgba, downscale(64, 64, &picture.rgba, (32, 32)));
    assert_eq!((got.width, got.height), (32, 32));
    let wide = pack.bytes("images/wide.png@32").unwrap();
    let from = pack.bytes("images/wide.png").unwrap();
    let wide = made(&from, Some(&wide), 32, || Err::<Image, _>("unread")).unwrap();
    assert_eq!((wide.width, wide.height), (32, 16));
}

#[test]
fn a_file_where_a_made_size_goes_stops_the_bake() {
    let files = bundle(vec![
        ("images/gem.png", png_of(&marked(64, 64))),
        ("images/gem.png.meta", b"(sizes: (px: [32, 16]))".to_vec()),
        ("images/gem.png@16", b"mine".to_vec()),
        ("images/gem.png@32", b"mine too".to_vec()),
    ]);
    let baked = Bake::new("t").bake(&Formats::standard(), &files, None);
    let want = |side: u32| {
        format!(
            "base/images/gem.png@{side}: the pack puts a smaller size of \
             base/images/gem.png at this path: rename this file"
        )
    };
    let said = crate::error::messages(&baked.unwrap_err());
    assert_eq!(said, [want(16), want(32)]);
}

#[test]
fn check_finds_a_made_size_the_sources_don_t_give() {
    let formats = Formats::standard();
    let bake = Bake::new("t");
    let baked = bake.bake(&formats, &pictures(), None).unwrap();
    let pack = packed(baked.bytes.leak());
    // The same pictures with other sizes listed.
    let source = bundle(vec![
        ("images/gem.png", png_of(&marked(64, 64))),
        ("images/gem.png.meta", b"(sizes: (px: [32, 8]))".to_vec()),
        ("images/wide.png", png_of(&marked(64, 32))),
        ("images/wide.png.meta", b"(sizes: (px: [32]))".to_vec()),
        ("images/plain.png", png_of(&marked(8, 8))),
    ]);
    let messages = crate::error::messages(&bake.check(&formats, &source, &pack));
    assert_eq!(
        messages,
        [
            "pack/images/gem.png.meta: the pack's copy differs from the file",
            "pack/images/gem.png@8: the pack's picture size isn't what its source gives",
            "pack/images/gem.png@16: the pack has this file and the sources don't",
        ]
    );
}

#[test]
fn golden_made_sizes() {
    let mut golden = crate::golden!("tests/golden/sizes.ron");
    let hash = |bytes: &[u8]| {
        let mut hash = Hasher::new();
        hash.sized(bytes);
        format!("{:016x}", hash.finish())
    };
    let picture = marked(64, 33);
    for side in [1, 16, 31, 32, 63] {
        let made = of(&picture, side);
        golden.check(format!("64x33 at {side:02}"), hash(&made.rgba));
    }
    golden.assert();
}
