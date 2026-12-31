//! The scope a set's rows are named in: a [`RowId`](super::RowId) is
//! written by name, and a [`RowRef`](super::RowRef) finds its row, through
//! the tables current on the thread.
use crate::prelude::*;

use alloc::sync::Arc;

use super::changes::{Change, Log, RowChanges};
use super::set::{Found, TableSet, Tables};
use super::{Row, RowId};

/// The tables current on a thread, and what for.
#[derive(Clone)]
pub(super) struct Scope {
    pub(super) tables: Arc<Tables>,
    job: Job,
    /// Where the changes met are kept, inside [`with_changes`].
    log: Option<Arc<Log>>,
}

impl Scope {
    /// The row with id `id`, or the one that had it before, which is noted.
    pub(super) fn find<T: Row>(&self, id: &str) -> Option<RowId<T>> {
        self.tables.find(id).or_else(|| {
            let (row, now) = self.tables.renamed::<T>(id)?;
            self.note::<T>(id, Some(now));
            Some(row)
        })
    }

    /// Notes that `id` is no row's now, but the one's called `now` if there
    /// is one.
    pub(super) fn note<T: Row>(&self, id: &str, now: Option<&str>) {
        if let Some(log) = &self.log {
            log.note(&Change {
                kind: T::NAME,
                id: id.to_owned(),
                now: now.map(ToOwned::to_owned),
            });
        }
    }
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
    scoped(&set.0, Job::Names, None, f)
}

/// [`with_names`] around reading a save, with what the save named that has
/// changed since: the rows it called by an id they had before
/// ([`Row::was`]), and the ids it keeps as
/// [`SavedRow::Lost`](super::SavedRow::Lost).
///
/// An id is noted as it is read, also when the read then fails. A
/// `with_names` inside `f` adds to these changes; a `with_changes` inside
/// keeps its own.
///
/// ```
/// # use serde::{Deserialize, Serialize};
/// # use shuyi_assets::{Bundle, Formats, Layer, ron::Ron};
/// # use shuyi_assets::table::{Row, RowId, SavedRow, Table, TableSet, with_changes, with_names};
/// #[derive(Serialize, Deserialize)]
/// struct Item {
///     id: String,
///     #[serde(default)]
///     was: Vec<String>,
/// }
///
/// impl Row for Item {
///     const NAME: &str = "item";
///
///     fn id(&self) -> &str {
///         &self.id
///     }
///
///     fn was(&self) -> &[String] {
///         &self.was
///     }
/// }
///
/// # static FILES: &[(&str, &[u8])] =
/// #     &[("items.ron", br#"[(id: "rope"), (id: "hatchet", was: ["axe"])]"#)];
/// # let bundle = Bundle::new(vec![Layer::table("base", FILES)]);
/// # let mut formats = Formats::new();
/// # formats.register(Ron::<Table<Item>>::new()).unwrap();
/// # let set = TableSet::load(&formats, &bundle).file::<Item>("items").finish().unwrap();
/// // The axe is a hatchet now, and the lamp is gone.
/// let save = r#"["axe","lamp","axe"]"#;
/// let (bag, changes) = with_changes(&set, || ron::from_str::<Vec<SavedRow<Item>>>(save));
/// let bag = bag.unwrap();
/// let hatchet = SavedRow::Known(RowId::new(1));
/// assert_eq!(bag, [hatchet.clone(), SavedRow::Lost("lamp".into()), hatchet]);
/// assert_eq!((&*changes.renamed[0].was, &*changes.renamed[0].now), ("axe", "hatchet"));
/// assert_eq!(changes.lost[0].id, "lamp");
/// let again = with_names(&set, || ron::to_string(&bag)).unwrap();
/// assert_eq!(again, r#"["hatchet","lamp","hatchet"]"#);
/// ```
pub fn with_changes<R>(set: &TableSet, f: impl FnOnce() -> R) -> (R, RowChanges) {
    let log = Arc::new(Log::default());
    let read = scoped(&set.0, Job::Names, Some(Arc::clone(&log)), f);
    (read, log.changes())
}

