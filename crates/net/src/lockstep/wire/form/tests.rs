use std::collections::BTreeMap;

use proptest::prelude::*;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use super::*;

/// `value`'s bytes, which must be `bytes`, and the value they decode to,
/// which must be `value`.
fn both_ways<T>(value: &T, bytes: &[u8])
where
    T: Serialize + for<'de> Deserialize<'de> + PartialEq + fmt::Debug,
{
    assert_eq!(to_bytes(value).as_deref(), Ok(bytes), "{value:?}");
    assert_eq!(from_bytes::<T>(bytes).as_ref(), Ok(value), "{value:?}");
}

/// Why `bytes` aren't a `T`.
fn refused<T: for<'de> Deserialize<'de> + fmt::Debug>(bytes: &[u8]) -> String {
    match from_bytes::<T>(bytes) {
        Ok(value) => panic!("{bytes:?} decoded as {value:?}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn integers_are_little_endian_at_their_width() {
    both_ways(&0x12_u8, &[0x12]);
    both_ways(&-2_i8, &[0xfe]);
    both_ways(&0x1234_u16, &[0x34, 0x12]);
    both_ways(&-2_i16, &[0xfe, 0xff]);
    both_ways(&0x1234_5678_u32, &[0x78, 0x56, 0x34, 0x12]);
    both_ways(&-2_i32, &[0xfe, 0xff, 0xff, 0xff]);
    both_ways(&0xbeef_u64, &[0xef, 0xbe, 0, 0, 0, 0, 0, 0]);
    both_ways(&i64::MIN, &[0, 0, 0, 0, 0, 0, 0, 0x80]);
    let mut wide = [0; 16];
    wide[0] = 1;
    both_ways(&1_u128, &wide);
    both_ways(&-1_i128, &[0xff; 16]);
}

#[test]
fn a_bool_a_char_a_string_and_bytes() {
    both_ways(&false, &[0]);
    both_ways(&true, &[1]);
    both_ways(&'é', &[0xe9, 0, 0, 0]);
    both_ways(&"hé".to_owned(), &[3, 0, 0, 0, b'h', 0xc3, 0xa9]);
    both_ways(&String::new(), &[0, 0, 0, 0]);
    assert_eq!(to_bytes(&BytesOf(&[7, 8])), Ok(vec![2, 0, 0, 0, 7, 8]));
    assert_eq!(
        from_bytes::<Borrowed<'_>>(&[2, 0, 0, 0, 7, 8]),
        Ok(Borrowed(&[7, 8]))
    );
}

/// A byte string: `&[u8]`'s own serde is a sequence, this is the bytes.
struct BytesOf<'a>(&'a [u8]);

impl Serialize for BytesOf<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(self.0)
    }
}

/// Bytes read in place.
#[derive(Debug, PartialEq)]
struct Borrowed<'a>(&'a [u8]);

