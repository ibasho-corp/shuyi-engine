//! Every table's ids, and the scope they are read in: a [`RowId`] is
//! written by name, and a [`RowRef`](super::RowRef) finds its row, through
//! the names current on the thread.
use crate::prelude::*;

use alloc::sync::Arc;
use core::any::TypeId;

use super::{Row, RowId, Table, TableSet};

/// One table's ids.
struct Kind {
    row: TypeId,
    /// Each row's id, by its number.
    ids: Vec<Box<str>>,
    /// The rows' numbers, sorted by id.
    by_id: Vec<u32>,
    /// Whether every file of the table was read.
    whole: bool,
}

/// Every table's ids.
#[derive(Default)]
pub(super) struct Names(Vec<Kind>);

/// What a reference's id is, among the tables.
pub(super) enum Found<T> {
    /// The row that has it.
    Row(RowId<T>),
    /// Its table was read whole, and no row has it.
    NoRow,
    /// Its table has a file that didn't read, which may have it.
    Unsure,
    /// No table of its kind was loaded.
    NoTable,
}

impl Names {
    /// Adds the ids of `table`, `whole` when each of its files was read.
    pub(super) fn add<T: Row>(&mut self, table: &Table<T>, whole: bool) {
        self.0.push(Kind {
            row: TypeId::of::<T>(),
            ids: table.rows.iter().map(|row| row.id().into()).collect(),
            by_id: table.by_id.clone(),
            whole,
        });
    }

    fn kind<T: Row>(&self) -> Option<&Kind> {
        self.0.iter().find(|kind| kind.row == TypeId::of::<T>())
    }

    /// The id of row `row`.
    pub(super) fn name<T: Row>(&self, row: RowId<T>) -> Option<&str> {
        Some(self.kind::<T>()?.ids.get(row.place())?)
    }

    /// The row with id `id`.
    pub(super) fn find<T: Row>(&self, id: &str) -> Option<RowId<T>> {
        match self.look_up(id) {
            Found::Row(row) => Some(row),
            Found::NoRow | Found::Unsure | Found::NoTable => None,
        }
    }

    /// What `id` is among the rows of kind `T`.
    pub(super) fn look_up<T: Row>(&self, id: &str) -> Found<T> {
        let Some(kind) = self.kind::<T>() else {
            return Found::NoTable;
        };
        let id_of = |row: u32| kind.ids.get(RowId::<T>::new(row).place());
        let from = kind
            .by_id
            .partition_point(|&row| id_of(row).is_some_and(|other| **other < *id));
        match kind.by_id.get(from) {
            Some(&row) if id_of(row).is_some_and(|other| **other == *id) => {
                Found::Row(RowId::new(row))
            }
            _ if kind.whole => Found::NoRow,
            _ => Found::Unsure,
        }
    }
}

/// The names current on a thread, and what for.
#[derive(Clone)]
struct Scope {
    names: Arc<Names>,
    /// Whether a [`TableSet`] is looking for its rows' references.
    walk: bool,
}

/// Runs `f` with each [`RowId`] written and read by name in a text format,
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
    scoped(set.names(), false, f)
}

/// Runs `f` with each reference written looked up in `names`
/// ([`walked`]).
pub(super) fn walking<R>(names: &Arc<Names>, f: impl FnOnce() -> R) -> R {
    scoped(names, true, f)
}

fn scoped<R>(names: &Arc<Names>, walk: bool, f: impl FnOnce() -> R) -> R {
    /// Puts the outer scope back, also when `f` panics.
    struct Restore(Option<Scope>);
    impl Drop for Restore {
        fn drop(&mut self) {
            now::set(self.0.take());
        }
    }
    let _outer = Restore(now::get());
    now::set(Some(Scope {
        names: Arc::clone(names),
        walk,
    }));
    f()
}

/// The names of [`with_names`], inside it.
pub(super) fn current() -> Option<Arc<Names>> {
    now::get()
        .filter(|scope| !scope.walk)
        .map(|scope| scope.names)
}

/// The names of [`walking`], inside it.
pub(super) fn walked() -> Option<Arc<Names>> {
    now::get()
        .filter(|scope| scope.walk)
        .map(|scope| scope.names)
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

    pub(super) fn set(scope: Option<Scope>) {
        NOW.set(scope);
    }
}

#[cfg(not(feature = "std"))]
use one_thread as now;

/// The scope current in a build without `std`, where there is one thread.
/// A `static` can't give an `Arc` back without `unsafe`, so each set's
/// names are kept for good once a scope names them: a game loads its
/// tables once. Built for the tests too, so they check it.
#[cfg(any(not(feature = "std"), test))]
#[cfg_attr(feature = "std", allow(dead_code, reason = "the tests alone use it"))]
mod one_thread {
    use crate::prelude::*;

    use alloc::sync::Arc;
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

    use once_cell::race::OnceBox;

    use super::{Names, Scope};

    /// Names kept, and the next.
    struct Kept {
        names: Arc<Names>,
        next: OnceBox<Self>,
    }

    static FIRST: OnceBox<Kept> = OnceBox::new();

    /// 0 outside a scope; else twice the place of its names among those
    /// kept, counted from 1, and one more in a walk.
    static NOW: AtomicU32 = AtomicU32::new(0);

    pub(super) fn get() -> Option<Scope> {
        let now = NOW.load(Relaxed);
        let mut kept = FIRST.get();
        for _ in 1..(now / 2) {
            kept = kept?.next.get();
        }
        let names = Arc::clone(&kept.filter(|_| now > 0)?.names);
        Some(Scope {
            names,
            walk: now % 2 == 1,
        })
    }

    pub(super) fn set(scope: Option<Scope>) {
        let now = scope.map_or(0, |scope| place(&scope.names) * 2 + u32::from(scope.walk));
        NOW.store(now, Relaxed);
    }

    /// The place of `names` among those kept, counted from 1, kept now if
    /// they weren't.
    fn place(names: &Arc<Names>) -> u32 {
        let mut cell = &FIRST;
        let mut place = 1;
        loop {
            let kept = cell.get_or_init(|| {
                Box::new(Kept {
                    names: Arc::clone(names),
                    next: OnceBox::new(),
                })
            });
            if Arc::ptr_eq(&kept.names, names) {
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
        let (a, b) = (Arc::new(Names::default()), Arc::new(Names::default()));
        let scope = |names: &Arc<Names>, walk| Scope {
            names: Arc::clone(names),
            walk,
        };
        let now = || {
            let scope = one_thread::get()?;
            Some((
                Arc::ptr_eq(&scope.names, &a),
                Arc::ptr_eq(&scope.names, &b),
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
        // Names kept already are found again, not kept twice.
        one_thread::set(Some(scope(&a, false)));
        assert_eq!(now(), Some((true, false, false)));
        assert_eq!(Arc::strong_count(&a), 2);
        one_thread::set(None);
        assert_eq!(now(), None);
    }
}
