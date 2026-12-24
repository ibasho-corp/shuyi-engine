//! The wrapper alone: which maps raise the flag, and that what it doesn't
//! watch it passes on as it is.
use std::fmt::Display;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde::de::value::{Error as ValueError, MapDeserializer, SeqDeserializer};

use super::*;

/// Whether a read of `text` as `T` raises the flag.
fn raised<'de, T: Deserialize<'de>>(text: &'de str) -> bool {
    let repeated = Cell::new(false);
    let seed = Watched::seed(core::marker::PhantomData::<T>, &repeated);
    let read = ::ron::Options::default().from_str_seed(text, seed);
    assert!(read.is_ok(), "{text}: {:?}", read.err());
    repeated.get()
}

/// What a wrapper of no key carries.
fn watch(repeated: &Cell<bool>) -> Watch<'_> {
    Watch {
        repeated,
        key: None,
        fields: false,
    }
}

/// A map of `keys`, each to 0.
fn map(keys: impl Iterator<Item = impl Display>) -> String {
    let entries: Vec<String> = keys.map(|key| format!("{key}: 0")).collect();
    format!("{{{}}}", entries.join(", "))
}

#[test]
fn different_keys_never_raise_the_flag_and_equal_ones_do() {
    // Each sign alone: read as any value, `-5` and `251` are the same byte,
    // which costs a walk and no more.
    let numbers = map(0..1000);
    let below = map(-1000..0);
    let words = map((0..1000).map(|n| format!("\"a word of a table {n}\"")));
    let places = map((0..400).map(|n| format!("({}, {})", n / 20, n % 20)));
    let mixed = map(["true", "false", "'a'", "'b'", "1.5", "2.5", "[7]", "[8]"].iter());
    for text in [numbers, below, words, places, mixed] {
        assert!(!raised::<IgnoredAny>(&text), "{text:.80}");
        let first = text[1..].split(": 0").next().unwrap_or_default();
        let twice = text.replace('}', &format!(", {first}: 1}}"));
        assert!(raised::<IgnoredAny>(&twice), "{twice:.80}");
    }
}

#[test]
fn mix_folds_the_high_half_of_the_product_into_the_low() {
    const K: u64 = 0x9E37_79B9_7F4A_7C15;
    assert_eq!(mix(0, 1), K ^ (K >> 32));
    assert_eq!(mix(3, 2), mix(0, 1));
    assert_eq!(mix(1, 1), 0);
}

/// A struct that takes a field twice, as serde's own never do.
struct Fielded;

impl<'de> Deserialize<'de> for Fielded {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Reads;
        impl<'de> Visitor<'de> for Reads {
            type Value = Fielded;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("two fields")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Fielded, A::Error> {
                while map.next_entry::<String, IgnoredAny>()?.is_some() {}
                Ok(Fielded)
            }
        }
        deserializer.deserialize_struct("Fielded", &["a"], Reads)
    }
}

#[test]
fn a_structs_field_names_arent_watched_and_its_values_are() {
    assert!(!raised::<Fielded>("(a: 1, a: 2)"));
    assert!(raised::<Fielded>("(a: {1: 1, 1: 2})"));
}

/// Says whether its deserializer is human readable.
struct Readable;

impl<'de> DeserializeSeed<'de> for Readable {
    type Value = bool;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<bool, D::Error> {
        Ok(deserializer.is_human_readable())
    }
}

#[test]
fn a_deserializer_stays_as_readable_as_it_is() {
    let repeated = Cell::new(false);
    let seed = Watched::seed(Readable, &repeated);
    let text = ::ron::Options::default().from_str_seed("", seed);
    assert_eq!(text.ok(), Some(true));
    let mut bytes = ::postcard::Deserializer::from_bytes(&[]);
    let seed = Watched::seed(Readable, &repeated);
    assert_eq!(seed.deserialize(&mut bytes).ok(), Some(false));
}

/// Shows what a visitor expects.
struct Expects<V>(V);

impl<'de, V: Visitor<'de>> Display for Expects<Watched<'_, V>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.expecting(f)
    }
}

#[test]
fn a_visitor_expects_what_its_own_does() {
    let repeated = Cell::new(false);
    let shown = Expects(watch(&repeated).over(IgnoredAny)).to_string();
    assert_eq!(shown, "anything at all");
}

#[test]
fn an_access_tells_the_size_it_has() {
    let repeated = Cell::new(false);
    let watch = watch(&repeated);
    let list = SeqDeserializer::<_, ValueError>::new([1u8, 2, 3].into_iter());
    assert_eq!(watch.over(list).size_hint(), Some(3));
    let entries =
        || MapDeserializer::<_, ValueError>::new([(1u8, 1u8), (2, 2), (3, 3)].into_iter());
    assert_eq!(watch.over(Fields(entries())).size_hint(), Some(3));
    let keys = Keys {
        map: entries(),
        watch,
        hashes: &mut Vec::new(),
    };
    assert_eq!(keys.size_hint(), Some(3));
}

/// A variant that is no unit.
struct NoUnit;

impl<'de> VariantAccess<'de> for NoUnit {
    type Error = ValueError;

    fn unit_variant(self) -> Result<(), ValueError> {
        Err(Error::custom("no unit"))
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, _: T) -> Result<T::Value, ValueError> {
        self.unit_variant().and(Err(Error::custom("no newtype")))
    }

    fn tuple_variant<V: Visitor<'de>>(self, _: usize, _: V) -> Result<V::Value, ValueError> {
        self.unit_variant().and(Err(Error::custom("no tuple")))
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        _: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, ValueError> {
        self.unit_variant().and(Err(Error::custom("no struct")))
    }
}

#[test]
fn a_variant_that_is_no_unit_keeps_its_error() {
    let repeated = Cell::new(false);
    assert!(watch(&repeated).over(NoUnit).unit_variant().is_err());
}
