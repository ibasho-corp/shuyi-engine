//! A value's serde form, kept: what a column or a resource hands the
//! world's dump for each of its values, since the dump can't name their
//! types. [`to_value`] records every call a value's `Serialize` makes, and
//! [`Value`]'s own `Serialize` makes the same calls again, so RON writes a
//! value through its `Value` as it would write the value itself, and the
//! hash reads the same form.
//!
//! The integers keep no width: an `i8` and an `i64` record alike, as RON
//! writes them alike and `shuyi_core::state_hash` hashes them alike. A
//! float keeps its bits, but a NaN records as `f32::NAN` or `f64::NAN`:
//! RON writes every NaN as `NaN`, which reads back as that one, so a world
//! hashes as its dump reads back.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use serde::ser::{self, Serialize, Serializer};

/// An enum's variant: its enum's name, its index and its own name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Variant {
    name: &'static str,
    index: u32,
    case: &'static str,
}

/// One value of serde's data model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    Bool(bool),
    Signed(i64),
    SignedWide(i128),
    Unsigned(u64),
    UnsignedWide(u128),
    /// An `f32`'s bits.
    F32(u32),
    /// An `f64`'s bits.
    F64(u64),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    None,
    Some(Box<Value>),
    Unit,
    UnitStruct(&'static str),
    UnitVariant(Variant),
    NewtypeStruct(&'static str, Box<Value>),
    NewtypeVariant(Variant, Box<Value>),
    Seq(Vec<Value>),
    Tuple(Vec<Value>),
    TupleStruct(&'static str, Vec<Value>),
    TupleVariant(Variant, Vec<Value>),
    Map(Vec<(Value, Value)>),
    Struct(&'static str, Vec<(&'static str, Value)>),
    StructVariant(Variant, Vec<(&'static str, Value)>),
}

/// Why a value has no serde form: its own `Serialize` refused, with this
/// message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValueError(pub(crate) String);

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl ser::StdError for ValueError {}

impl ser::Error for ValueError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

/// `value`'s serde form.
pub(crate) fn to_value<T: Serialize + ?Sized>(value: &T) -> Result<Value, ValueError> {
    value.serialize(Record)
}

/// The serializer that records a value.
struct Record;

/// A list's, a tuple's, a struct's or a map's items, as they come.
enum Compound {
    Seq(Vec<Value>),
    Tuple(Vec<Value>),
    TupleStruct(&'static str, Vec<Value>),
    TupleVariant(Variant, Vec<Value>),
    Map(Vec<(Value, Value)>, Option<Value>),
    Struct(&'static str, Vec<(&'static str, Value)>),
    StructVariant(Variant, Vec<(&'static str, Value)>),
}

impl Compound {
    fn item<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), ValueError> {
        let value = to_value(value)?;
        match self {
            Self::Seq(items)
            | Self::Tuple(items)
            | Self::TupleStruct(_, items)
            | Self::TupleVariant(_, items) => items.push(value),
            Self::Map(entries, key) => {
                let key = key
                    .take()
                    .ok_or_else(|| ValueError("a map's value came before its key".into()))?;
                entries.push((key, value));
            }
            Self::Struct(..) | Self::StructVariant(..) => {
                return Err(ValueError("a struct's field came with no name".into()));
            }
        }
        Ok(())
    }

    fn field<T: Serialize + ?Sized>(
        &mut self,
        name: &'static str,
        value: &T,
    ) -> Result<(), ValueError> {
        let value = to_value(value)?;
        if let Self::Struct(_, fields) | Self::StructVariant(_, fields) = self {
            fields.push((name, value));
        }
        Ok(())
    }

    fn end(self) -> Value {
        match self {
            Self::Seq(items) => Value::Seq(items),
            Self::Tuple(items) => Value::Tuple(items),
            Self::TupleStruct(name, items) => Value::TupleStruct(name, items),
            Self::TupleVariant(variant, items) => Value::TupleVariant(variant, items),
            Self::Map(entries, _) => Value::Map(entries),
            Self::Struct(name, fields) => Value::Struct(name, fields),
            Self::StructVariant(variant, fields) => Value::StructVariant(variant, fields),
        }
    }
}

macro_rules! compound {
    ($($Trait:ident, $item:ident;)*) => {$(
        impl ser::$Trait for Compound {
            type Ok = Value;
            type Error = ValueError;

            fn $item<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), ValueError> {
                self.item(value)
            }

            fn end(self) -> Result<Value, ValueError> {
                Ok(Compound::end(self))
            }
        }
    )*};
}
compound! {
    SerializeSeq, serialize_element;
    SerializeTuple, serialize_element;
    SerializeTupleStruct, serialize_field;
    SerializeTupleVariant, serialize_field;
}

impl ser::SerializeMap for Compound {
    type Ok = Value;
    type Error = ValueError;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), ValueError> {
        if let Self::Map(_, pending) = self {
            *pending = Some(to_value(key)?);
        }
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), ValueError> {
        self.item(value)
    }

    fn end(self) -> Result<Value, ValueError> {
        Ok(Compound::end(self))
    }
}

macro_rules! fields {
    ($($Trait:ident;)*) => {$(
        impl ser::$Trait for Compound {
            type Ok = Value;
            type Error = ValueError;

            fn serialize_field<T: Serialize + ?Sized>(
                &mut self,
                name: &'static str,
                value: &T,
            ) -> Result<(), ValueError> {
                self.field(name, value)
            }

            fn end(self) -> Result<Value, ValueError> {
                Ok(Compound::end(self))
            }
        }
    )*};
}
fields! {
    SerializeStruct;
    SerializeStructVariant;
}

macro_rules! widen {
    ($($method:ident($T:ty) => $Variant:ident($Wide:ty);)*) => {$(
        fn $method(self, v: $T) -> Result<Value, ValueError> {
            Ok(Value::$Variant(<$Wide>::from(v)))
        }
    )*};
}

impl Serializer for Record {
    type Ok = Value;
    type Error = ValueError;
    type SerializeSeq = Compound;
    type SerializeTuple = Compound;
    type SerializeTupleStruct = Compound;
    type SerializeTupleVariant = Compound;
    type SerializeMap = Compound;
    type SerializeStruct = Compound;
    type SerializeStructVariant = Compound;

    widen! {
        serialize_bool(bool) => Bool(bool);
        serialize_i8(i8) => Signed(i64);
        serialize_i16(i16) => Signed(i64);
        serialize_i32(i32) => Signed(i64);
        serialize_i64(i64) => Signed(i64);
        serialize_i128(i128) => SignedWide(i128);
        serialize_u8(u8) => Unsigned(u64);
        serialize_u16(u16) => Unsigned(u64);
        serialize_u32(u32) => Unsigned(u64);
        serialize_u64(u64) => Unsigned(u64);
        serialize_u128(u128) => UnsignedWide(u128);
        serialize_char(char) => Char(char);
    }

    fn serialize_f32(self, v: f32) -> Result<Value, ValueError> {
        let v = if v.is_nan() { f32::NAN } else { v };
        Ok(Value::F32(v.to_bits()))
    }

    fn serialize_f64(self, v: f64) -> Result<Value, ValueError> {
        let v = if v.is_nan() { f64::NAN } else { v };
        Ok(Value::F64(v.to_bits()))
    }

    fn serialize_str(self, v: &str) -> Result<Value, ValueError> {
        Ok(Value::Str(v.into()))
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Value, ValueError> {
        Ok(Value::Bytes(v.into()))
    }

    fn serialize_none(self) -> Result<Value, ValueError> {
        Ok(Value::None)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Value, ValueError> {
        Ok(Value::Some(Box::new(to_value(value)?)))
    }

    fn serialize_unit(self) -> Result<Value, ValueError> {
        Ok(Value::Unit)
    }

    fn serialize_unit_struct(self, name: &'static str) -> Result<Value, ValueError> {
        Ok(Value::UnitStruct(name))
    }

    fn serialize_unit_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
    ) -> Result<Value, ValueError> {
        Ok(Value::UnitVariant(Variant {
            name,
            index,
            case: variant,
        }))
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        value: &T,
    ) -> Result<Value, ValueError> {
        Ok(Value::NewtypeStruct(name, Box::new(to_value(value)?)))
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Value, ValueError> {
        let variant = Variant {
            name,
            index,
            case: variant,
        };
        Ok(Value::NewtypeVariant(variant, Box::new(to_value(value)?)))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Compound, ValueError> {
        Ok(Compound::Seq(Vec::with_capacity(len.unwrap_or(0))))
    }

    fn serialize_tuple(self, len: usize) -> Result<Compound, ValueError> {
        Ok(Compound::Tuple(Vec::with_capacity(len)))
    }

    fn serialize_tuple_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Compound, ValueError> {
        Ok(Compound::TupleStruct(name, Vec::with_capacity(len)))
    }

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Compound, ValueError> {
        let variant = Variant {
            name,
            index,
            case: variant,
        };
        Ok(Compound::TupleVariant(variant, Vec::with_capacity(len)))
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Compound, ValueError> {
        Ok(Compound::Map(Vec::with_capacity(len.unwrap_or(0)), None))
    }

    fn serialize_struct(self, name: &'static str, len: usize) -> Result<Compound, ValueError> {
        Ok(Compound::Struct(name, Vec::with_capacity(len)))
    }

    fn serialize_struct_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Compound, ValueError> {
        let variant = Variant {
            name,
            index,
            case: variant,
        };
        Ok(Compound::StructVariant(variant, Vec::with_capacity(len)))
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use ser::{
            SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
            SerializeTupleStruct, SerializeTupleVariant,
        };
        match self {
            Self::Bool(v) => s.serialize_bool(*v),
            Self::Signed(v) => s.serialize_i64(*v),
            Self::SignedWide(v) => s.serialize_i128(*v),
            Self::Unsigned(v) => s.serialize_u64(*v),
            Self::UnsignedWide(v) => s.serialize_u128(*v),
            Self::F32(bits) => s.serialize_f32(f32::from_bits(*bits)),
            Self::F64(bits) => s.serialize_f64(f64::from_bits(*bits)),
            Self::Char(v) => s.serialize_char(*v),
            Self::Str(v) => s.serialize_str(v),
            Self::Bytes(v) => s.serialize_bytes(v),
            Self::None => s.serialize_none(),
            Self::Some(v) => s.serialize_some(v),
            Self::Unit => s.serialize_unit(),
            Self::UnitStruct(name) => s.serialize_unit_struct(name),
            Self::UnitVariant(v) => s.serialize_unit_variant(v.name, v.index, v.case),
            Self::NewtypeStruct(name, v) => s.serialize_newtype_struct(name, v),
            Self::NewtypeVariant(at, v) => {
                s.serialize_newtype_variant(at.name, at.index, at.case, v)
            }
            Self::Seq(items) => {
                let mut seq = s.serialize_seq(Some(items.len()))?;
                items.iter().try_for_each(|v| seq.serialize_element(v))?;
                seq.end()
            }
            Self::Tuple(items) => {
                let mut tuple = s.serialize_tuple(items.len())?;
                items.iter().try_for_each(|v| tuple.serialize_element(v))?;
                tuple.end()
            }
            Self::TupleStruct(name, items) => {
                let mut tuple = s.serialize_tuple_struct(name, items.len())?;
                items.iter().try_for_each(|v| tuple.serialize_field(v))?;
                tuple.end()
            }
            Self::TupleVariant(at, items) => {
                let mut tuple =
                    s.serialize_tuple_variant(at.name, at.index, at.case, items.len())?;
                items.iter().try_for_each(|v| tuple.serialize_field(v))?;
                tuple.end()
            }
            Self::Map(entries) => {
                let mut map = s.serialize_map(Some(entries.len()))?;
                entries
                    .iter()
                    .try_for_each(|(k, v)| map.serialize_entry(k, v))?;
                map.end()
            }
            Self::Struct(name, fields) => {
                let mut st = s.serialize_struct(name, fields.len())?;
                fields
                    .iter()
                    .try_for_each(|(k, v)| st.serialize_field(k, v))?;
                st.end()
            }
            Self::StructVariant(at, fields) => {
                let mut st =
                    s.serialize_struct_variant(at.name, at.index, at.case, fields.len())?;
                fields
                    .iter()
                    .try_for_each(|(k, v)| st.serialize_field(k, v))?;
                st.end()
            }
        }
    }
}
