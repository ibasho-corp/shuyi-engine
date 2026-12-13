//! What a system's parameters borrow: the columns and resources each reads
//! or writes, so the schedule refuses a system whose parameters clash
//! before it runs (ADR-0189 §2), and 2108's parallel schedule knows which
//! systems may run at once.

use alloc::vec::Vec;
use core::any::{TypeId, type_name};

/// A column or a resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Component(TypeId),
    Resource(TypeId),
}

/// One parameter's borrow of one part.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Use {
    /// The parameter's type, for a message.
    pub(crate) param_name: &'static str,
    pub(crate) part: Part,
    /// The part's type, for a message.
    pub(crate) part_name: &'static str,
    pub(crate) write: bool,
}

/// The borrows of one system's parameters, in their order.
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct Access {
    param_name: &'static str,
    uses: Vec<Use>,
}

impl Access {
    /// The next parameter's borrows follow: parameter `P`'s.
    pub(crate) fn start<P>(&mut self) {
        self.param_name = type_name::<P>();
    }

    /// The parameter reads component `T` (or writes it, `write`).
    pub(crate) fn component<T: 'static>(&mut self, write: bool) {
        self.add(Part::Component(TypeId::of::<T>()), type_name::<T>(), write);
    }

    /// The parameter reads resource `T` (or writes it, `write`).
    pub(crate) fn resource<T: 'static>(&mut self, write: bool) {
        self.add(Part::Resource(TypeId::of::<T>()), type_name::<T>(), write);
    }

    fn add(&mut self, part: Part, part_name: &'static str, write: bool) {
        self.uses.push(Use {
            param_name: self.param_name,
            part,
            part_name,
            write,
        });
    }

    /// The first two borrows that clash: one part, one of them a write,
    /// whatever the parameters' filters (a borrow is of a whole column).
    pub(crate) fn clash(&self) -> Option<(Use, Use)> {
        self.uses.iter().enumerate().find_map(|(at, first)| {
            self.uses[at + 1..]
                .iter()
                .find(|second| second.part == first.part && (first.write || second.write))
                .map(|second| (*first, *second))
        })
    }
}
