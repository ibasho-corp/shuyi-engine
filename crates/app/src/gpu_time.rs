//! How long the graphics chip takes to draw a frame (ticket 4631), for the
//! line the player turns on (`Settings::show_frame_rate`): the mean of each
//! second's frames, which [`run_app`](crate::run_app)'s loop reports in
//! `Pacing::gpu_us`. Native only: a browser rounds these times or refuses
//! them.
//!
//! The chip times its own work between a query's begin and its end
//! (OpenGL's `GL_TIME_ELAPSED`), and has the answer some frames later. So a
//! few queries take turns ([`SLOTS`]), each read once its answer is there
//! and never waited for; while none is free, a frame isn't timed. While the
//! line is off, and where the chip has no such timer, no query is made.
//!
//! One query runs at a time in OpenGL. Nothing turns on macroquad's own
//! (`telemetry::sample_gpu_queries`), which would be a second.

mod gl;

pub(crate) use gl::Gl;

/// How many queries take turns: a driver answers two or three frames late.
/// *Tunable.*
const SLOTS: usize = 4;

/// How long each mean is taken over, in seconds.
const SECOND: f64 = 1.0;

/// The names of the queries, as the driver gave them.
type Ids = [u32; SLOTS];

/// The chip's timer queries: [`Gl`], or a test's.
pub(crate) trait Queries {
    /// Whether the chip has them. Asked once, before any other call.
    fn supported(&mut self) -> bool;
    /// Makes the queries: `None` if the driver gave none.
    fn make(&mut self) -> Option<Ids>;
    /// Starts timing with `id`, which has no answer to come.
    fn begin(&mut self, id: u32);
    /// Stops the timing begun last.
    fn end(&mut self);
    /// What `id` timed, in nanoseconds, if the answer is there.
    fn answer(&mut self, id: u32) -> Option<u64>;
    /// Deletes the queries, their answers come or not.
    fn delete(&mut self, ids: &Ids);
}

/// The timer: off until a frame asks for it.
#[derive(Debug, Default)]
pub(crate) struct GpuTimer<Q> {
    queries: Q,
    /// Whether the chip has timer queries, once asked.
    supported: Option<bool>,
    running: Option<Running>,
}

/// The timer while it is on.
#[derive(Debug)]
struct Running {
    ids: Ids,
    /// Which of them have an answer to come.
    waiting: [bool; SLOTS],
    /// Whether one times the frame being drawn.
    timing: bool,
    mean: Mean,
}

/// The mean of the last whole second's times.
#[derive(Debug, Default)]
struct Mean {
    /// When the second being added up began.
    since: f64,
    /// Its times so far, in nanoseconds, and how many.
    sum: u64,
    count: u32,
    /// The mean of the second before, in microseconds.
    last: Option<u32>,
}

impl Mean {
    fn add(&mut self, ns: u64) {
        self.sum = self.sum.saturating_add(ns);
        self.count += 1;
    }

    /// The time is `now`, in seconds: once the second is over, its mean is
    /// the last (`None` if no answer came in it), and the next begins.
    fn tick(&mut self, now: f64) {
        if now - self.since < SECOND {
            return;
        }
        self.last = self
            .sum
            .checked_div(u64::from(self.count))
            .map(|ns| u32::try_from(ns.saturating_add(500) / 1_000).unwrap_or(u32::MAX));
        (self.since, self.sum, self.count) = (now, 0, 0);
    }
}

impl<Q: Queries> GpuTimer<Q> {
    /// Before a frame is drawn, at `now` in seconds: times it if `on` and a
    /// query is free, and reads the answers that came. Off, it forgets all
    /// it measured.
    pub(crate) fn begin(&mut self, on: bool, now: f64) {
        if !on {
            if let Some(running) = self.running.take() {
                self.queries.delete(&running.ids);
            }
            return;
        }
        let queries = &mut self.queries;
        if !*self.supported.get_or_insert_with(|| queries.supported()) {
            return;
        }
        if self.running.is_none() {
            let Some(ids) = queries.make() else {
                self.supported = Some(false);
                return;
            };
            self.running = Some(Running {
                ids,
                waiting: [false; SLOTS],
                timing: false,
                mean: Mean {
                    since: now,
                    ..Mean::default()
                },
            });
        }
        let Some(running) = &mut self.running else {
            return;
        };
        for (&id, waiting) in running.ids.iter().zip(&mut running.waiting) {
            if *waiting && let Some(ns) = queries.answer(id) {
                *waiting = false;
                // A driver that can't tell says 0: no frame takes none.
                if ns > 0 {
                    running.mean.add(ns);
                }
            }
        }
        running.mean.tick(now);
        let mut slots = running.ids.iter().zip(&mut running.waiting);
        if let Some((&id, waiting)) = slots.find(|(_, waiting)| !**waiting) {
            queries.begin(id);
            *waiting = true;
            running.timing = true;
        }
    }

    /// Once the frame is drawn: if it is timed, `flush` sends what macroquad
    /// still holds of it to the chip, and the timing stops.
    pub(crate) fn end(&mut self, flush: impl FnOnce()) {
        let timing = (self.running.as_mut()).is_some_and(|r| core::mem::take(&mut r.timing));
        if timing {
            flush();
            self.queries.end();
        }
    }

    /// The mean of the last whole second, in microseconds, for
    /// `Pacing::gpu_us`.
    pub(crate) fn mean_us(&self) -> Option<u32> {
        self.running.as_ref()?.mean.last
    }
}

/// Whether a context whose version text is `version` has `GL_TIME_ELAPSED`
/// and the calls that read it: OpenGL 3.3, or an older one that
/// `names_extension` (`GL_ARB_timer_query`, asked with its version). Not
/// OpenGL ES, whose extension has calls of other names.
fn has_timer(version: &str, names_extension: impl FnOnce((u32, u32)) -> bool) -> bool {
    desktop_version(version).is_some_and(|v| v >= (3, 3) || names_extension(v))
}

/// The major and minor version a desktop OpenGL's version text starts with:
/// `4.6.0 NVIDIA 560.94`, `3.1 Mesa 24.0`. `None` for OpenGL ES, WebGL and
/// Metal (an empty text).
fn desktop_version(text: &str) -> Option<(u32, u32)> {
    let number = text.split_whitespace().next()?;
    let mut parts = number.split('.').map(str::parse);
    match (parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor))) => Some((major, minor)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
