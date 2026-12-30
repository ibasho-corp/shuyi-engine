//! The scope a set's rows are named in: a [`RowId`](super::RowId) is
//! written by name, and a [`RowRef`](super::RowRef) finds its row, through
//! the tables current on the thread.
use alloc::sync::Arc;

use super::Row;
use super::set::{Found, TableSet, Tables};

/// The tables current on a thread, and what for.
#[derive(Clone)]
struct Scope {
    tables: Arc<Tables>,
    /// Whether a [`TableSet`] is looking for its rows' references.
    walk: bool,
}

/// Runs `f` with each [`RowId`](super::RowId) written and read by name in a text format,
/// as the rows of `set` are called: around a game's save, both ways.
/// Nested, the inner set's names count.
///
/// ```
/// # use serde::{Deserialize, Serialize};
/// # use shuyi_assets::{Bundle, Formats, Layer, ron::Ron};
/// # use shuyi_assets::table::{Row, RowId, Table, TableSet, with_names};
/// # #[derive(Serialize, Deserialize)]
/// # struct Item { id: String }
/// # impl Row for Item {
/// #     const NAME: &str = "item";
/// #     fn id(&self) -> &str { &self.id }
/// # }
/// # static FILES: &[(&str, &[u8])] = &[("items.ron", br#"[(id: "axe"), (id: "rope")]"#)];
/// # let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
/// # let mut formats = Formats::new();
/// # formats.register(Ron::<Table<Item>>::new()).unwrap();
/// # let set = TableSet::load(&formats, &bundle).file::<Item>("items").finish().unwrap();
/// let bag: Vec<RowId<Item>> = vec![RowId::new(1), RowId::new(0)];
/// let save = with_names(&set, || ron::to_string(&bag)).unwrap();
/// assert_eq!(save, r#"["rope","axe"]"#);
/// let read: Vec<RowId<Item>> = with_names(&set, || ron::from_str(&save)).unwrap();
/// assert_eq!(read, bag);
/// ```
pub fn with_names<R>(set: &TableSet, f: impl FnOnce() -> R) -> R {
    scoped(&set.0, false, f)
}

/// Runs `f` with each reference written looked up in `tables`
/// ([`walked`]).
pub(super) fn walking<R>(tables: &Arc<Tables>, f: impl FnOnce() -> R) -> R {
    scoped(tables, true, f)
}

fn scoped<R>(tables: &Arc<Tables>, walk: bool, f: impl FnOnce() -> R) -> R {
    /// Puts the outer scope back, also when `f` panics.
    struct Restore(Option<Scope>);
    impl Drop for Restore {
        fn drop(&mut self) {
            now::set(self.0.take());
        }
    }
    let _outer = Restore(now::get());
    now::set(Some(Scope {
        tables: Arc::clone(tables),
        walk,
    }));
    f()
}

/// The tables of [`with_names`], inside it.
pub(super) fn current() -> Option<Arc<Tables>> {
    now::get()
        .filter(|scope| !scope.walk)
        .map(|scope| scope.tables)
}

/// What `id` is among the rows of kind `T`, inside [`walking`]; `None`
/// outside it.
pub(super) fn walked<T: Row>(id: &str) -> Option<Found<T>> {
    now::with(|scope| {
        let scope = scope.filter(|scope| scope.walk)?;
        Some(scope.tables.look_up(id))
    })
}

/// The scope current on this thread.
#[cfg(feature = "std")]
mod now {
    use core::cell::RefCell;

    use super::Scope;

    std::thread_local! {
        static NOW: RefCell<Option<Scope>> = const { RefCell::new(None) };
    }

    pub(super) fn get() -> Option<Scope> {
        NOW.with_borrow(Clone::clone)
    }

    /// Runs `f` on the scope, uncopied: a load asks for each reference.
    pub(super) fn with<R>(f: impl FnOnce(Option<&Scope>) -> R) -> R {
        NOW.with_borrow(|scope| f(scope.as_ref()))
    }

    pub(super) fn set(scope: Option<Scope>) {
        NOW.set(scope);
    }
}

#[cfg(not(feature = "std"))]
use one_thread as now;

/// The scope current in a build without `std`, where there is one thread.
/// A `static` can't give an `Arc` back without `unsafe`, so each set's
/// tables are kept for good once a scope names them: a game loads its
/// tables once. Built for the tests too, so they check it.
#[cfg(any(not(feature = "std"), test))]
#[cfg_attr(feature = "std", allow(dead_code, reason = "the tests alone use it"))]
mod one_thread {
    use crate::prelude::*;

    use alloc::sync::Arc;
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

    use once_cell::race::OnceBox;

    use super::{Scope, Tables};

    /// Tables kept, and the next.
    struct Kept {
        tables: Arc<Tables>,
        next: OnceBox<Self>,
    }

    static FIRST: OnceBox<Kept> = OnceBox::new();

    /// 0 outside a scope; else twice the place of its tables among those
    /// kept, counted from 1, and one more in a walk.
    static NOW: AtomicU32 = AtomicU32::new(0);

    pub(super) fn get() -> Option<Scope> {
        let now = NOW.load(Relaxed);
        let mut kept = FIRST.get();
        for _ in 1..(now / 2) {
            kept = kept?.next.get();
        }
        let tables = Arc::clone(&kept.filter(|_| now > 0)?.tables);
        Some(Scope {
            tables,
            walk: now % 2 == 1,
        })
    }

    pub(super) fn with<R>(f: impl FnOnce(Option<&Scope>) -> R) -> R {
        f(get().as_ref())
    }

    pub(super) fn set(scope: Option<Scope>) {
        let now = scope.map_or(0, |scope| place(&scope.tables) * 2 + u32::from(scope.walk));
        NOW.store(now, Relaxed);
    }

    /// The place of `tables` among those kept, counted from 1, kept now if
    /// they weren't.
    fn place(tables: &Arc<Tables>) -> u32 {
        let mut cell = &FIRST;
        let mut place = 1;
        loop {
            let kept = cell.get_or_init(|| {
                Box::new(Kept {
                    tables: Arc::clone(tables),
                    next: OnceBox::new(),
                })
            });
            if Arc::ptr_eq(&kept.tables, tables) {
                return place;
            }
            cell = &kept.next;
            place += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_without_std_keeps_each_scope_and_puts_the_outer_one_back() {
        let (a, b) = (Arc::new(Tables::default()), Arc::new(Tables::default()));
        let scope = |tables: &Arc<Tables>, walk| Scope {
            tables: Arc::clone(tables),
            walk,
        };
        let now = || {
            let scope = one_thread::get()?;
            Some((
                Arc::ptr_eq(&scope.tables, &a),
                Arc::ptr_eq(&scope.tables, &b),
                scope.walk,
            ))
        };
        assert_eq!(now(), None);
        one_thread::set(Some(scope(&a, true)));
        assert_eq!(now(), Some((true, false, true)));
        one_thread::set(Some(scope(&b, false)));
        assert_eq!(now(), Some((false, true, false)));
        one_thread::set(Some(scope(&b, true)));
        assert_eq!(now(), Some((false, true, true)));
        // Tables kept already are found again, not kept twice.
        one_thread::set(Some(scope(&a, false)));
        assert_eq!(now(), Some((true, false, false)));
        assert_eq!(Arc::strong_count(&a), 2);
        one_thread::set(None);
        assert_eq!(now(), None);
    }
}
