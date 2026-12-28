//! Finding a row's references: the row is serialized into a [`Finder`],
//! which writes nothing and is told of each [`RowRef`](super::RowRef) on
//! the way ([`tell`]).
use crate::prelude::*;

use core::fmt;

use serde::ser::{self, Serialize, Serializer};

use super::names::Found;

/// The variant's name [`tell`] calls the finder with: no name a type of
/// Rust may have.
const TOKEN: &str = "$shuyi::table::RowRef";

/// What a [`Finder`] is told of a reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub(super) enum Told {
    /// Its row was found, or may be in a file that didn't read.
    Fine,
    /// No row has its id.
    NoRow,
    /// No table of its kind was loaded.
    NoTable,
}

/// Tells `serializer`, the finder, of a reference to `id`, a row of the
/// kind called `kind`, and what was `found`.
pub(super) fn tell<S: Serializer, T>(
    serializer: S,
    kind: &'static str,
    found: &Found<T>,
    id: &str,
) -> Result<S::Ok, S::Error> {
    let told = match found {
        Found::Row(_) | Found::Unsure => Told::Fine,
        Found::NoRow => Told::NoRow,
        Found::NoTable => Told::NoTable,
    };
    serializer.serialize_newtype_variant(kind, told as u32, TOKEN, id)
}

/// A reference of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Seen {
    /// The row's field it is in, unless a flattened one.
    pub(super) field: Option<&'static str>,
    /// What messages call a row of its kind.
    pub(super) kind: &'static str,
    /// The id it names.
    pub(super) id: String,
    /// What was found.
    pub(super) told: Told,
}

/// A serializer that writes nothing and keeps a row's references.
#[derive(Default)]
struct Finder {
    /// Whether to keep each reference, or only whether all are fine.
    keep: bool,
    seen: Vec<Seen>,
    wrong: bool,
    /// The row's field being read.
    field: Option<&'static str>,
    /// The reference being told, whose id comes next.
    telling: Option<(&'static str, Told)>,
}

/// The references of `row`, in the order its fields are declared, when one
/// of them isn't fine; none when all are.
///
/// # Errors
///
/// What the row's own `Serialize` says when it refuses.
pub(super) fn wrong_in(row: &impl Serialize) -> Result<Vec<Seen>, String> {
    let mut finder = Finder::default();
    row.serialize(&mut finder).map_err(|e| e.0)?;
    if !finder.wrong {
        return Ok(Vec::new());
    }
    // Rows are fine but for a few: only those are read twice.
    let mut finder = Finder {
        keep: true,
        ..Finder::default()
    };
    row.serialize(&mut finder).map_err(|e| e.0)?;
    Ok(finder.seen)
}

/// A row's own `Serialize` refused, with this message.
#[derive(Debug)]
struct Refused(String);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for Refused {}

impl ser::Error for Refused {
    fn custom<M: fmt::Display>(message: M) -> Self {
        Self(message.to_string())
    }
}

/// `serialize_*` methods of values that hold no reference.
macro_rules! nothing {
    ($($method:ident: $value:ty,)*) => {$(
        fn $method(self, _: $value) -> Result<(), Refused> {
            Ok(())
        }
    )*};
}

/// `serialize_*` methods of containers, whose items are walked.
macro_rules! containers {
    ($($method:ident($($arg:ty),*);)*) => {$(
        fn $method(self, $(_: $arg),*) -> Result<Self, Refused> {
            Ok(self)
        }
    )*};
}

impl Serializer for &mut Finder {
    type Ok = ();
    type Error = Refused;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    nothing! {
        serialize_bool: bool,
        serialize_i8: i8, serialize_i16: i16, serialize_i32: i32,
        serialize_i64: i64, serialize_i128: i128,
        serialize_u8: u8, serialize_u16: u16, serialize_u32: u32,
        serialize_u64: u64, serialize_u128: u128,
        serialize_f32: f32, serialize_f64: f64,
        serialize_char: char, serialize_bytes: &[u8],
        serialize_unit_struct: &'static str,
    }

