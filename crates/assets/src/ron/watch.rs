//! A read of RON that notices a map's key written twice, as it reads: a
//! deserializer around `ron`'s that hashes each key of each map it passes
//! on. Two equal hashes in one map only raise a flag, and
//! [`repeated_keys`](crate::ron_text::repeated_keys) then says what is
//! repeated and where. So a file with no repeat pays for the hashes alone
//! (about a tenth of its read, where a second walk of its text costs twice
//! the read), and a chance collision costs one walk, never an error.
use crate::prelude::*;

use core::cell::Cell;
use core::fmt;

use serde::de::{
    DeserializeSeed, Deserializer, EnumAccess, Error, MapAccess, SeqAccess, VariantAccess, Visitor,
};

/// The name `ron` reads its `RawValue` under (`RAW_VALUE_TOKEN` in the
/// pinned 0.12.3); the test `a_raw_value_is_walked` holds it to `ron`'s.
const RAW_VALUE: &str = "$ron::private::RawValue";

/// What a wrapper carries down the value it reads.
#[derive(Clone, Copy)]
struct Watch<'w> {
    /// Raised when a map may hold a key twice.
    repeated: &'w Cell<bool>,
    /// The hash of the map key being read, when this is in one.
    key: Option<&'w Cell<u64>>,
    /// What is read here is a struct's fields, which serde checks itself.
    fields: bool,
}

impl<'w> Watch<'w> {
    /// `inner` with what this carries, a struct's fields no more.
    fn over<T>(self, inner: T) -> Watched<'w, T> {
        let watch = Self {
            fields: false,
            ..self
        };
        Watched { inner, watch }
    }

    /// `visitor` with what this carries, of a struct's fields.
    fn over_fields<V>(self, visitor: V) -> Watched<'w, V> {
        let watch = Self {
            fields: true,
            ..self
        };
        Watched {
            inner: visitor,
            watch,
        }
    }

    /// Adds `bytes` to the key being read, if one is.
    fn add(self, bytes: &[u8]) {
        if let Some(key) = self.key {
            let mut hash = mix(key.get(), bytes.len() as u64);
            let (words, rest) = bytes.as_chunks::<8>();
            for &word in words {
                hash = mix(hash, u64::from_le_bytes(word));
            }
            for &byte in rest {
                hash = mix(hash, u64::from(byte));
            }
            key.set(hash);
        }
    }
}

/// `hash` with `word` mixed in: an odd multiplier and a shift down, so
/// every bit of both reaches the low half.
fn mix(hash: u64, word: u64) -> u64 {
    let mixed = (hash ^ word).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    mixed ^ (mixed >> 32)
}

/// A piece of serde (a seed, a deserializer, a visitor, an access) that
/// passes everything on to `inner`, with `watch` on what is read.
pub(super) struct Watched<'w, T> {
    inner: T,
    watch: Watch<'w>,
}

impl<'w, T> Watched<'w, T> {
    /// `seed`, raising `repeated` when a map of its value may hold a key
    /// twice.
    pub(super) fn seed(seed: T, repeated: &'w Cell<bool>) -> Self {
        let watch = Watch {
            repeated,
            key: None,
            fields: false,
        };
        Self { inner: seed, watch }
    }
}

impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for Watched<'_, S> {
    type Value = S::Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<S::Value, D::Error> {
        self.inner.deserialize(self.watch.over(deserializer))
    }
}

/// Deserializer methods that take a visitor alone.
macro_rules! pass_on {
    ($($method:ident)*) => {$(
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
            self.inner.$method(self.watch.over(visitor))
        }
    )*};
}

impl<'de, D: Deserializer<'de>> Deserializer<'de> for Watched<'_, D> {
    type Error = D::Error;

    pass_on! {
        deserialize_any deserialize_bool
        deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64 deserialize_i128
        deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64 deserialize_u128
        deserialize_f32 deserialize_f64 deserialize_char deserialize_str deserialize_string
        deserialize_bytes deserialize_byte_buf deserialize_option deserialize_unit
        deserialize_seq deserialize_map deserialize_identifier deserialize_ignored_any
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner
            .deserialize_unit_struct(name, self.watch.over(visitor))
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        // A raw value's text is taken unread, so what its maps repeat is
        // for the walk to say.
        if name == RAW_VALUE {
            self.watch.repeated.set(true);
        }
        self.inner
            .deserialize_newtype_struct(name, self.watch.over(visitor))
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_tuple(len, self.watch.over(visitor))
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner
            .deserialize_tuple_struct(name, len, self.watch.over(visitor))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner
            .deserialize_struct(name, fields, self.watch.over_fields(visitor))
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner
            .deserialize_enum(name, variants, self.watch.over(visitor))
    }

    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }
}

/// Visitor methods that take a number, added to the key as its bytes.
macro_rules! numbers {
    ($($method:ident: $number:ty,)*) => {$(
        fn $method<E: Error>(self, v: $number) -> Result<V::Value, E> {
            self.watch.add(&v.to_le_bytes());
            self.inner.$method(v)
        }
    )*};
}

