//! What the readers refused: [`recording`] lists the errors that the RON
//! readers ([`parse_ron`](crate::parse_ron) and the others of
//! [`ron`](crate::ron)) and the formats
//! ([`decode_with`](crate::format::decode_with), and so
//! [`Formats`](crate::Formats)) gave a stretch of code on its thread,
//! whatever that code did with them. A game may read a table of its own,
//! drop the error and play on without it: a tool that runs the game in
//! here still learns of the file (`shuyi check` and `shuyi verify`).
//!
//! Beside [`bundle::recording`](crate::bundle::recording), which lists the
//! files that were found. Without `std` nothing is kept.
use crate::prelude::*;

#[cfg(feature = "std")]
use alloc::collections::BTreeSet;
#[cfg(feature = "std")]
use core::cell::RefCell;

use crate::error::ContentError;

/// What this thread's readers said inside [`recording`].
#[cfg(feature = "std")]
#[derive(Debug, Default)]
struct Told {
    /// Each error, under the file being read (its shown name), which is
    /// not always the one the error names: a sidecar is refused for a
    /// picture it names. An equal error is kept once.
    refused: Vec<(String, ContentError)>,
    /// The files that read well.
    read: BTreeSet<String>,
}

#[cfg(feature = "std")]
impl Told {
    /// Keeps `error`, met reading `file`, unless it is kept already.
    fn refuse(&mut self, file: &str, error: &ContentError) {
        if !self.refused.iter().any(|(_, kept)| kept == error) {
            self.refused.push((file.to_owned(), error.clone()));
        }
    }
}

#[cfg(feature = "std")]
std::thread_local! {
    /// What this thread's readers said, inside [`recording`].
    static TOLD: RefCell<Option<Told>> = const { RefCell::new(None) };
}

/// What `f` gives, and each error a reader gave while it ran on this
/// thread, in order, an equal one once.
///
/// - A file that also read well meanwhile is left out: a reader may try
///   two shapes.
/// - A file that isn't there is no refusal: a game may ask for an optional
///   one.
/// - [`parse_ron_value`](crate::ron::parse_ron_value) tells nothing: it
///   reads what a program wrote.
///
/// Nested, the outer call sees what the inner one's readers said too.
///
/// ```
/// use shuyi_assets::{parse_ron, refused};
///
/// // The game's own reader: a table it can do without.
/// let prices = || parse_ron::<Vec<u8>>("files/prices.ron", "[1, x]").unwrap_or_default();
/// let (prices, refused) = refused::recording(prices);
/// assert!(prices.is_empty());
/// assert_eq!((refused[0].file.as_str(), refused[0].line), ("files/prices.ron", Some(1)));
/// ```
#[cfg(feature = "std")]
pub fn recording<T>(f: impl FnOnce() -> T) -> (T, Vec<ContentError>) {
    /// Puts the outer call's back, also when `f` panics.
    struct Restore(Option<Told>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TOLD.set(self.0.take());
        }
    }
    let mut outer = Restore(TOLD.replace(Some(Told::default())));
    let value = f();
    let told = TOLD.take().unwrap_or_default();
    if let Some(outer) = &mut outer.0 {
        for (file, error) in &told.refused {
            outer.refuse(file, error);
        }
        outer.read.extend(told.read.iter().cloned());
    }
    let Told { refused, read } = told;
    let refused = refused
        .into_iter()
        .filter(|(file, _)| !read.contains(file))
        .map(|(_, error)| error)
        .collect();
    (value, refused)
}

/// Runs `f` on what this thread's [`recording`] keeps, if one runs.
#[cfg(feature = "std")]
fn tell(f: impl FnOnce(&mut Told)) {
    TOLD.with_borrow_mut(|told| {
        if let Some(told) = told {
            f(told);
        }
    });
}

/// `result`, what a reader gives of `file`, told to [`recording`].
pub(crate) fn told<T>(file: &str, result: Result<T, ContentError>) -> Result<T, ContentError> {
    #[cfg(feature = "std")]
    tell(|told| match &result {
        Ok(_) => {
            told.read.insert(file.to_owned());
        }
        Err(error) => told.refuse(file, error),
    });
    #[cfg(not(feature = "std"))]
    let _ = file;
    result
}

/// What `decode`, a format's whole read of `file`, gives, told to
/// [`recording`]. The format has the last word on its file: one whose text
/// read well inside it and whose checks then failed is refused.
pub(crate) fn told_whole<T>(
    file: &str,
    decode: impl FnOnce() -> Result<T, Vec<ContentError>>,
) -> Result<T, Vec<ContentError>> {
    #[cfg(feature = "std")]
    let mut read_before = false;
    #[cfg(feature = "std")]
    tell(|told| read_before = told.read.contains(file));
    let result = decode();
    #[cfg(feature = "std")]
    tell(|told| match &result {
        Ok(_) => {
            told.read.insert(file.to_owned());
        }
        Err(errors) => {
            if !read_before {
                told.read.remove(file);
            }
            for error in errors {
                told.refuse(file, error);
            }
        }
    });
    #[cfg(not(feature = "std"))]
    let _ = file;
    result
}

// Two attributes: cargo-mutants knows a test module by `cfg(test)` alone.
#[cfg(test)]
#[cfg(feature = "std")]
mod tests;