impl<'de> Deserialize<'de> for Borrowed<'de> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <&[u8]>::deserialize(deserializer).map(Borrowed)
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Unit;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Wrapped(u16);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Pair(u8, i8);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Named {
    a: u8,
    b: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Shape {
    Empty,
    One(u8),
    Two(u8, u8),
    Fields { x: i8, y: i8 },
}

#[test]
fn options_units_newtypes_tuples_and_structs() {
    both_ways(&None::<u8>, &[0]);
    both_ways(&Some(5_u8), &[1, 5]);
    both_ways(&Some(Some(())), &[1, 1]);
    both_ways(&(), &[]);
    both_ways(&Unit, &[]);
    both_ways(&Wrapped(0x0102), &[2, 1]);
    both_ways(&(1_u8, 2_u16), &[1, 2, 0]);
    both_ways(&Pair(1, -1), &[1, 0xff]);
    both_ways(&Named { a: 9, b: Some(1) }, &[9, 1, 1, 0]);
}

#[test]
fn sequences_and_maps_count_their_items() {
    both_ways(&vec![1_u8, 2, 3], &[3, 0, 0, 0, 1, 2, 3]);
    both_ways(&Vec::<u16>::new(), &[0, 0, 0, 0]);
    let map = BTreeMap::from([(1_u8, 'a'), (2, 'b')]);
    both_ways(&map, &[2, 0, 0, 0, 1, 0x61, 0, 0, 0, 2, 0x62, 0, 0, 0]);
    // An array is a tuple: no length.
    both_ways(&[4_u8, 5], &[4, 5]);
}

#[test]
fn a_variant_is_its_index_then_its_fields() {
    both_ways(&Shape::Empty, &[0, 0, 0, 0]);
    both_ways(&Shape::One(7), &[1, 0, 0, 0, 7]);
    both_ways(&Shape::Two(7, 8), &[2, 0, 0, 0, 7, 8]);
    both_ways(&Shape::Fields { x: 1, y: -1 }, &[3, 0, 0, 0, 1, 0xff]);
}

#[test]
fn a_float_is_refused_both_ways() {
    let why = "a float, which lockstep's messages don't hold";
    assert_eq!(
        to_bytes(&1.5_f32).map_err(|e| e.to_string()),
        Err(why.into())
    );
    assert_eq!(
        to_bytes(&1.5_f64).map_err(|e| e.to_string()),
        Err(why.into())
    );
    assert_eq!(refused::<f32>(&[0; 4]), why);
    assert_eq!(refused::<f64>(&[0; 8]), why);
}

#[test]
fn each_decoding_error_says_why() {
    assert_eq!(refused::<u32>(&[1, 2]), "the message ends early, 2 missing");
    assert_eq!(refused::<u8>(&[]), "the message ends early, 1 missing");
    assert_eq!(refused::<u8>(&[1, 2]), "after the message, 1 left over");
    assert_eq!(refused::<bool>(&[2]), "2 is no bool");
    assert_eq!(refused::<Option<u8>>(&[2, 0]), "2 is no option");
    assert_eq!(refused::<char>(&[0, 0xd8, 0, 0]), "0xd800 is no char");
    assert!(refused::<String>(&[1, 0, 0, 0, 0xff]).starts_with("a string that isn't UTF-8: "));
    assert_eq!(
        refused::<String>(&[5, 0, 0, 0, b'a']),
        "a length of 5, past what is left (1)"
    );
    assert_eq!(
        refused::<Vec<()>>(&[0xff, 0xff, 0xff, 0xff]),
        "a length of 4294967295, past what is left (0)"
    );
    assert_eq!(
        refused::<BTreeMap<u8, u8>>(&[2, 0, 0, 0, 1]),
        "a length of 2, past what is left (1)"
    );
    assert!(refused::<Shape>(&[4, 0, 0, 0]).contains("variant index 0 <= i < 4"));
    let deep = [[1].as_slice(); 129].concat();
    let deep = [deep.as_slice(), &[0]].concat();
    assert_eq!(refused::<Nested>(&deep), "nested past 128 levels");
}

/// An option as deep as its bytes say.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Nested(Option<Box<Nested>>);

#[test]
fn nesting_stops_at_the_limit_both_ways() {
    let nest =
        |levels: usize| (0..levels).fold(Nested(None), |inner, _| Nested(Some(Box::new(inner))));
    // A newtype and an option a level each, the innermost newtype one.
    let deepest = nest(63);
    let bytes = to_bytes(&deepest).unwrap_or_default();
    assert_eq!(bytes.len(), 64);
    assert_eq!(from_bytes::<Nested>(&bytes).as_ref(), Ok(&deepest));
    let over = nest(64);
    assert_eq!(
        to_bytes(&over).map_err(|e| e.to_string()),
        Err("nested past 128 levels".into())
    );
    let mut over_bytes = bytes;
    over_bytes.insert(0, 1);
    assert_eq!(refused::<Nested>(&over_bytes), "nested past 128 levels");
}

#[test]
fn a_type_that_reads_any_value_doesnt_decode() {
    let why = Err("a type that reads any value, which the form can't tell".to_owned());
    let mut reader = Reader {
        bytes: &[1],
        depth: 0,
        items: 1,
    };
    let any = (&mut reader).deserialize_any(IgnoredAny);
    assert_eq!(any.map(|_| ()).map_err(|e| e.to_string()), why);
    let ignored = (&mut reader).deserialize_ignored_any(IgnoredAny);
    assert_eq!(ignored.map(|_| ()).map_err(|e| e.to_string()), why);
}

#[test]
fn a_skipped_field_and_a_list_longer_than_its_bytes_dont_encode() {
    /// A field left out when empty.
    #[derive(Serialize)]
    struct Skips {
        #[serde(skip_serializing_if = "Option::is_none")]
        maybe: Option<u8>,
    }
    assert_eq!(
        to_bytes(&Skips { maybe: None }).map_err(|e| e.to_string()),
        Err("the field `maybe` skipped, which the form can't tell".into())
    );
    assert_eq!(to_bytes(&Skips { maybe: Some(1) }), Ok(vec![1, 1]));
    // Three units take no bytes: longer than the nothing after them.
    assert_eq!(
        to_bytes(&vec![(); 3]).map_err(|e| e.to_string()),
        Err("a list longer than the bytes after its length".into())
    );
    // Followed by three bytes, they fit, and come back.
    both_ways(&(vec![(); 3], [1_u8, 2, 3]), &[3, 0, 0, 0, 1, 2, 3]);
}

#[test]
fn lists_hold_no_more_items_in_all_than_the_message_has_bytes() {
    // Each list fits the bytes after its length, 12 then 8, but the two
    // hold 20 items in 16 bytes.
    let units = (vec![(); 12], vec![(); 8], [0_u8; 8]);
    let why = "more list items than the message has bytes";
    assert_eq!(to_bytes(&units).map_err(|e| e.to_string()), Err(why.into()));
    let mut bytes = vec![12, 0, 0, 0, 8, 0, 0, 0];
    bytes.extend([0; 8]);
    assert_eq!(refused::<(Vec<()>, Vec<()>, [u8; 8])>(&bytes), why);
    // Twelve and four fit: 16 items in 16 bytes.
    both_ways(
        &(vec![(); 12], vec![(); 4], [0_u8; 8]),
        &[12, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    );
    // A map's pairs count as its items.
    assert_eq!(refused::<(Pairs, Vec<()>, [u8; 8])>(&bytes), why);
}

/// A map's pairs of nothing, counted.
#[derive(Debug)]
struct Pairs;

impl<'de> Deserialize<'de> for Pairs {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Reads every pair.
        struct Counting;

        impl<'de> Visitor<'de> for Counting {
            type Value = Pairs;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("pairs of nothing")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Pairs, A::Error> {
                while map.next_entry::<(), ()>()?.is_some() {}
                Ok(Pairs)
            }
        }

        deserializer.deserialize_map(Counting)
    }
}

#[test]
fn every_level_is_left_as_it_is_entered() {
    // Many values side by side, each a level or more, but never more than
    // three deep.
    let many = vec![(Some(1_u8), (2_u8, 3_u8), Pair(4, 5)); 200];
    let bytes = to_bytes(&many).map_err(|e| e.to_string());
    assert_eq!(bytes.as_ref().map(Vec::len), Ok(4 + 200 * 6));
    let back = from_bytes::<Vec<(Option<u8>, (u8, u8), Pair)>>(&bytes.unwrap_or_default());
    assert_eq!(back, Ok(many));
    for shape in [
        Shape::Empty,
        Shape::One(1),
        Shape::Two(1, 2),
        Shape::Fields { x: 1, y: 2 },
    ] {
        let shapes = vec![shape; 200];
        let bytes = to_bytes(&shapes).map_err(|e| e.to_string());
        let back = from_bytes::<Vec<Shape>>(&bytes.unwrap_or_default());
        assert_eq!(back, Ok(shapes));
    }
    let structs = vec![Named { a: 1, b: None }; 200];
    let bytes = to_bytes(&structs).unwrap_or_default();
    assert_eq!(from_bytes::<Vec<Named>>(&bytes), Ok(structs));
}

#[test]
fn a_skipped_field_of_a_variant_doesnt_encode() {
    /// A variant's field left out when empty.
    #[derive(Serialize)]
    enum Skips {
        Some {
            #[serde(skip_serializing_if = "Option::is_none")]
            maybe: Option<u8>,
        },
    }
    assert_eq!(
        to_bytes(&Skips::Some { maybe: None }).map_err(|e| e.to_string()),
        Err("the field `maybe` skipped, which the form can't tell".into())
    );
}

#[test]
fn the_form_is_not_human_readable_and_says_how_many_items_are_left() {
    let writer = &mut Writer {
        out: Vec::new(),
        depth: 0,
        needs: 0,
        items: 0,
    };
    assert!(!writer.is_human_readable());
    let reader = &mut Reader {
        bytes: &[],
        depth: 0,
        items: 0,
    };
    assert!(!reader.is_human_readable());
    let items = Items { reader, left: 3 };
    assert_eq!(SeqAccess::size_hint(&items), Some(3));
    assert_eq!(MapAccess::size_hint(&items), Some(3));
}

/// A command of every shape lockstep's tests and fuzz driver play.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Sample {
    Move {
        to: (i32, i32),
        path: Vec<u8>,
    },
    Say(String),
    Pick(Option<u16>),
    Pass,
    Mark {
        at: char,
        wide: i128,
        tags: BTreeMap<u8, bool>,
    },
}

