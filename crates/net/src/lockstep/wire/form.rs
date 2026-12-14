//! The bytes of lockstep's messages (ADR-0218): a binary form of this
//! crate's own for any serde type, not self-describing, so both ends read
//! a message by its type alone.
//!
//! - Integers little-endian at their own fixed width (`u8` one byte,
//!   `i32` four, `u128` sixteen); a `bool` one byte, 0 or 1; a `char` as
//!   its `u32`.
//! - A string or a byte string: its length as a `u32`, then its bytes.
//! - A sequence or a map: its number of items (a map's pairs) as a `u32`,
//!   then each, a map's key before its value.
//! - An option: a byte, 0 for none, 1 then the value for some.
//! - A struct, a tuple and their kinds: their fields in order, with no
//!   length and no names. A unit and a unit struct: nothing.
//! - An enum's variant: its index as a `u32`, then its fields as a
//!   struct's.
//! - No float: a value holding one doesn't encode (ADR-0002, no floats in
//!   a simulation).
//!
//! A value has one form, the same on every platform and every run, and
//! its form decodes to it. Decoding never panics: bytes that
//! end early, a length past the bytes left, a value nested past
//! [`MAX_DEPTH`] levels, a byte that is no `bool`, option or `char`, a
//! string that isn't UTF-8, and bytes left over are each an error.
//! Lists may hold no more items in all than the message has bytes, and
//! each no more than the bytes after its length: a list of `()` takes no
//! bytes, and lists of them could otherwise ask for work far past the
//! message's length. Encoding refuses what decoding would: a value nested
//! too deep, a field skipped, and lists of more items than that.
//! A type that asks for any value (an untagged enum, a field skipped when
//! empty) can't be read without a self-describing form: it doesn't
//! decode.

use core::fmt;

use serde::de::value::U32Deserializer;
use serde::de::{
    self, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor,
};
use serde::ser::{self, Serialize, Serializer};

/// The most levels a value may nest: an option's value, a newtype's, an
/// enum's variant and every sequence, map, tuple and struct are each one.
pub const MAX_DEPTH: u32 = 128;

/// Why a value has no bytes, or bytes no value: the reason, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormError(String);

impl FormError {
    fn new(reason: impl fmt::Display) -> Self {
        Self(reason.to_string())
    }
}

impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for FormError {}

impl ser::Error for FormError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self::new(msg)
    }
}

impl de::Error for FormError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self::new(msg)
    }
}

/// The error of a value nested past [`MAX_DEPTH`].
fn too_deep() -> FormError {
    FormError::new(format_args!("nested past {MAX_DEPTH} levels"))
}

/// The error of lists holding more items in all than the message has
/// bytes.
fn too_many_items() -> FormError {
    FormError::new("more list items than the message has bytes")
}

/// The error of a float, which the form doesn't hold.
fn a_float() -> FormError {
    FormError::new("a float, which lockstep's messages don't hold")
}

/// The bytes of `value` ([module docs](self)).
pub fn to_bytes<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, FormError> {
    let mut writer = Writer {
        out: Vec::new(),
        depth: 0,
        needs: 0,
        items: 0,
    };
    value.serialize(&mut writer)?;
    if writer.needs > writer.out.len() {
        return Err(FormError::new(
            "a list longer than the bytes after its length",
        ));
    }
    if writer.items > writer.out.len() {
        return Err(too_many_items());
    }
    Ok(writer.out)
}

/// The value of `bytes`, every byte read ([module docs](self)).
pub fn from_bytes<'de, T: de::Deserialize<'de>>(bytes: &'de [u8]) -> Result<T, FormError> {
    let mut reader = Reader {
        bytes,
        depth: 0,
        items: bytes.len(),
    };
    let value = T::deserialize(&mut reader)?;
    match reader.bytes.len() {
        0 => Ok(value),
        left => Err(FormError::new(format_args!(
            "after the message, {left} left over"
        ))),
    }
}

/// The bytes written so far, and how deep the value being written is.
struct Writer {
    out: Vec<u8>,
    depth: u32,
    /// The least length the bytes must reach: each list's items are no
    /// more than the bytes after its length.
    needs: usize,
    /// Every list's items, which are no more than the message's bytes.
    items: usize,
}

impl Writer {
    fn enter(&mut self) -> Result<(), FormError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(too_deep());
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    fn length(&mut self, len: usize) -> Result<(), FormError> {
        let len = u32::try_from(len)
            .map_err(|_| FormError::new(format_args!("a length of {len}, past a u32")))?;
        self.out.extend_from_slice(&len.to_le_bytes());
        Ok(())
    }

