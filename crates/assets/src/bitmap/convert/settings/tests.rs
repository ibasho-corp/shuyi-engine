//! The `convert` section's tests: what it reads, the methods it stands
//! for, the picture it makes, and the golden one.
use shuyi_core::state_hash;

use super::*;
use crate::Formats;
use crate::bitmap::dither::tests::{fixtures, png_of};
use crate::bitmap::{Bitmap, OneBitPicture};
use crate::format::builtin_tests::bundle;
use crate::golden::Golden;

fn read(text: &str) -> Result<ConvertSettings, String> {
    ::ron::from_str(text).map_err(|e| e.to_string())
}

/// The settings `text` reads as, which it must.
fn settings(text: &str) -> ConvertSettings {
    read(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[test]
fn every_field_has_a_default_and_a_typo_is_refused() {
    let off = settings("()");
    assert_eq!(off, ConvertSettings::default());
    assert_eq!((off.scale, off.lift, off.rim), ((1, 1), None, 0));
    assert!(!off.is_on());
    let on = settings("(styles: [()], lift: Some(()))");
    assert!(on.is_on());
    assert_eq!(on.styles, [ConvertStyle::new("")]);
    assert_eq!(on.methods(), [Method::BAYER]);
    // The default lift leaves a picture as it is.
    let as_is = ConvertLift::default();
    let every: Vec<u8> = (0..=255).collect();
    assert_eq!(on.lift, Some(as_is));
    assert_eq!(lift(&every, as_is.scale, as_is.floor), every);
    let lined = settings("(styles: [(name: \"l\", lines: Some(()))])");
    let dark = Lines::darker_by(0.3).with_dark(0.15);
    assert_eq!(lined.methods(), [Method::BAYER.with_lines(dark)]);
    for typo in [
        "(scales: (2, 1))",
        "(styles: [(title: \"a\")])",
        "(lift: Some((level: 3)))",
        "(styles: [(lines: Some((black: 3)))])",
        // Whole numbers only.
        "(styles: [(curve: 0.8)])",
    ] {
        assert!(read(typo).is_err(), "{typo}");
    }
}

#[test]
fn thousandths_are_the_numbers_a_method_is_written_with() {
    let made = settings(
        "(styles: [(name: \"g\", curve: 800, stretch: 30, levels: 4, \
         lines: Some((contrast: 300, dark: 150)))])",
    );
    // Equal, not near: each is the `f32` its literal is.
    let method = Method {
        curve: 0.8,
        stretch: 0.03,
        levels: 4,
        lines: Some(Lines {
            contrast: 0.3,
            dark: 0.15,
        }),
    };
    assert_eq!(made.methods(), [method]);
}

#[test]
fn a_picture_is_lifted_then_converted_then_rimmed() {
    // A black pixel in the middle of a see-through 5 × 5.
    let mut rgba = vec![0; 5 * 5 * 4];
    rgba[12 * 4 + 3] = 255;
    let plain = settings("(styles: [(stretch: 0)])");
    let made = plain.make(5, 5, &rgba).unwrap_or_default();
    let bitmap = Bitmap::parse(&made).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(bitmap.pixel(0, 2, 2), Some(false));
    assert_eq!(bitmap.pixel(0, 2, 1), None);
    // Lifted to white, enlarged twice, and a rim of a pixel of the
    // enlarged picture.
    let all = settings(
        "(scale: (2, 1), styles: [(stretch: 0)], lift: Some((scale: 0, floor: 255)), rim: 1)",
    );
    let made = all.make(5, 5, &rgba).unwrap_or_default();
    let bitmap = Bitmap::parse(&made).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((bitmap.width(), bitmap.height()), (10, 10));
    assert_eq!(bitmap.source_size(), (5, 5));
    assert_eq!(bitmap.pixel(0, 4, 4), Some(true));
    assert_eq!(bitmap.pixel(0, 3, 4), Some(true));
    assert_eq!(bitmap.pixel(0, 2, 4), None);
}

#[test]
fn what_cannot_be_made_is_an_error() {
    let on = settings("(styles: [()])");
    let error = |s: &ConvertSettings, w, h, rgba: &[u8]| s.make(w, h, rgba).err();
    let short = error(&on, 2, 1, &[0; 4]).unwrap_or_default();
    assert_eq!(short, "a 2×1 px picture can't be made of 4 bytes of pixels");
    assert!(error(&settings("()"), 1, 1, &[0; 4]).is_some());
    for scale in ["(0, 1)", "(1, 0)"] {
        let bad = settings(&format!("(scale: {scale}, styles: [()])"));
        assert!(error(&bad, 1, 1, &[0; 4]).is_some(), "{scale}");
    }
    // Refused by its size, before any of it is made.
    let huge = settings("(scale: (4000000000, 1), styles: [()])");
    let says = error(&huge, 4096, 4096, &[]).unwrap_or_default();
    assert!(says.contains("over the 16 MiB"), "{says}");
}

#[test]
fn a_scale_may_fill_the_largest_file_and_no_more() {
    let fits = |text: &str, w, h| settings(text).check_size(w, h).is_ok();
    // 2^27 pixels, a bit each, are 16 MiB.
    let one = "(styles: [()])";
    assert!(fits(one, 16_384, 8_192));
    assert!(!fits(one, 16_385, 8_192));
    let two = "(styles: [(), ()])";
    assert!(fits(two, 16_384, 4_096));
    assert!(!fits(two, 16_384, 4_097));
    let doubled = "(scale: (2, 1), styles: [()])";
    assert!(fits(doubled, 8_192, 4_096));
    assert!(!fits(doubled, 8_192, 4_097));
    let halved = "(scale: (1, 2), styles: [()])";
    assert!(fits(halved, 32_768, 16_384));
    assert!(!fits(halved, 32_770, 16_384));
}

#[test]
fn a_png_is_made_by_the_nearest_convert_section_or_dithered_when_it_is_off() {
    let (_, image) = fixtures().remove(1);
    let png = png_of(&image);
    let folder = "(convert: (scale: (2, 1), styles: [(name: \"a\"), (name: \"b\", curve: 800)]), \
                  onebit: (dither: bayer))";
    let files = bundle(vec![
        ("faces/_folder.meta", folder.into()),
        ("faces/hero.png", png.clone()),
        ("faces/off.png", png.clone()),
        ("faces/off.png.meta", b"(convert: ())".to_vec()),
        ("faces/bad.png", png),
        (
            "faces/bad.png.meta",
            b"(convert: (scale: (0, 1), styles: [()]))".to_vec(),
        ),
    ]);
    let made = |path: &str| Formats::standard().load::<OneBitPicture>(files, path);
    let hero = made("faces/hero.png").unwrap_or_else(|e| panic!("{e:?}"));
    let rgba = Rgba::new(image.width, image.height, &image.rgba);
    let methods = [Method::BAYER, Method::BAYER.with_curve(0.8)];
    let expected = rgba.map(|rgba| convert(&rgba, (2, 1), &methods));
    assert_eq!(Some(Ok(hero.file().to_vec())), expected);
    let bitmap = Bitmap::parse(hero.file()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (bitmap.width(), bitmap.height(), bitmap.styles()),
        (32, 32, 2)
    );
    // Off beside the file: the folder's `onebit` holds.
    let off = made("faces/off.png").unwrap_or_else(|e| panic!("{e:?}"));
    let bayer = crate::bitmap::dither::OneBitSettings::new(crate::bitmap::dither::Dither::Bayer);
    let dithered = crate::bitmap::dither::dither(&image, bayer);
    assert_eq!(Ok(off.into_file()), dithered);
    // An error names the picture.
    let errors = made("faces/bad.png").err().unwrap_or_default();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, "base/faces/bad.png");
}

#[test]
fn a_curve_a_stretch_levels_and_a_broken_scale_give_the_golden_picture() {
    let mut golden: Golden = crate::golden!("tests/golden/convert.ron");
    let made = settings(
        "(scale: (5, 4), styles: [(name: \"a\", curve: 800, levels: 5), (name: \"b\", curve: 1300)])",
    );
    for (name, image) in fixtures() {
        let file = made
            .make(image.width, image.height, &image.rgba)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let hash = state_hash(&file).unwrap_or_else(|e| panic!("{e}"));
        golden.check(name, hash);
    }
    golden.assert();
}
