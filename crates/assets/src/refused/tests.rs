//! What [`recording`] keeps of the readers' errors, and what it leaves out.

use alloc::collections::BTreeMap;

use super::*;
use crate::bundle::{Bundle, Layer};
use crate::error::codes;
use crate::format::{AssetKind, AssetPath, DecodeCx, Formats, TextFormat, decode_with};
use crate::palette::PaletteDef;
use crate::ron::{
    Ron, load_ron, parse_ron, parse_ron_implicit_some, parse_ron_repeats, parse_ron_seed,
    parse_ron_value, repeated_key_errors,
};

type Table = BTreeMap<String, u8>;

/// A table with a key twice, its second at 1:10.
const TWICE: &str = "{\"a\": 1, \"a\": 2}";

/// A game's own list of numbers under 10.
#[derive(Debug, PartialEq, serde::Deserialize)]
struct Small(Vec<u8>);

impl AssetKind for Small {
    const NAME: &'static str = "small numbers";
}

/// [`Small`]'s format: its text is RON, and its check comes after.
struct SmallRon;

impl TextFormat for SmallRon {
    type Asset = Small;

    fn id(&self) -> &'static str {
        "small"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["ron"]
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        _: &DecodeCx<'_>,
    ) -> Result<Small, Vec<ContentError>> {
        let small: Small = parse_ron(file.shown(), text).map_err(|e| vec![e])?;
        if small.0.iter().any(|&n| n >= 10) {
            return Err(vec![ContentError::new(file.shown(), "a number over 9")]);
        }
        Ok(small)
    }
}

/// The files of `errors`.
fn files(errors: &[ContentError]) -> Vec<&str> {
    errors.iter().map(|e| e.file.as_str()).collect()
}

#[test]
fn each_reader_tells_its_error_as_it_gives_it() {
    let seed = core::marker::PhantomData::<Table>;
    let (given, refused) = recording(|| {
        [
            parse_ron::<Table>("a.ron", TWICE).unwrap_err(),
            parse_ron_implicit_some::<Table>("b.ron", TWICE).unwrap_err(),
            parse_ron_seed("c.ron", TWICE, seed).unwrap_err(),
            parse_ron::<Table>("d.ron", "{\"a\": \"x\"}").unwrap_err(),
            parse_ron_implicit_some::<Table>("e.ron", "{").unwrap_err(),
        ]
    });
    assert_eq!(refused, given);
    assert_eq!(refused[0].code, Some(codes::DUPLICATE));
    assert_eq!((refused[0].line, refused[0].column), (Some(1), Some(10)));
}

#[test]
fn an_equal_error_is_kept_once() {
    let ((), refused) = recording(|| {
        let _ = parse_ron::<Table>("a.ron", TWICE);
        let _ = parse_ron::<Table>("a.ron", TWICE);
        // A format over the same reader meets it twice.
        let file = AssetPath::new("b.ron");
        let read = decode_with(&SmallRon, &file, b"[x]", &DecodeCx::new());
        assert!(read.is_err());
    });
    assert_eq!(files(&refused), ["a.ron", "b.ron"]);
}

#[test]
fn a_file_that_also_read_well_is_left_out_before_or_after() {
    let ((), refused) = recording(|| {
        let _ = parse_ron::<Table>("late.ron", "[1]");
        let _ = parse_ron::<Vec<u8>>("late.ron", "[1]");
        let _ = parse_ron::<Vec<u8>>("early.ron", "[1]");
        let _ = parse_ron::<Table>("early.ron", "[1]");
        let _ = parse_ron::<Table>("bad.ron", "[1]");
    });
    assert_eq!(files(&refused), ["bad.ron"]);
}

#[test]
fn a_read_that_met_a_repeat_is_not_known_to_be_good() {
    let ((), refused) = recording(|| {
        let _ = parse_ron::<Table>("a.ron", TWICE);
        let (_, repeats) = parse_ron_repeats::<Table>("a.ron", TWICE).unwrap();
        assert_eq!(repeats.len(), 1);
        // One without a repeat is.
        let _ = parse_ron::<Table>("b.ron", TWICE);
        let _ = parse_ron_repeats::<Table>("b.ron", "{\"a\": 1}").unwrap();
    });
    assert_eq!(files(&refused), ["a.ron"]);
}