    fn variant(&mut self, index: u32) -> Result<(), FormError> {
        self.enter()?;
        self.out.extend_from_slice(&index.to_le_bytes());
        Ok(())
    }

    /// A list's start: a level, and its length to come.
    fn counted(&mut self) -> Result<Compound<'_>, FormError> {
        self.enter()?;
        let at = self.out.len();
        self.out.extend_from_slice(&[0; 4]);
        Ok(Compound {
            writer: self,
            count: Some((at, 0)),
        })
    }

    /// A tuple's or a struct's start: a level, and no length.
    fn fixed(&mut self) -> Result<Compound<'_>, FormError> {
        self.enter()?;
        Ok(Compound {
            writer: self,
            count: None,
        })
    }
}

/// A sequence, map, tuple or struct being written; a list's count kept to
/// write once it ends, where its length went.
struct Compound<'a> {
    writer: &'a mut Writer,
    count: Option<(usize, u32)>,
}

impl Compound<'_> {
    fn item<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), FormError> {
        value.serialize(&mut *self.writer)
    }

    /// One more item of a list.
    fn counts(&mut self) -> Result<(), FormError> {
        if let Some((_, count)) = &mut self.count {
            *count = count
                .checked_add(1)
                .ok_or_else(|| FormError::new("a list of more items than a u32 holds"))?;
        }
        Ok(())
    }

    fn finish(self) {
        if let Some((at, count)) = self.count {
            self.writer.out[at..at + 4].copy_from_slice(&count.to_le_bytes());
            let count = count as usize;
            self.writer.needs = self.writer.needs.max(at + 4 + count);
            self.writer.items = self.writer.items.saturating_add(count);
        }
        self.writer.leave();
    }
}

impl ser::SerializeSeq for Compound<'_> {
    type Ok = ();
    type Error = FormError;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), FormError> {
        self.counts()?;
        self.item(value)
    }

    fn end(self) -> Result<(), FormError> {
        self.finish();
        Ok(())
    }
}

impl ser::SerializeTuple for Compound<'_> {
    type Ok = ();
    type Error = FormError;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), FormError> {
        self.item(value)
    }

    fn end(self) -> Result<(), FormError> {
        self.finish();
        Ok(())
    }
}

impl ser::SerializeTupleStruct for Compound<'_> {
    type Ok = ();
    type Error = FormError;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), FormError> {
        self.item(value)
    }

    fn end(self) -> Result<(), FormError> {
        self.finish();
        Ok(())
    }
}

impl ser::SerializeTupleVariant for Compound<'_> {
    type Ok = ();
    type Error = FormError;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), FormError> {
        self.item(value)
    }

    fn end(self) -> Result<(), FormError> {
        self.finish();
        Ok(())
    }
}

impl ser::SerializeMap for Compound<'_> {
    type Ok = ();
    type Error = FormError;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), FormError> {
        self.counts()?;
        self.item(key)
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), FormError> {
        self.item(value)
    }

    fn end(self) -> Result<(), FormError> {
        self.finish();
        Ok(())
    }
}

impl ser::SerializeStruct for Compound<'_> {
    type Ok = ();
    type Error = FormError;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        value: &T,
    ) -> Result<(), FormError> {
        self.item(value)
    }

    /// A field skipped would leave the reader one short: refused.
    fn skip_field(&mut self, key: &'static str) -> Result<(), FormError> {
        Err(FormError::new(format_args!(
            "the field `{key}` skipped, which the form can't tell"
        )))
    }

    fn end(self) -> Result<(), FormError> {
        self.finish();
        Ok(())
    }
}

impl ser::SerializeStructVariant for Compound<'_> {
    type Ok = ();
    type Error = FormError;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        value: &T,
    ) -> Result<(), FormError> {
        self.item(value)
    }

    fn skip_field(&mut self, key: &'static str) -> Result<(), FormError> {
        ser::SerializeStruct::skip_field(self, key)
    }

    fn end(self) -> Result<(), FormError> {
        self.finish();
        Ok(())
    }
}

impl<'a> Serializer for &'a mut Writer {
    type Ok = ();
    type Error = FormError;
    type SerializeSeq = Compound<'a>;
    type SerializeTuple = Compound<'a>;
    type SerializeTupleStruct = Compound<'a>;
    type SerializeTupleVariant = Compound<'a>;
    type SerializeMap = Compound<'a>;
    type SerializeStruct = Compound<'a>;
    type SerializeStructVariant = Compound<'a>;

    fn serialize_bool(self, v: bool) -> Result<(), FormError> {
        self.out.push(u8::from(v));
        Ok(())
    }

