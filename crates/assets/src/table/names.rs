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
    job: Job,
}

/// What a scope's tables are current for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    /// A game's save, in [`with_names`].
    Names,
    /// Finding the row of each reference, in [`walking`].
    Walk,
    /// Checking that each reference kept its row, in [`checking`].
    Check,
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
    scoped(&set.0, Job::Names, f)
}

/// Runs `f` with each reference written looked up in `tables`
/// ([`walked`]).
pub(super) fn walking<R>(tables: &Arc<Tables>, f: impl FnOnce() -> R) -> R {
    scoped(tables, Job::Walk, f)
}

/// Runs `f`, after [`walking`] found every row, with each reference written
/// asked whether it kept its own ([`Found::Kept`]).
pub(super) fn checking<R>(tables: &Arc<Tables>, f: impl FnOnce() -> R) -> R {
    scoped(tables, Job::Check, f)
}

fn scoped<R>(tables: &Arc<Tables>, job: Job, f: impl FnOnce() -> R) -> R {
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
        job,
    }));
    f()
}

/// The tables of [`with_names`], inside it.
pub(super) fn current() -> Option<Arc<Tables>> {
    now::get()
        .filter(|scope| scope.job == Job::Names)
        .map(|scope| scope.tables)
}

/// What `id` is among the rows of kind `T`, inside [`walking`] and
/// [`checking`]; `None` outside them.
pub(super) fn walked<T: Row>(id: &str) -> Option<Found<T>> {
    now::with(|scope| {
        let scope = scope?;
        match scope.job {
            Job::Names => None,
            Job::Walk => Some(scope.tables.look_up(id)),
            Job::Check => Some(Found::Kept),
        }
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

    use super::{Job, Scope, Tables};

    /// Tables kept, and the next.
    struct Kept {
        tables: Arc<Tables>,
        next: OnceBox<Self>,
    }

    static FIRST: OnceBox<Kept> = OnceBox::new();

    /// 0 outside a scope; else three times the place of its tables among
    /// those kept, counted from 1, and its job's number.
    static NOW: AtomicU32 = AtomicU32::new(0);

    pub(super) fn get() -> Option<Scope> {
        let now = NOW.load(Relaxed);
        let mut kept = FIRST.get();
        for _ in 1..(now / 3) {
            kept = kept?.next.get();
        }
        let tables = Arc::clone(&kept.filter(|_| now > 0)?.tables);
        Some(Scope {
            tables,
            job: match now % 3 {
                0 => Job::Names,
                1 => Job::Walk,
                _ => Job::Check,
            },
        })
    }

    pub(super) fn with<R>(f: impl FnOnce(Option<&Scope>) -> R) -> R {
        f(get().as_ref())
    }

    pub(super) fn set(scope: Option<Scope>) {
        let now = scope.map_or(0, |scope| place(&scope.tables) * 3 + scope.job as u32);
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
        let scope = |tables: &Arc<Tables>, job| Scope {
            tables: Arc::clone(tables),
            job,
        };
        let now = || {
            let scope = one_thread::get()?;
            Some((
                Arc::ptr_eq(&scope.tables, &a),
                Arc::ptr_eq(&scope.tables, &b),
                scope.job,
            ))
        };
        assert_eq!(now(), None);
        one_thread::set(Some(scope(&a, Job::Walk)));
        assert_eq!(now(), Some((true, false, Job::Walk)));
        one_thread::set(Some(scope(&b, Job::Names)));
        assert_eq!(now(), Some((false, true, Job::Names)));
        one_thread::set(Some(scope(&b, Job::Check)));
        assert_eq!(now(), Some((false, true, Job::Check)));
        // Tables kept already are found again, not kept twice.
        one_thread::set(Some(scope(&a, Job::Names)));
        assert_eq!(now(), Some((true, false, Job::Names)));
        assert_eq!(Arc::strong_count(&a), 2);
        one_thread::set(None);
        assert_eq!(now(), None);
    }
}
