//! The time a frame may spend on work cut in slices ([`WorkSlice`]): the
//! backend measures it, and a screen asks whether some is left
//! ([`Ctx::work_time`](crate::Ctx::work_time)) between two slices, never
//! its rules. Where nothing measures it (the test Harness, the tools, a
//! run being recorded or played back) none is left after the first slice,
//! so those runs do the same work in the same frames every time.
//!
//! ```
//! use shuyi_ui::perf::PerfClock;
//! use shuyi_ui::work::{WorkSlice, WorkTime};
//!
//! /// Works off `left` pieces: at least one a frame.
//! fn some(left: &mut u32, mut work: WorkTime) {
//!     while *left > 0 {
//!         *left -= 1;
//!         if !work.is_left() {
//!             break;
//!         }
//!     }
//! }
//!
//! let mut left = 10;
//! some(&mut left, WorkTime::none());
//! assert_eq!(left, 9);
//! // Half a millisecond, on a test's clock: each read of it moves it on.
//! some(&mut left, WorkSlice::new(500, PerfClock::fake()).start());
//! assert_eq!(left, 7);
//! ```

use crate::perf::PerfClock;

/// How long one frame may run work cut in slices for, and the clock that
/// times it: the platform's part (`shuyi_platform::Platform::work_slice`).
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct WorkSlice {
    /// The time, in microseconds, from when the work starts.
    pub length_us: u64,
    /// The clock it is timed by.
    pub clock: PerfClock,
}

impl WorkSlice {
    /// A slice of `length_us` microseconds, timed by `clock`.
    pub const fn new(length_us: u64, clock: PerfClock) -> Self {
        Self { length_us, clock }
    }

    /// The work's time, from now.
    #[must_use]
    pub fn start(mut self) -> WorkTime {
        let end = self.clock.read().saturating_add(self.length_us);
        WorkTime {
            until: Some((self.clock, end)),
        }
    }
}

/// The time left in this frame for work cut in slices
/// ([`Ctx::work_time`](crate::Ctx::work_time)). Do a slice, then ask it
/// before each further one, so a frame always does at least one.
#[derive(Debug, Clone)]
pub struct WorkTime {
    /// The clock, and its time at the end; `None` where nothing measures.
    until: Option<(PerfClock, u64)>,
}

impl WorkTime {
    /// No time past the first slice: what a run with no clock has.
    pub const fn none() -> Self {
        Self { until: None }
    }

    /// Whether there is time for another slice.
    pub fn is_left(&mut self) -> bool {
        self.until
            .as_mut()
            .is_some_and(|(clock, end)| clock.read() < *end)
    }
}