    containers! {
        serialize_seq(Option<usize>);
        serialize_tuple(usize);
        serialize_tuple_struct(&'static str, usize);
        serialize_tuple_variant(&'static str, u32, &'static str, usize);
        serialize_map(Option<usize>);
        serialize_struct(&'static str, usize);
        serialize_struct_variant(&'static str, u32, &'static str, usize);
    }

    fn serialize_str(self, text: &str) -> Result<(), Refused> {
        if let Some((kind, told)) = self.telling.take() {
            self.wrong |= told != Told::Fine;
            if self.keep {
                self.seen.push(Seen {
                    field: self.field,
                    kind,
                    id: text.to_owned(),
                    told,
                });
            }
        }
        Ok(())
    }

    fn serialize_none(self) -> Result<(), Refused> {
        Ok(())
    }

    fn serialize_unit(self) -> Result<(), Refused> {
        Ok(())
    }

    fn serialize_some<V: Serialize + ?Sized>(self, value: &V) -> Result<(), Refused> {
        value.serialize(self)
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _index: u32,
        _variant: &'static str,
    ) -> Result<(), Refused> {
        Ok(())
    }

    fn serialize_newtype_struct<V: Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &V,
    ) -> Result<(), Refused> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<V: Serialize + ?Sized>(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        value: &V,
    ) -> Result<(), Refused> {
        if variant == TOKEN {
            let told = [Told::Fine, Told::NoRow, Told::NoTable]
                .into_iter()
                .find(|&told| told as u32 == index);
            self.telling = told.map(|told| (name, told));
        }
        value.serialize(self)
    }

    fn collect_str<V: fmt::Display + ?Sized>(self, _: &V) -> Result<(), Refused> {
        Ok(())
    }

    /// A row's own ids are numbers here, so none needs a name.
    fn is_human_readable(&self) -> bool {
        false
    }
}

/// The traits of the containers whose items have no field's name.
macro_rules! items {
    ($($trait:ident $method:ident;)*) => {$(
        impl ser::$trait for &mut Finder {
            type Ok = ();
            type Error = Refused;

            fn $method<V: Serialize + ?Sized>(&mut self, value: &V) -> Result<(), Refused> {
                value.serialize(&mut **self)
            }

            fn end(self) -> Result<(), Refused> {
                Ok(())
            }
        }
    )*};
}

items! {
    SerializeSeq serialize_element;
    SerializeTuple serialize_element;
    SerializeTupleStruct serialize_field;
    SerializeTupleVariant serialize_field;
}

impl ser::SerializeMap for &mut Finder {
    type Ok = ();
    type Error = Refused;

    fn serialize_key<K: Serialize + ?Sized>(&mut self, key: &K) -> Result<(), Refused> {
        key.serialize(&mut **self)
    }

    fn serialize_value<V: Serialize + ?Sized>(&mut self, value: &V) -> Result<(), Refused> {
        value.serialize(&mut **self)
    }

    fn end(self) -> Result<(), Refused> {
        Ok(())
    }
}

/// The traits of the containers with named fields: the outermost names the
/// row's own.
macro_rules! fields {
    ($($trait:ident)*) => {$(
        impl ser::$trait for &mut Finder {
            type Ok = ();
            type Error = Refused;

            fn serialize_field<V: Serialize + ?Sized>(
                &mut self,
                name: &'static str,
                value: &V,
            ) -> Result<(), Refused> {
                let outer = self.field;
                self.field = outer.or(Some(name));
                value.serialize(&mut **self)?;
                self.field = outer;
                Ok(())
            }

            fn end(self) -> Result<(), Refused> {
                Ok(())
            }
        }
    )*};
}

fields! { SerializeStruct SerializeStructVariant }