fn sample() -> impl Strategy<Value = Sample> {
    prop_oneof![
        (
            any::<(i32, i32)>(),
            proptest::collection::vec(any::<u8>(), 0..8)
        )
            .prop_map(|(to, path)| Sample::Move { to, path }),
        any::<String>().prop_map(Sample::Say),
        any::<Option<u16>>().prop_map(Sample::Pick),
        Just(Sample::Pass),
        (
            any::<char>(),
            any::<i128>(),
            proptest::collection::btree_map(any::<u8>(), any::<bool>(), 0..4)
        )
            .prop_map(|(at, wide, tags)| Sample::Mark { at, wide, tags }),
    ]
}

proptest! {
    #[test]
    fn any_sample_command_comes_back_from_its_bytes(command in sample()) {
        let bytes = to_bytes(&command).map_err(|e| TestCaseError::fail(e.to_string()))?;
        prop_assert_eq!(from_bytes::<Sample>(&bytes), Ok(command));
    }

    #[test]
    fn any_square_comes_back_from_its_bytes(square in any::<u8>()) {
        prop_assert_eq!(from_bytes::<u8>(&to_bytes(&square).unwrap_or_default()), Ok(square));
    }

    #[test]
    fn any_bytes_that_decode_come_back_from_their_value_s_bytes(
        bytes in proptest::collection::vec(any::<u8>(), 0..64)
    ) {
        if let Ok(command) = from_bytes::<Sample>(&bytes) {
            let again = to_bytes(&command).map_err(|e| TestCaseError::fail(e.to_string()))?;
            prop_assert!(again.len() <= bytes.len());
            prop_assert_eq!(from_bytes::<Sample>(&again), Ok(command));
        }
    }
}
