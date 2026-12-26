//! `font-atlas` on a TTF (ticket 3804): its glyphs cut into cells at
//! `--px`, the cell measured or pinned with `--cell`, and a glyph past its
//! cell named.

use super::outline::tests::{GLYPHS, fixture_ttf};
use super::*;
use crate::codec::decode_png;

/// A folder of its own for `name`, made empty, with the fixture TTF in it
/// as `fixture.ttf`.
fn folder(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("shuyi-font-outline-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("fixture.ttf"), fixture_ttf()).unwrap();
    dir
}

/// `font`'s glyph `c` as rows of `#` and `.`, its cell's width each.
fn cell(font: &BitmapFont, c: char) -> Vec<String> {
    let w = usize::try_from(font.cell_w).unwrap();
    font.glyphs[&c]
        .chunks(w)
        .map(|row| row.iter().map(|&on| if on { '#' } else { '.' }).collect())
        .collect()
}

/// What the fixture's glyph `c` looks like in a `w × h` cell, cut at its
/// edges.
fn in_a_cell(c: char, w: usize, h: usize) -> Vec<String> {
    let rows = GLYPHS.iter().find(|g| g.0 == c).unwrap().2;
    (0..h)
        .map(|y| {
            let row = rows.get(y).copied().unwrap_or("");
            (0..w)
                .map(|x| {
                    if row.as_bytes().get(x) == Some(&b'#') {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_ttfs_cell_is_its_widest_advance_by_its_line() {
    let dir = folder("measured");
    let wants = |c: char| AtlasChars::default().wants(c);
    let size = OutlineSize::new(8);
    let (font, cut) = read_any(&dir.join("fixture.ttf"), Some(size), &wants).unwrap();
    assert_eq!((font.cell_w, font.cell_h), (11, 8));
    assert_eq!(cut, Vec::<char>::new());
    assert_eq!(font.glyphs.keys().collect::<String>(), " ,?ABW");
    for c in [',', '?', 'A', 'B', 'W'] {
        assert_eq!(cell(&font, c), in_a_cell(c, 11, 8), "{c}");
    }
    assert!(font.glyphs[&' '].iter().all(|&on| !on));
    // The glyphs `wants` keeps decide the cell: without `W`, 6 wide.
    let narrow = |c: char| wants(c) && c != 'W';
    let (font, _) = read_any(&dir.join("fixture.ttf"), Some(size), &narrow).unwrap();
    assert_eq!((font.cell_w, font.cell_h), (6, 8));
    // The text's characters widen it: `Ж` is 8 wide.
    let text = |c: char| narrow(c) || c == 'Ж';
    let (font, _) = read_any(&dir.join("fixture.ttf"), Some(size), &text).unwrap();
    assert_eq!((font.cell_w, font.cell_h), (8, 8));
    assert_eq!(cell(&font, 'Ж'), in_a_cell('Ж', 8, 8));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_pinned_cell_cuts_a_glyph_past_it_and_names_it() {
    let dir = folder("pinned");
    let size = OutlineSize::new(8).with_cell((8, 8));
    let (font, cut) = read_any(&dir.join("fixture.ttf"), Some(size), &|_| true).unwrap();
    assert_eq!((font.cell_w, font.cell_h), (8, 8));
    assert_eq!(cut, vec!['W']);
    assert_eq!(cell(&font, 'W'), in_a_cell('W', 8, 8));
    assert_eq!(cell(&font, 'A'), in_a_cell('A', 8, 8));
    // Too short a cell cuts the comma's tail below the baseline.
    let short = OutlineSize::new(8).with_cell((11, 7));
    let (_, cut) = read_any(&dir.join("fixture.ttf"), Some(short), &|_| true).unwrap();
    assert_eq!(cut, vec![',']);
    // A cell past the atlas's picture is refused before any is made.
    for (cell, said) in [
        (
            (u32::MAX, u32::MAX),
            "cells of 4294967295×4294967295 pixels",
        ),
        ((129, 8), "cells of 129×8 pixels"),
        ((8, 4097), "cells of 8×4097 pixels"),
    ] {
        let size = OutlineSize::new(8).with_cell(cell);
        let error = read_any(&dir.join("fixture.ttf"), Some(size), &|_| true).unwrap_err();
        assert!(error.contains(said), "{error}");
        assert!(error.contains("at most 128 pixels wide"), "{error}");
    }
    let largest = OutlineSize::new(8).with_cell((128, 4096));
    assert!(read_any(&dir.join("fixture.ttf"), Some(largest), &|c| c == 'A').is_ok());
    // A wide font's cells span two of the atlas's: up to 256 wide.
    let wide = |w: u32| {
        let size = OutlineSize::new(8).with_cell((w, 8));
        read_cells(&dir.join("fixture.ttf"), Some(size), &|c| c == 'A', 2)
    };
    assert!(wide(256).is_ok());
    assert!(wide(257).unwrap_err().contains("at most 256 pixels wide"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_font_is_read_by_its_extension() {
    let dir = folder("extension");
    let ttf = dir.join("fixture.ttf");
    let refused = read_any(&ttf, None, &|_| true).unwrap_err();
    assert_eq!(
        refused,
        format!(
            "{}: a TTF or OTF font is drawn at a size: give it in pixels per em with --px <n>",
            ttf.display()
        )
    );
    // An OTF, in capitals, is read the same.
    let otf = dir.join("FIXTURE.OTF");
    fs::copy(&ttf, &otf).unwrap();
    let (font, _) = read_any(&otf, Some(OutlineSize::new(8)), &|c| c == 'A').unwrap();
    assert_eq!((font.cell_w, font.cell_h), (6, 8));
    for name in ["fixture.woff", "fixture"] {
        let other = dir.join(name);
        fs::copy(&ttf, &other).unwrap();
        assert_eq!(
            read_any(&other, Some(OutlineSize::new(8)), &|_| true),
            Err(format!(
                "{}: font-atlas reads .bdf, .ttf and .otf fonts, not this one",
                other.display()
            ))
        );
    }
    // A BDF is read whole, whatever `wants` says and whatever the size.
    let bdf = dir.join("tiny.bdf");
    let source = "STARTFONT 2.1\nFONTBOUNDINGBOX 4 4 0 -1\nSTARTCHAR A\nENCODING 65\nBBX 2 2 0 \
                  0\nBITMAP\nC0\n80\nENDCHAR\nENDFONT\n";
    fs::write(&bdf, source).unwrap();
    let (font, cut) = read_any(&bdf, Some(OutlineSize::new(8)), &|_| false).unwrap();
    assert_eq!((font, cut), (parse_bdf(source).unwrap(), Vec::new()));
    // Bytes that aren't a font, named as a TTF, say whose they are.
    let fake = dir.join("fake.ttf");
    fs::write(&fake, "not a font").unwrap();
    assert_eq!(
        read_any(&fake, Some(OutlineSize::new(8)), &|_| true),
        Err(format!(
            "{}: not a TrueType or OpenType font",
            fake.display()
        ))
    );
    // A font none of whose kept glyphs moves the pen has no cell.
    let error = read_any(&ttf, Some(OutlineSize::new(8)), &|_| false).unwrap_err();
    assert!(error.contains("cells of 0×8 pixels"), "{error}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_cell_is_a_width_by_a_height() {
    assert_eq!(parse_cell("8x16"), Some((8, 16)));
    assert_eq!(parse_cell("8X16"), Some((8, 16)));
    assert_eq!(parse_cell("8×16"), Some((8, 16)));
    for wrong in ["8", "x16", "8x", "0x8", "8x0", "8x-1", "ax8", "8x8x8"] {
        assert_eq!(parse_cell(wrong), None, "{wrong}");
    }
}

#[test]
fn font_atlas_on_a_ttf_writes_an_atlas_that_loads_and_names_the_cut_glyph() {
    let dir = folder("run");
    let out = dir.join("out");
    let mut options = RunOptions::default();
    options.rules.required_glyphs = "?AB".to_owned();
    options.command = "shuyi".to_owned();
    options.fonts = vec![dir.join("fixture.ttf")];
    options.out_dir = out.clone();
    options.outline = Some(OutlineSize::new(8).with_cell((8, 8)));
    let said = run(&options).unwrap();
    assert_eq!(
        said,
        format!(
            "font-atlas: 6 glyphs, 256×8 px → {}\nfont-atlas: 1 glyph(s) reach past their cells \
             and are cut: 'W' (U+0057) (a larger --cell keeps them whole)",
            out.display()
        )
    );
    let ron = fs::read_to_string(out.join("atlas.ron")).unwrap();
    assert!(ron.starts_with("// Generated by `shuyi font-atlas` from fixture.ttf."));
    let png = fs::read(out.join("atlas.png")).unwrap();
    let def = FontAtlasDef::from_source("atlas.ron", &ron, "atlas.png", Some(&png), "?AB").unwrap();
    assert_eq!((def.cell_w, def.cell_h), (8, 8));
    assert_eq!(def.glyphs.keys().collect::<String>(), " ,?ABW");
    // `A`'s pixels in the picture are its squares.
    let (w, _, rgba) = decode_png(&png).unwrap();
    let rect = def.glyph_rect('A').unwrap();
    let lit = |x: u32, y: u32| rgba[usize::try_from((y * w + x) * 4 + 3).unwrap()] > 0;
    let a: Vec<String> = (0..rect.h)
        .map(|y| {
            (0..rect.w)
                .map(|x| {
                    if lit(rect.x + x, rect.y + y) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect();
    assert_eq!(a, in_a_cell('A', 8, 8));
    assert_eq!(fs::read(out.join(ONE_BIT_FILE)).unwrap().len(), 6 * 8);
    // Without `--px`, the TTF is refused before anything is written.
    fs::remove_dir_all(&out).unwrap();
    options.outline = None;
    let refused = run(&options).unwrap_err();
    assert!(refused.contains("--px <n>"), "{refused}");
    assert!(!out.exists());
    // Measured, the cell is 11 wide: too wide for the one-bit atlas.
    options.outline = Some(OutlineSize::new(8));
    let refused = run(&options).unwrap_err();
    assert_eq!(
        refused,
        "the one-bit atlas holds cells up to 8 pixels wide, not 11"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_wide_ttf_is_cut_into_cells_twice_as_wide() {
    let dir = folder("wide");
    let mut options = RunOptions::default();
    options.rules.required_glyphs = "?".to_owned();
    options.command = "shuyi".to_owned();
    options.fonts = vec![dir.join("fixture.ttf")];
    options.wides = vec![WideFont::parse(&dir.join("fixture.ttf").to_string_lossy())];
    options.out_dir = dir.join("out");
    options.chars = AtlasChars::default().with_wide("Ж");
    options.outline = Some(OutlineSize::new(8).with_cell((5, 8)));
    let said = run(&options).unwrap();
    // `W` is cut in its 5-pixel cell; `Ж`, 7 wide, fits its 10-pixel one.
    assert_eq!(
        said,
        format!(
            "font-atlas: 6 glyphs and 1 wide, 160×8 px → {}\nfont-atlas: 1 glyph(s) reach past \
             their cells and are cut: 'W' (U+0057) (a larger --cell keeps them whole)",
            dir.join("out").display()
        )
    );
    let ron = fs::read_to_string(dir.join("out/atlas.ron")).unwrap();
    let png = fs::read(dir.join("out/atlas.png")).unwrap();
    let def = FontAtlasDef::from_source("atlas.ron", &ron, "atlas.png", Some(&png), "?").unwrap();
    assert_eq!(def.wide.keys().collect::<String>(), "Ж");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_other_font_drawn_from_outlines_takes_the_fonts_cell() {
    let dir = folder("extra");
    // A 6 × 8 BDF of one `q`, and the fixture adding the rest in its cells:
    // measured on its own, the fixture's would be 11 × 8.
    let first = dir.join("first.bdf");
    fs::write(
        &first,
        "STARTFONT 2.1\nFONTBOUNDINGBOX 6 8 0 -1\nSTARTCHAR q\nENCODING 113\nBBX 1 1 0 0\n\
         BITMAP\n80\nENDCHAR\nENDFONT\n",
    )
    .unwrap();
    let mut options = RunOptions::default();
    options.rules.required_glyphs = "?qЖ".to_owned();
    options.command = "shuyi".to_owned();
    options.fonts = vec![first, dir.join("fixture.ttf")];
    options.out_dir = dir.join("out");
    options.chars = AtlasChars::of_lang(&shuyi_assets::lang::Lang::default(), "?qЖ");
    options.outline = Some(OutlineSize::new(8));
    let said = run(&options).unwrap();
    assert!(
        said.ends_with(
            "font-atlas: 2 glyph(s) reach past their cells and are cut: 'W' (U+0057), 'Ж' \
             (U+0416) (a larger --cell keeps them whole)"
        ),
        "{said}"
    );
    let ron = fs::read_to_string(dir.join("out/atlas.ron")).unwrap();
    assert!(ron.contains("cell_w: 6,"), "{ron}");
    assert!(ron.starts_with("// Generated by `shuyi font-atlas` from first.bdf + fixture.ttf."));
    fs::remove_dir_all(&dir).unwrap();
}
