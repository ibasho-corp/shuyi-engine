//! A game's own table in a JSON file (ADR-0180): [`Json`], a format of any
//! kind serde reads and writes, beside [`Ron`](crate::ron::Ron). For a
//! game's kinds only: the engine's kinds keep RON as their text
//! (ADR-0007 §4), and `Formats::standard()` doesn't register it.
//!
//! ```
//! use serde::{Deserialize, Serialize};
//! use shuyi_assets::format::{AssetKind, AssetPath, DecodeCx, Encode, Format};
//! use shuyi_assets::json::Json;
//!
//! #[derive(Debug, PartialEq, Serialize, Deserialize)]
//! struct Prices {
//!     bread: u32,
//! }
//!
//! impl AssetKind for Prices {
//!     const NAME: &str = "prices";
//! }
//!
//! let format = Json::<Prices>::new();
//! let file = AssetPath::new("data/prices.json");
//! let read = format.decode(&file, br#"{"bread": 3}"#, &DecodeCx::new());
//! assert_eq!(read, Ok(Prices { bread: 3 }));
//! assert_eq!(format.encode(&Prices { bread: 3 }), b"{\n  \"bread\": 3\n}\n");
//! ```
use crate::prelude::*;

use core::fmt;
use core::marker::PhantomData;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{ContentError, codes};
use crate::format::{AssetKind, AssetPath, DecodeCx, Encode, TextFormat};
use crate::lines::Rows;

/// A JSON file of a kind serde reads (`json`, `.json`, unless
/// [`Json::named`] says): a game's data table, whose own checks run after.
/// Its limit is [`TEXT_MAX_BYTES`](crate::format::TEXT_MAX_BYTES), and
/// nesting deeper than `serde_json`'s limit (128) is an error, never a
/// stack overflow.
pub struct Json<T> {
    id: &'static str,
    extensions: &'static [&'static str],
    kind: PhantomData<fn() -> T>,
}

impl<T> Json<T> {
    /// The format `json`, of `.json` files.
    pub const fn new() -> Self {
        Self::named("json", &["json"])
    }

    /// The format `id`, of files with `extensions`.
    pub const fn named(id: &'static str, extensions: &'static [&'static str]) -> Self {
        Self {
            id,
            extensions,
            kind: PhantomData,
        }
    }
}

impl<T> Default for Json<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> fmt::Debug for Json<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Json")
            .field("id", &self.id)
            .field("extensions", &self.extensions)
            .finish()
    }
}

impl<T: AssetKind + DeserializeOwned> TextFormat for Json<T> {
    type Asset = T;

    fn id(&self) -> &'static str {
        self.id
    }

    fn extensions(&self) -> &'static [&'static str] {
        self.extensions
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<T, Vec<ContentError>> {
        let read = serde_json::from_str(text).map_err(|e| vec![error(file.shown(), &e)])?;
        cx.note_rows(|| Rows::in_tree(text));
        Ok(read)
    }
}

/// Writes the asset as pretty JSON, two spaces an indent, with a newline at
/// the end; decoding it gives the asset back, floats to the bit, while the
/// text stays within [`TEXT_MAX_BYTES`](crate::format::TEXT_MAX_BYTES). The
/// exceptions are values JSON writes alike as `null`: an infinite or NaN
/// float reads back as `None` in an `Option` and as an error otherwise, and
/// `Some(None)` in an `Option<Option<T>>` reads back as `None`. `serde_json` fails only on a map
/// whose keys it can't write as strings, or a `Serialize` that errors: then
/// `encode` gives no bytes, which no JSON format decodes.
impl<T: AssetKind + DeserializeOwned + Serialize> Encode for Json<T> {
    fn encode(&self, asset: &T) -> Vec<u8> {
        let Ok(mut bytes) = serde_json::to_vec_pretty(asset) else {
            return Vec::new();
        };
        bytes.push(b'\n');
        bytes
    }
}

/// `e` as an error of `file`: at `serde_json`'s line and column, with its
/// message alone (`ContentError` shows the place). An error of line 0 has
/// no place.
fn error(file: &str, e: &serde_json::Error) -> ContentError {
    let shown = e.to_string();
    let (line, column) = (e.line(), e.column());
    let error = if line == 0 {
        ContentError::new(file, shown)
    } else {
        let place = format!(" at line {line} column {column}");
        let message = shown.strip_suffix(&place).unwrap_or(&shown).to_owned();
        let column = (column > 0).then(|| to_u32(column));
        ContentError::new(file, message).at(to_u32(line), column)
    };
    error.with_code(codes::PARSE)
}

