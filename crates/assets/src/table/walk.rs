//! Finding a row's references: the row is serialized into a [`Finder`],
//! which writes nothing and is told of each [`RowRef`](super::RowRef) on
//! the way ([`tell`]).
use crate::prelude::*;

use alloc::borrow::Cow;
use core::fmt;

use serde::ser::{self, Serialize, Serializer};

/// The variant's name [`tell`] calls the finder with: no name a type of
/// Rust may have.
const TOKEN: &str = "$shuyi::table::RowRef";

/// Tells `serializer`, the finder, of a reference that names no row: of the
/// kind called `kind`, whose table was loaded or not. `ids` are the id it
/// names, then the one its row has now if that was renamed.
pub(super) fn tell<S: Serializer>(
    serializer: S,
    kind: &'static str,
    loaded: bool,
    ids: &[&str],
) -> Result<S::Ok, S::Error> {
    serializer.serialize_newtype_variant(kind, u32::from(loaded), TOKEN, ids)
}

/// A reference that names no row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Wrong {
    /// The row's field it is in; none in a row that has no field names.
    pub(super) field: Option<Cow<'static, str>>,
    /// What messages call a row of its kind.
    pub(super) kind: &'static str,
    /// Whether a table of that kind was loaded.
    pub(super) loaded: bool,
    /// The id it names.
    pub(super) id: String,
    /// The id now of the row that had that one before.
    pub(super) now: Option<String>,
}

/// A serializer that writes nothing and keeps a row's wrong references.
#[derive(Default)]
struct Finder {
    wrong: Vec<Wrong>,
    /// The row's field being read.
    field: Option<Cow<'static, str>>,
    /// Whether the next text is the name of a field: a row with a flattened
    /// field writes itself as a map.
    naming: bool,
    /// The ids of the reference being told ([`tell`]).
    telling: Option<Vec<String>>,
}

/// The references of `row` that name no row, in the order its fields are
/// declared, each other one resolved on the way.
///
/// # Errors
///
/// What the row's own `Serialize` says when it refuses.
pub(super) fn wrong_in(row: &impl Serialize) -> Result<Vec<Wrong>, String> {
    let mut finder = Finder::default();
    row.serialize(&mut finder).map_err(|e| e.to_string())?;
    Ok(finder.wrong)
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

impl<'f> Serializer for &'f mut Finder {
    type Ok = ();
    type Error = Refused;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Entries<'f>;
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
        serialize_struct(&'static str, usize);
        serialize_struct_variant(&'static str, u32, &'static str, usize);
    }

    /// A row that is a map is one with a flattened field: its keys are its
    /// fields' names.
    fn serialize_map(self, _: Option<usize>) -> Result<Entries<'f>, Refused> {
        let names = self.field.is_none();
        Ok(Entries {
            finder: self,
            names,
        })
    }

    fn serialize_str(self, text: &str) -> Result<(), Refused> {
        if let Some(ids) = &mut self.telling {
            ids.push(text.to_owned());
        } else if self.naming {
            self.field = Some(Cow::Owned(text.to_owned()));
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
        if variant != TOKEN {
            return value.serialize(self);
        }
        self.telling = Some(Vec::new());
        value.serialize(&mut *self)?;
        let mut ids = self.telling.take().unwrap_or_default().into_iter();
        self.wrong.push(Wrong {
            field: self.field.clone(),
            kind: name,
            loaded: index != 0,
            id: ids.next().unwrap_or_default(),
            now: ids.next(),
        });
        Ok(())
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

/// A map's entries being walked.
struct Entries<'f> {
    finder: &'f mut Finder,
    /// Whether its keys name the row's fields.
    names: bool,
}

impl ser::SerializeMap for Entries<'_> {
    type Ok = ();
    type Error = Refused;

    fn serialize_key<K: Serialize + ?Sized>(&mut self, key: &K) -> Result<(), Refused> {
        self.finder.naming = self.names;
        key.serialize(&mut *self.finder)?;
        self.finder.naming = false;
        Ok(())
    }

    fn serialize_value<V: Serialize + ?Sized>(&mut self, value: &V) -> Result<(), Refused> {
        value.serialize(&mut *self.finder)?;
        if self.names {
            self.finder.field = None;
        }
        Ok(())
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
                let outermost = self.field.is_none();
                if outermost {
                    self.field = Some(Cow::Borrowed(name));
                }
                value.serialize(&mut **self)?;
                if outermost {
                    self.field = None;
                }
                Ok(())
            }

            fn end(self) -> Result<(), Refused> {
                Ok(())
            }
        }
    )*};
}

fields! { SerializeStruct SerializeStructVariant }