impl<'de, V: Visitor<'de>> Visitor<'de> for Watched<'_, V> {
    type Value = V::Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.expecting(f)
    }

    numbers! {
        visit_i8: i8, visit_i16: i16, visit_i32: i32, visit_i64: i64, visit_i128: i128,
        visit_u8: u8, visit_u16: u16, visit_u32: u32, visit_u64: u64, visit_u128: u128,
        visit_f32: f32, visit_f64: f64,
    }

    fn visit_bool<E: Error>(self, v: bool) -> Result<V::Value, E> {
        self.watch.add(&[u8::from(v)]);
        self.inner.visit_bool(v)
    }

    fn visit_char<E: Error>(self, v: char) -> Result<V::Value, E> {
        self.watch.add(&u32::from(v).to_le_bytes());
        self.inner.visit_char(v)
    }

    fn visit_str<E: Error>(self, v: &str) -> Result<V::Value, E> {
        self.watch.add(v.as_bytes());
        self.inner.visit_str(v)
    }

    fn visit_borrowed_str<E: Error>(self, v: &'de str) -> Result<V::Value, E> {
        self.watch.add(v.as_bytes());
        self.inner.visit_borrowed_str(v)
    }

    fn visit_string<E: Error>(self, v: String) -> Result<V::Value, E> {
        self.watch.add(v.as_bytes());
        self.inner.visit_string(v)
    }

    fn visit_bytes<E: Error>(self, v: &[u8]) -> Result<V::Value, E> {
        self.watch.add(v);
        self.inner.visit_bytes(v)
    }

    fn visit_borrowed_bytes<E: Error>(self, v: &'de [u8]) -> Result<V::Value, E> {
        self.watch.add(v);
        self.inner.visit_borrowed_bytes(v)
    }

    fn visit_byte_buf<E: Error>(self, v: Vec<u8>) -> Result<V::Value, E> {
        self.watch.add(&v);
        self.inner.visit_byte_buf(v)
    }

    fn visit_none<E: Error>(self) -> Result<V::Value, E> {
        self.watch.add(&[]);
        self.inner.visit_none()
    }

    fn visit_unit<E: Error>(self) -> Result<V::Value, E> {
        self.watch.add(&[]);
        self.inner.visit_unit()
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<V::Value, D::Error> {
        self.inner.visit_some(self.watch.over(deserializer))
    }

    fn visit_newtype_struct<D: Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<V::Value, D::Error> {
        self.inner
            .visit_newtype_struct(self.watch.over(deserializer))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<V::Value, A::Error> {
        self.inner.visit_seq(self.watch.over(seq))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<V::Value, A::Error> {
        if self.watch.fields {
            return self.inner.visit_map(self.watch.over(Fields(map)));
        }
        let mut hashes = Vec::new();
        let map = Keys {
            map,
            watch: self.watch,
            hashes: &mut hashes,
        };
        let value = self.inner.visit_map(map)?;
        // Sorted at the map's end: cheaper than a set kept as it is read.
        hashes.sort_unstable();
        if hashes.array_windows().any(|[a, b]| a == b) {
            self.watch.repeated.set(true);
        }
        Ok(value)
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<V::Value, A::Error> {
        self.inner.visit_enum(self.watch.over(data))
    }
}

impl<'de, A: SeqAccess<'de>> SeqAccess<'de> for Watched<'_, A> {
    type Error = A::Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, A::Error> {
        self.inner.next_element_seed(self.watch.over(seed))
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

/// A struct's fields: their names aren't watched, their values are.
struct Fields<A>(A);

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Watched<'_, Fields<A>> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        self.inner.0.next_key_seed(seed)
    }

    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, A::Error> {
        self.inner.0.next_value_seed(self.watch.over(seed))
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.0.size_hint()
    }
}

/// A map's entries, each key's hash kept in `hashes`.
struct Keys<'w, 'k, A> {
    map: A,
    watch: Watch<'w>,
    hashes: &'k mut Vec<u64>,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Keys<'_, '_, A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        let hash = Cell::new(0);
        let watch = Watch {
            repeated: self.watch.repeated,
            key: Some(&hash),
            fields: false,
        };
        let key = self.map.next_key_seed(watch.over(seed))?;
        if key.is_some() {
            self.hashes.push(hash.get());
            // A map that is itself in a key.
            self.watch.add(&hash.get().to_le_bytes());
        }
        Ok(key)
    }

    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, A::Error> {
        self.map.next_value_seed(self.watch.over(seed))
    }

    fn size_hint(&self) -> Option<usize> {
        self.map.size_hint()
    }
}

impl<'de, 'w, A: EnumAccess<'de>> EnumAccess<'de> for Watched<'w, A> {
    type Error = A::Error;
    type Variant = Watched<'w, A::Variant>;

    fn variant_seed<S: DeserializeSeed<'de>>(
        self,
        seed: S,
    ) -> Result<(S::Value, Self::Variant), A::Error> {
        let (name, variant) = self.inner.variant_seed(self.watch.over(seed))?;
        Ok((name, self.watch.over(variant)))
    }
}

impl<'de, A: VariantAccess<'de>> VariantAccess<'de> for Watched<'_, A> {
    type Error = A::Error;

    fn unit_variant(self) -> Result<(), A::Error> {
        self.inner.unit_variant()
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, A::Error> {
        self.inner.newtype_variant_seed(self.watch.over(seed))
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, A::Error> {
        self.inner.tuple_variant(len, self.watch.over(visitor))
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, A::Error> {
        self.inner
            .struct_variant(fields, self.watch.over_fields(visitor))
    }
}

#[cfg(test)]
mod tests;