/// Runs `f` with each reference written looked up in `tables`
/// ([`walked`]).
pub(super) fn walking<R>(tables: &Arc<Tables>, f: impl FnOnce() -> R) -> R {
    scoped(tables, Job::Walk, None, f)
}

/// Runs `f`, after [`walking`] found every row, with each reference written
/// asked whether it kept its own ([`Found::Kept`]).
pub(super) fn checking<R>(tables: &Arc<Tables>, f: impl FnOnce() -> R) -> R {
    scoped(tables, Job::Check, None, f)
}

/// Runs `f` with `tables` current. Its changes go to `log`, or to the outer
/// scope's.
fn scoped<R>(tables: &Arc<Tables>, job: Job, log: Option<Arc<Log>>, f: impl FnOnce() -> R) -> R {
    /// Puts the outer scope back, also when `f` panics.
    struct Restore(Option<Scope>);
    impl Drop for Restore {
        fn drop(&mut self) {
            now::set(self.0.take());
        }
    }
    let outer = Restore(now::get());
    let log = log.or_else(|| outer.0.as_ref()?.log.clone());
    now::set(Some(Scope {
        tables: Arc::clone(tables),
        job,
        log,
    }));
    f()
}

/// The scope of [`with_names`], inside it.
pub(super) fn current() -> Option<Scope> {
    now::get().filter(|scope| scope.job == Job::Names)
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
/// tables once. So are the changes of each [`with_changes`](super::with_changes),
/// a few bytes for each save read. Built for the tests too, so they check it.
#[cfg(any(not(feature = "std"), test))]
#[cfg_attr(feature = "std", allow(dead_code, reason = "the tests alone use it"))]
mod one_thread {
    use crate::prelude::*;

    use alloc::sync::Arc;
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

    use once_cell::race::OnceBox;

    use super::{Job, Log, Scope, Tables};

    /// Tables kept with where their changes go, and the next.
    struct Kept {
        tables: Arc<Tables>,
        log: Option<Arc<Log>>,
        next: OnceBox<Self>,
    }

    static FIRST: OnceBox<Kept> = OnceBox::new();

    /// 0 outside a scope; else three times the place of its [`Kept`] among
    /// those kept, counted from 1, and its job's number.
    static NOW: AtomicU32 = AtomicU32::new(0);

    pub(super) fn get() -> Option<Scope> {
        let now = NOW.load(Relaxed);
        let mut kept = FIRST.get();
        for _ in 1..(now / 3) {
            kept = kept?.next.get();
        }
        let kept = kept.filter(|_| now > 0)?;
        Some(Scope {
            tables: Arc::clone(&kept.tables),
            log: kept.log.clone(),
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
        let now = scope.map_or(0, |scope| place(&scope) * 3 + scope.job as u32);
        NOW.store(now, Relaxed);
    }

    /// The place of `scope`'s tables and log among those kept, counted from
    /// 1, kept now if they weren't.
    fn place(scope: &Scope) -> u32 {
        let log = scope.log.as_ref().map(Arc::as_ptr);
        let mut cell = &FIRST;
        let mut place = 1;
        loop {
            let kept = cell.get_or_init(|| {
                Box::new(Kept {
                    tables: Arc::clone(&scope.tables),
                    log: scope.log.clone(),
                    next: OnceBox::new(),
                })
            });
            let same = Arc::ptr_eq(&kept.tables, &scope.tables);
            if same && kept.log.as_ref().map(Arc::as_ptr) == log {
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
            log: None,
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
        // The same tables with a log are kept beside them, log and all.
        let log = Arc::new(Log::default());
        let logged = Scope {
            log: Some(Arc::clone(&log)),
            ..scope(&a, Job::Names)
        };
        one_thread::set(Some(logged.clone()));
        assert_eq!(now(), Some((true, false, Job::Names)));
        let kept = one_thread::get().and_then(|scope| scope.log);
        assert!(kept.is_some_and(|kept| Arc::ptr_eq(&kept, &log)));
        one_thread::set(Some(logged));
        assert_eq!(Arc::strong_count(&log), 2);
        one_thread::set(Some(scope(&a, Job::Names)));
        assert!(one_thread::get().is_some_and(|scope| scope.log.is_none()));
        one_thread::set(None);
        assert_eq!(now(), None);
    }
}