    fn serialize_i8(self, v: i8) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_i16(self, v: i16) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_i32(self, v: i32) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_i64(self, v: i64) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_i128(self, v: i128) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_u8(self, v: u8) -> Result<(), FormError> {
        self.out.push(v);
        Ok(())
    }

    fn serialize_u16(self, v: u16) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_u32(self, v: u32) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_u64(self, v: u64) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_u128(self, v: u128) -> Result<(), FormError> {
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    fn serialize_f32(self, _: f32) -> Result<(), FormError> {
        Err(a_float())
    }

    fn serialize_f64(self, _: f64) -> Result<(), FormError> {
        Err(a_float())
    }

    fn serialize_char(self, v: char) -> Result<(), FormError> {
        self.serialize_u32(u32::from(v))
    }

    fn serialize_str(self, v: &str) -> Result<(), FormError> {
        self.serialize_bytes(v.as_bytes())
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<(), FormError> {
        self.length(v.len())?;
        self.out.extend_from_slice(v);
        Ok(())
    }

    fn serialize_none(self) -> Result<(), FormError> {
        self.out.push(0);
        Ok(())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), FormError> {
        self.enter()?;
        self.out.push(1);
        value.serialize(&mut *self)?;
        self.leave();
        Ok(())
    }

    fn serialize_unit(self) -> Result<(), FormError> {
        Ok(())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<(), FormError> {
        Ok(())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        index: u32,
        _variant: &'static str,
    ) -> Result<(), FormError> {
        self.variant(index)?;
        self.leave();
        Ok(())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<(), FormError> {
        self.enter()?;
        value.serialize(&mut *self)?;
        self.leave();
        Ok(())
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        index: u32,
        _variant: &'static str,
        value: &T,
    ) -> Result<(), FormError> {
        self.variant(index)?;
        value.serialize(&mut *self)?;
        self.leave();
        Ok(())
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Compound<'a>, FormError> {
        self.counted()
    }

    fn serialize_tuple(self, _len: usize) -> Result<Compound<'a>, FormError> {
        self.fixed()
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Compound<'a>, FormError> {
        self.fixed()
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Compound<'a>, FormError> {
        self.variant(index)?;
        Ok(Compound {
            writer: self,
            count: None,
        })
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Compound<'a>, FormError> {
        self.counted()
    }

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Compound<'a>, FormError> {
        self.fixed()
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Compound<'a>, FormError> {
        self.variant(index)?;
        Ok(Compound {
            writer: self,
            count: None,
        })
    }

    fn is_human_readable(&self) -> bool {
        false
    }
}

/// The bytes not read yet, how deep the value being read is, and how many
/// list items the message may still hold.
struct Reader<'de> {
    bytes: &'de [u8],
    depth: u32,
    /// What is left of the message's length, less every list's items read
    /// so far: lists of items that take no bytes (`()`) can't add up to
    /// more work than the message has bytes.
    items: usize,
}

impl<'de> Reader<'de> {
    fn enter(&mut self) -> Result<(), FormError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(too_deep());
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    /// The next `n` bytes.
    fn take(&mut self, n: usize) -> Result<&'de [u8], FormError> {
        if n > self.bytes.len() {
            return Err(FormError::new(format_args!(
                "the message ends early, {} missing",
                n - self.bytes.len()
            )));
        }
        let (taken, rest) = self.bytes.split_at(n);
        self.bytes = rest;
        Ok(taken)
    }

    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], FormError> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn byte(&mut self) -> Result<u8, FormError> {
        self.fixed::<1>().map(|[b]| b)
    }

    fn u32(&mut self) -> Result<u32, FormError> {
        self.fixed().map(u32::from_le_bytes)
    }

    /// A length, no more than the bytes left after it.
    fn length(&mut self) -> Result<usize, FormError> {
        let len = self.u32()? as usize;
        if len > self.bytes.len() {
            return Err(FormError::new(format_args!(
                "a length of {len}, past what is left ({})",
                self.bytes.len()
            )));
        }
        Ok(len)
    }

    /// A list's number of items: a length, and no more than the items the
    /// message may still hold.
    fn count(&mut self) -> Result<usize, FormError> {
        let len = self.length()?;
        self.items = self.items.checked_sub(len).ok_or_else(too_many_items)?;
        Ok(len)
    }

    fn slice(&mut self) -> Result<&'de [u8], FormError> {
        let len = self.length()?;
        self.take(len)
    }

    /// `visit` on this reader, one level deeper.
    fn nested<T>(
        &mut self,
        visit: impl FnOnce(&mut Self) -> Result<T, FormError>,
    ) -> Result<T, FormError> {
        self.enter()?;
        let value = visit(self)?;
        self.leave();
        Ok(value)
    }
}

