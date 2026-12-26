//! Several files of different kinds loaded at once, all of them or every
//! file's errors ([`Formats::load_all`]).

use crate::prelude::*;

use super::{AssetKind, Formats};
use crate::bundle::Bundle;
use crate::error::ContentError;

/// Keeps [`Kinds`] to the tuples this module implements it for.
mod sealed {
    /// The tuples of two to four kinds.
    pub trait Sealed {}
}

/// A tuple of two to four asset kinds, one file of each, which
/// [`Formats::load_all`] loads together: `(Board, Tuning)`. Implemented
/// for the tuples of [`AssetKind`]s only.
pub trait Kinds: sealed::Sealed + Sized {
    /// The files' ids, one for each kind, in the tuple's order.
    type Ids<'a>;

    /// Every kind of the tuple loaded from its id, or every file's errors
    /// in the order of the ids.
    #[doc(hidden)]
    fn load(
        formats: &Formats,
        bundle: &Bundle,
        ids: Self::Ids<'_>,
    ) -> Result<Self, Vec<ContentError>>;
}

/// `result`'s asset, or `None` with its errors added to `errors`.
fn keep<K>(result: Result<K, Vec<ContentError>>, errors: &mut Vec<ContentError>) -> Option<K> {
    result.map_err(|e| errors.extend(e)).ok()
}

/// Implements [`Kinds`] for the tuple of the kinds named, each with the
/// name of its id and of its asset.
macro_rules! kinds {
    ($count:literal: $($kind:ident $id:ident $asset:ident),+) => {
        impl<$($kind: AssetKind),+> sealed::Sealed for ($($kind,)+) {}

        impl<$($kind: AssetKind),+> Kinds for ($($kind,)+) {
            type Ids<'a> = [&'a str; $count];

            fn load(
                formats: &Formats,
                bundle: &Bundle,
                ids: Self::Ids<'_>,
            ) -> Result<Self, Vec<ContentError>> {
                let [$($id),+] = ids;
                let mut errors = Vec::new();
                let assets = ($(keep(formats.load::<$kind>(bundle, $id), &mut errors),)+);
                match assets {
                    ($(Some($asset),)+) => Ok(($($asset,)+)),
                    _ => Err(errors),
                }
            }
        }
    };
}

kinds!(2: A a_id a, B b_id b);
kinds!(3: A a_id a, B b_id b, C c_id c);
kinds!(4: A a_id a, B b_id b, C c_id c, D d_id d);

impl Formats {
    /// One file of each kind of the tuple `T`, each found by its id as
    /// [`Formats::load`] finds it: all of them, or every file's errors
    /// together, in the order of `ids`. A game reading a few files of its
    /// own (a board and its numbers) gets each problem of each file at
    /// once, as `cargo shuyi check` shows them, and not the first file's
    /// alone. For a folder of files of one kind, [`Formats::load_under`].
    ///
    /// ```
    /// use serde::Deserialize;
    /// use shuyi_assets::format::AssetKind;
    /// use shuyi_assets::ron::Ron;
    /// use shuyi_assets::{Bundle, Formats, Layer};
    ///
    /// /// How fast the run goes.
    /// #[derive(Debug, Deserialize)]
    /// struct Tuning {
    ///     /// Steps between two moves.
    ///     steps: u32,
    /// }
    /// impl AssetKind for Tuning {
    ///     const NAME: &'static str = "tuning";
    /// }
    ///
    /// /// The names of the levels.
    /// #[derive(Debug, Deserialize)]
    /// #[serde(transparent)]
    /// struct Levels(Vec<String>);
    /// impl AssetKind for Levels {
    ///     const NAME: &'static str = "level list";
    /// }
    ///
    /// let mut formats = Formats::standard();
    /// assert!(formats.register(Ron::<Tuning>::new()).is_ok());
    /// assert!(formats.register(Ron::<Levels>::new()).is_ok());
    ///
    /// static GOOD: &[(&str, &[u8])] = &[
    ///     ("levels.ron", b"[\"one\", \"two\"]"),
    ///     ("tuning.ron", b"(steps: 8)"),
    /// ];
    /// let bundle = Bundle::new(vec![Layer::table("game", GOOD)]);
    /// let (tuning, levels) =
    ///     formats.load_all::<(Tuning, Levels)>(&bundle, ["tuning", "levels"])?;
    /// assert_eq!((tuning.steps, levels.0.len()), (8, 2));
    ///
    /// // Both files wrong: both files' errors.
    /// static BAD: &[(&str, &[u8])] = &[("levels.ron", b"("), ("tuning.ron", b"(steps: -1)")];
    /// let bundle = Bundle::new(vec![Layer::table("game", BAD)]);
    /// let errors = formats
    ///     .load_all::<(Tuning, Levels)>(&bundle, ["tuning", "levels"])
    ///     .unwrap_err();
    /// let files: Vec<&str> = errors.iter().map(|e| e.file.as_str()).collect();
    /// assert_eq!(files, ["game/tuning.ron", "game/levels.ron"]);
    /// # Ok::<(), Vec<shuyi_assets::ContentError>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Every error of every file that [`Formats::load`] can't load, each
    /// file's in the order of `ids`.
    pub fn load_all<T: Kinds>(
        &self,
        bundle: &Bundle,
        ids: T::Ids<'_>,
    ) -> Result<T, Vec<ContentError>> {
        T::load(self, bundle, ids)
    }
}