#[test]
fn a_searched_files_repeat_is_the_readers_error() {
    let read = parse_ron::<Table>("a.ron", TWICE).unwrap_err();
    assert_eq!(repeated_key_errors("a.ron", TWICE), [read]);
    // Each repeat, not only the first; none in a text that isn't RON.
    assert_eq!(repeated_key_errors("a.ron", "{1: 2, 1: 2, 1: 2}").len(), 2);
    assert_eq!(repeated_key_errors("a.ron", "{1: 2, 1: "), []);
}

#[test]
fn a_formats_check_after_a_good_text_is_a_refusal() {
    let decode = |bytes: &[u8]| {
        let file = AssetPath::new("n.ron");
        decode_with(&SmallRon, &file, bytes, &DecodeCx::new())
    };
    let (_, refused) = recording(|| decode(b"([10])"));
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert_eq!(refused[0].message, "a number over 9");
    // Read well before, by whomever, the file is one of two shapes.
    let (_, refused) = recording(|| {
        let _ = parse_ron::<::ron::Value>("n.ron", "([10])");
        decode(b"([10])")
    });
    assert_eq!(refused, []);
    let (read, refused) = recording(|| decode(b"([9])"));
    assert_eq!((read, refused), (Ok(Small(vec![9])), Vec::new()));
}

#[test]
fn the_registry_tells_too_and_a_missing_file_is_no_refusal() {
    static FILES: &[(&str, &[u8])] = &[("palette.ron", b"{\"wall\": \"red\"}")];
    let bundle = Bundle::new(vec![Layer::table("files", FILES)]);
    let formats = Formats::standard();
    let (errors, refused) = recording(|| {
        assert!(load_ron::<Table>(&bundle, "none.ron").is_err());
        assert!(formats.load::<PaletteDef>(&bundle, "none").is_err());
        formats.load::<PaletteDef>(&bundle, "palette").unwrap_err()
    });
    assert_ne!(errors, []);
    assert_eq!(refused, errors);
}

#[test]
fn what_a_program_wrote_is_not_told() {
    let (_, refused) = recording(|| parse_ron_value::<Table>("", "[1]").is_err());
    assert_eq!(refused, []);
}

#[test]
fn nested_the_outer_call_sees_the_inner_ones() {
    let ((), outer) = recording(|| {
        let _ = parse_ron::<Table>("a.ron", "[1]");
        let _ = parse_ron::<Table>("c.ron", "[1]");
        let ((), inner) = recording(|| {
            let _ = parse_ron::<Table>("a.ron", "[1]");
            let _ = parse_ron::<Table>("b.ron", "[1]");
            // Read well inside, it is left out outside too.
            let _ = parse_ron::<Vec<u8>>("c.ron", "[1]");
        });
        assert_eq!(files(&inner), ["a.ron", "b.ron"]);
    });
    assert_eq!(files(&outer), ["a.ron", "b.ron"]);
}

#[test]
#[cfg_attr(target_os = "wasi", ignore = "WASI preview 1 has no unwinding")]
fn the_old_state_is_back_after_a_panic() {
    let ((), outer) = recording(|| {
        let _ = parse_ron::<Table>("a.ron", "[1]");
        let panicked = std::panic::catch_unwind(|| {
            recording(|| {
                let _ = parse_ron::<Table>("lost.ron", "[1]");
                panic!("in a recording")
            })
        });
        assert!(panicked.is_err());
        let _ = parse_ron::<Table>("b.ron", "[1]");
    });
    assert_eq!(files(&outer), ["a.ron", "b.ron"]);
}

#[test]
fn nothing_is_kept_outside() {
    let _ = parse_ron::<Table>("a.ron", "[1]");
    let ((), refused) = recording(|| {});
    assert_eq!(refused, []);
}

#[test]
#[cfg_attr(target_os = "wasi", ignore = "WASI preview 1 has no threads")]
fn another_threads_errors_are_not_seen() {
    let ((), refused) = recording(|| {
        std::thread::scope(|scope| {
            scope.spawn(|| parse_ron::<Table>("a.ron", "[1]").is_err());
        });
    });
    assert_eq!(refused, []);
}

#[test]
fn a_ron_of_a_games_own_kind_is_told() {
    #[derive(Debug, serde::Deserialize)]
    struct Plain {
        #[expect(dead_code, reason = "read, never used")]
        n: u8,
    }
    impl AssetKind for Plain {
        const NAME: &'static str = "plain";
    }
    let file = AssetPath::new("p.ron");
    let (read, refused) = recording(|| {
        decode_with(&Ron::<Plain>::new(), &file, b"(n: true)", &DecodeCx::new()).map(drop)
    });
    assert_eq!(read.unwrap_err(), refused);
    assert_eq!(refused.len(), 1);
}