/// The error of a type that asks for any value: one the form can't tell.
fn not_self_describing() -> FormError {
    FormError::new("a type that reads any value, which the form can't tell")
}

impl<'de> Deserializer<'de> for &mut Reader<'de> {
    type Error = FormError;

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, FormError> {
        Err(not_self_describing())
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        match self.byte()? {
            0 => visitor.visit_bool(false),
            1 => visitor.visit_bool(true),
            other => Err(FormError::new(format_args!("{other} is no bool"))),
        }
    }

    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_i8(i8::from_le_bytes(self.fixed()?))
    }

    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_i16(i16::from_le_bytes(self.fixed()?))
    }

    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_i32(i32::from_le_bytes(self.fixed()?))
    }

    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_i64(i64::from_le_bytes(self.fixed()?))
    }

    fn deserialize_i128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_i128(i128::from_le_bytes(self.fixed()?))
    }

    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_u8(self.byte()?)
    }

    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_u16(u16::from_le_bytes(self.fixed()?))
    }

    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_u32(self.u32()?)
    }

    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_u64(u64::from_le_bytes(self.fixed()?))
    }

    fn deserialize_u128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_u128(u128::from_le_bytes(self.fixed()?))
    }

    fn deserialize_f32<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, FormError> {
        Err(a_float())
    }

    fn deserialize_f64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, FormError> {
        Err(a_float())
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        let code = self.u32()?;
        let c = char::from_u32(code)
            .ok_or_else(|| FormError::new(format_args!("{code:#x} is no char")))?;
        visitor.visit_char(c)
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        let bytes = self.slice()?;
        let text = core::str::from_utf8(bytes)
            .map_err(|e| FormError::new(format_args!("a string that isn't UTF-8: {e}")))?;
        visitor.visit_borrowed_str(text)
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        self.deserialize_str(visitor)
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_borrowed_bytes(self.slice()?)
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        match self.byte()? {
            0 => visitor.visit_none(),
            1 => self.nested(|reader| visitor.visit_some(reader)),
            other => Err(FormError::new(format_args!("{other} is no option"))),
        }
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_unit()
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, FormError> {
        visitor.visit_unit()
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, FormError> {
        self.nested(|reader| visitor.visit_newtype_struct(reader))
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        self.nested(|reader| {
            let left = reader.count()?;
            visitor.visit_seq(Items { reader, left })
        })
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, FormError> {
        self.nested(|reader| visitor.visit_seq(Items { reader, left: len }))
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, FormError> {
        self.deserialize_tuple(len, visitor)
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        self.nested(|reader| {
            let left = reader.count()?;
            visitor.visit_map(Items { reader, left })
        })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, FormError> {
        self.deserialize_tuple(fields.len(), visitor)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, FormError> {
        self.nested(|reader| visitor.visit_enum(reader))
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        self.deserialize_u32(visitor)
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, FormError> {
        Err(not_self_describing())
    }

    fn is_human_readable(&self) -> bool {
        false
    }
}

/// The items of a sequence, tuple, struct or map being read: how many are
/// left.
struct Items<'a, 'de> {
    reader: &'a mut Reader<'de>,
    left: usize,
}

impl<'de> SeqAccess<'de> for Items<'_, 'de> {
    type Error = FormError;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, FormError> {
        if self.left == 0 {
            return Ok(None);
        }
        self.left -= 1;
        seed.deserialize(&mut *self.reader).map(Some)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.left)
    }
}

impl<'de> MapAccess<'de> for Items<'_, 'de> {
    type Error = FormError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, FormError> {
        if self.left == 0 {
            return Ok(None);
        }
        self.left -= 1;
        seed.deserialize(&mut *self.reader).map(Some)
    }

    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, FormError> {
        seed.deserialize(&mut *self.reader)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.left)
    }
}

impl<'de> EnumAccess<'de> for &mut Reader<'de> {
    type Error = FormError;
    type Variant = Self;

    fn variant_seed<V: DeserializeSeed<'de>>(self, seed: V) -> Result<(V::Value, Self), FormError> {
        let index = self.u32()?;
        let variant = seed.deserialize(U32Deserializer::<FormError>::new(index))?;
        Ok((variant, self))
    }
}

impl<'de> VariantAccess<'de> for &mut Reader<'de> {
    type Error = FormError;

    fn unit_variant(self) -> Result<(), FormError> {
        Ok(())
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, FormError> {
        seed.deserialize(self)
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_seq(Items {
            reader: self,
            left: len,
        })
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, FormError> {
        self.tuple_variant(fields.len(), visitor)
    }
}

#[cfg(test)]
mod tests;