fn to_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeMap;

    use proptest::prelude::*;
    use serde::Deserialize;

    use super::*;
    use crate::format::{Format, TEXT_MAX_BYTES};

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    struct Enemy {
        name: String,
        hp: u32,
        boss: bool,
        drop: Option<String>,
        kind: Kind,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    enum Kind {
        Slime,
        Bat,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(transparent)]
    struct Enemies(Vec<Enemy>);

    impl AssetKind for Enemies {
        const NAME: &str = "enemies";
    }

    const ENEMIES: &str = r#"[
  {"name": "slime", "hp": 3, "boss": false, "drop": null, "kind": "Slime"},
  {"name": "bat", "hp": 5, "boss": true, "drop": "wing", "kind": "Bat"}
]"#;

    fn read(text: &str) -> Result<Enemies, Vec<ContentError>> {
        Json::new().decode(
            &AssetPath::new("data/enemies.json"),
            text.as_bytes(),
            &DecodeCx::new(),
        )
    }

    /// The one error of `text`.
    fn one_error(text: &str) -> ContentError {
        match read(text) {
            Err(errors) => match <[ContentError; 1]>::try_from(errors) {
                Ok([e]) => e,
                Err(errors) => panic!("one error expected: {errors:?}"),
            },
            Ok(read) => panic!("an error expected: {read:?}"),
        }
    }

    fn slime() -> Enemy {
        Enemy {
            name: "slime".into(),
            hp: 3,
            boss: false,
            drop: None,
            kind: Kind::Slime,
        }
    }

    #[test]
    fn reads_a_table() {
        let bat = Enemy {
            name: "bat".into(),
            hp: 5,
            boss: true,
            drop: Some("wing".into()),
            kind: Kind::Bat,
        };
        assert_eq!(read(ENEMIES), Ok(Enemies(vec![slime(), bat])));
    }

    #[test]
    fn the_standard_formats_read_no_kind_from_json_or_csv() {
        // The engine's kinds keep RON as their text (ADR-0180 §1).
        for (kind, ids) in crate::format::Formats::standard().kind_ids() {
            let found = ids.iter().find(|&&id| matches!(id, "json" | "csv" | "tsv"));
            assert_eq!(found, None, "{kind}: {ids:?}");
        }
    }

    #[test]
    fn its_id_extensions_and_limit() {
        let json = Json::<Enemies>::new();
        assert_eq!(Format::id(&json), "json");
        assert_eq!(Format::extensions(&json), ["json"]);
        assert_eq!(Format::max_bytes(&json), TEXT_MAX_BYTES);
        let named = Json::<Enemies>::named("foes", &["foes", "json5"]);
        assert_eq!(
            (Format::id(&named), Format::extensions(&named)),
            ("foes", ["foes", "json5"].as_slice())
        );
        assert_eq!(Format::id(&Json::<Enemies>::default()), "json");
        let shown = format!("{named:?}");
        assert_eq!(
            shown,
            r#"Json { id: "foes", extensions: ["foes", "json5"] }"#
        );
    }

    #[test]
    fn bad_syntax_is_at_its_line_and_column_said_once() {
        let e = one_error("[\n  {\"name\": ?}\n]");
        assert_eq!((e.line, e.column), (Some(2), Some(12)));
        assert_eq!(e.file, "data/enemies.json");
        assert_eq!(e.code, Some(codes::PARSE));
        assert!(!e.message.contains("at line"), "{}", e.message);
        assert_eq!(e.to_string(), "data/enemies.json:2:12: expected value");
    }

    #[test]
    fn a_wrong_type_names_the_type_at_its_place() {
        let text = ENEMIES.replace("\"hp\": 5", "\"hp\": \"five\"");
        let e = one_error(&text);
        assert_eq!(e.line, Some(3));
        assert!(
            e.message.starts_with("invalid type: string \"five\""),
            "{e}"
        );
        assert!(!e.message.contains("at line"), "{e}");
    }

    #[test]
    fn a_missing_field_is_named() {
        let e = one_error(r#"[{"name": "slime", "boss": false, "kind": "Slime"}]"#);
        assert_eq!(e.message, "missing field `hp`");
        assert_eq!(e.line, Some(1));
    }

    #[test]
    fn the_end_of_the_file_is_an_error_at_the_end() {
        let e = one_error("[\n");
        assert_eq!(e.line, Some(2));
        assert_eq!(e.column, None);
        assert!(!e.message.contains("at line"), "{e}");
    }

    #[test]
    fn an_error_with_no_place_has_none() {
        let e = error(
            "t.json",
            &<serde_json::Error as serde::de::Error>::custom("no place"),
        );
        assert_eq!((e.line, e.column), (None, None));
        assert_eq!(e.message, "no place");
        assert_eq!(e.to_string(), "t.json: no place");
    }

    /// Lists in lists, as deep as a file goes.
    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(transparent)]
    struct Tree(Vec<Tree>);

    impl AssetKind for Tree {
        const NAME: &str = "tree";
    }

    #[test]
    fn deep_nesting_is_an_error_not_an_overflow() {
        let deep = format!("{}{}", "[".repeat(10_000), "]".repeat(10_000));
        let file = AssetPath::new("a.json");
        let read = Json::<Tree>::new().decode(&file, deep.as_bytes(), &DecodeCx::new());
        let errors = read.err().unwrap_or_default();
        let messages: Vec<&str> = errors.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, ["recursion limit exceeded"]);
    }

    #[test]
    fn bytes_that_arent_text_are_refused() {
        let read =
            Json::<Enemies>::new().decode(&AssetPath::new("a.json"), b"[\xff]", &DecodeCx::new());
        let errors = read.err().unwrap_or_default();
        assert_eq!(errors.first().and_then(|e| e.code), Some(codes::NOT_TEXT));
    }

    #[test]
    fn writes_two_spaces_and_a_last_newline() {
        let bytes = Json::new().encode(&Enemies(vec![slime()]));
        let text = String::from_utf8(bytes).unwrap_or_default();
        assert!(
            text.starts_with("[\n  {\n    \"name\": \"slime\","),
            "{text}"
        );
        assert!(text.ends_with("}\n]\n"), "{text}");
        assert!(!text.contains('\r'));
    }

    /// A map whose keys JSON can't write.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct ByPair(BTreeMap<(u8, u8), u8>);

    impl AssetKind for ByPair {
        const NAME: &str = "by pair";
    }

    /// A table of floats, for the round trip of their bits.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Floats {
        exact: f64,
        maybe: Option<f64>,
    }

    impl AssetKind for Floats {
        const NAME: &str = "floats";
    }

    fn round_trip(floats: &Floats) -> Result<Floats, Vec<ContentError>> {
        let json = Json::<Floats>::new();
        json.decode(
            &AssetPath::new("a.json"),
            &json.encode(floats),
            &DecodeCx::new(),
        )
    }

    #[test]
    fn a_float_reads_back_to_its_bits_and_an_infinite_one_to_none() {
        // Read back one bit off without `float_roundtrip` (serde-rs/json#1336).
        let exact = f64::from_bits(0x3ff9_3e93_e93e_863b);
        let read = round_trip(&Floats {
            exact,
            maybe: Some(exact),
        });
        let bits = read.map(|f| (f.exact.to_bits(), f.maybe.map(f64::to_bits)));
        assert_eq!(bits, Ok((exact.to_bits(), Some(exact.to_bits()))));
        let infinite = round_trip(&Floats {
            exact: 1.0,
            maybe: Some(f64::INFINITY),
        });
        assert_eq!(infinite.map(|f| f.maybe), Ok(None));
        assert!(
            round_trip(&Floats {
                exact: f64::NAN,
                maybe: None
            })
            .is_err()
        );
    }

    #[test]
    fn a_value_json_cant_write_gives_no_bytes() {
        let asset = ByPair(BTreeMap::from([((1, 2), 3)]));
        assert_eq!(Json::new().encode(&asset), Vec::<u8>::new());
        let empty = Json::<ByPair>::new().decode(&AssetPath::new("a.json"), &[], &DecodeCx::new());
        assert!(empty.is_err());
    }

    fn enemies() -> impl Strategy<Value = Enemies> {
        let enemy = (
            "[a-z \"\\\\é]{0,8}",
            any::<u32>(),
            any::<bool>(),
            proptest::option::of("[a-z]{0,4}"),
            prop_oneof![Just(Kind::Slime), Just(Kind::Bat)],
        )
            .prop_map(|(name, hp, boss, drop, kind)| Enemy {
                name,
                hp,
                boss,
                drop,
                kind,
            });
        proptest::collection::vec(enemy, 0..6).prop_map(Enemies)
    }

    proptest! {
        #[test]
        fn a_table_encoded_reads_back_the_same(table in enemies()) {
            let json = Json::<Enemies>::new();
            let bytes = json.encode(&table);
            let read = json.decode(&AssetPath::new("a.json"), &bytes, &DecodeCx::new());
            prop_assert_eq!(read, Ok(table));
        }

        #[test]
        fn no_bytes_panic_the_json_format(
            random in proptest::collection::vec(any::<u8>(), 0..200),
            shaped in r#"[\[\]{}",:0-9a-z \n-]{0,80}"#,
            index in 0..ENEMIES.len(),
            with in any::<char>(),
        ) {
            let mut edited: String = ENEMIES.to_owned();
            if edited.is_char_boundary(index) {
                edited.insert(index, with);
            }
            for bytes in [random.as_slice(), shaped.as_bytes(), edited.as_bytes()] {
                let _ = Json::<Enemies>::new().decode(&AssetPath::new("a.json"), bytes, &DecodeCx::new());
            }
        }
    }
}
