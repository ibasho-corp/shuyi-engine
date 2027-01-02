//! The timer over a chip of our own.

use super::*;

/// A chip whose queries answer `late` frames after they ended, or never.
#[derive(Debug)]
struct Fake {
    version: &'static str,
    extension: bool,
    late: Option<u32>,
    /// What each frame takes, in nanoseconds.
    ns: u64,
    /// The calls of queries, but for `supported`.
    calls: u32,
    /// The frames timed.
    timed: u32,
    /// The query timing now.
    active: Option<u32>,
    /// Each query that ended: its name, what it timed and the frames until
    /// its answer.
    ended: Vec<(u32, u64, Option<u32>)>,
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            version: "4.6.0 NVIDIA 560.94",
            extension: false,
            late: Some(1),
            ns: 2_300_000,
            calls: 0,
            timed: 0,
            active: None,
            ended: Vec::new(),
        }
    }
}

impl Queries for Fake {
    fn supported(&mut self) -> bool {
        has_timer(self.version, |_| self.extension)
    }

    fn make(&mut self) -> Option<Ids> {
        self.calls += 1;
        Some([11, 12, 13, 14])
    }

    fn begin(&mut self, id: u32) {
        self.calls += 1;
        assert_eq!(self.active, None, "one at a time");
        let waits = self.ended.iter().any(|(ended, ..)| *ended == id);
        assert!(!waits, "{id} has an answer to come");
        self.active = Some(id);
    }

    fn end(&mut self) {
        self.calls += 1;
        self.timed += 1;
        let id = self.active.take().expect("one that began");
        self.ended.push((id, self.ns, self.late));
    }

    fn answer(&mut self, id: u32) -> Option<u64> {
        self.calls += 1;
        let at =
            (self.ended.iter()).position(|&(ended, _, left)| ended == id && left == Some(0))?;
        Some(self.ended.remove(at).1)
    }

    fn delete(&mut self, _: &Ids) {
        self.calls += 1;
        assert_eq!(self.active, None, "none deleted while it times");
        self.ended.clear();
    }
}

type Timer = GpuTimer<Fake>;

fn timer(fake: Fake) -> Timer {
    GpuTimer {
        queries: fake,
        supported: None,
        running: None,
    }
}

/// `frames` frames at 64 a second from the frame `from` on, with the line
/// `on` or off: what each reported.
fn play(timer: &mut Timer, on: bool, from: u32, frames: u32) -> Vec<Option<u32>> {
    (from..from + frames)
        .map(|frame| {
            for (.., left) in &mut timer.queries.ended {
                *left = left.map(|left| left.saturating_sub(1));
            }
            timer.begin(on, f64::from(frame) / 64.0);
            timer.end(|| ());
            timer.mean_us()
        })
        .collect()
}

#[test]
fn the_mean_of_a_second_is_reported_once_it_is_over() {
    let mut timer = timer(Fake::default());
    let first = play(&mut timer, true, 0, 64);
    assert!(first.iter().all(Option::is_none), "{first:?}");
    assert_eq!(play(&mut timer, true, 64, 1), [Some(2_300)]);
}

#[test]
fn a_report_changes_at_most_once_a_second() {
    let mut timer = timer(Fake::default());
    let mut reports = Vec::new();
    for frame in 0..64 * 10 {
        // Another time in each frame.
        timer.queries.ns = 1_000_000 + u64::from(frame) * 10_000;
        reports.extend(play(&mut timer, true, frame, 1));
    }
    let changes = reports.windows(2).filter(|w| w[0] != w[1]).count();
    assert_eq!(changes, 9);
}

#[test]
fn off_no_query_is_made() {
    let mut timer = timer(Fake::default());
    play(&mut timer, false, 0, 200);
    assert_eq!(timer.queries.calls, 0);
    play(&mut timer, true, 200, 100);
    assert!(timer.mean_us().is_some());
    // Turned off, the queries go, and that is the last call.
    assert_eq!(play(&mut timer, false, 300, 1), [None]);
    let calls = timer.queries.calls;
    play(&mut timer, false, 301, 200);
    assert_eq!(timer.queries.calls, calls);
    // On again, it starts a second of its own.
    assert_eq!(play(&mut timer, true, 501, 64), [None; 64]);
    assert_eq!(play(&mut timer, true, 565, 1), [Some(2_300)]);
}

#[test]
fn an_answer_three_frames_late_leaves_no_frame_untimed() {
    let mut timer = timer(Fake {
        late: Some(3),
        ..Fake::default()
    });
    play(&mut timer, true, 0, 128);
    assert_eq!(timer.queries.timed, 128);
    assert_eq!(timer.mean_us(), Some(2_300));
}

#[test]
fn later_than_the_queries_take_turns_some_frames_are_not_timed() {
    let mut timer = timer(Fake {
        late: Some(8),
        ..Fake::default()
    });
    play(&mut timer, true, 0, 128);
    assert_eq!(timer.queries.timed, 64, "4 of each 8");
    assert_eq!(timer.mean_us(), Some(2_300));
}

#[test]
fn an_answer_that_never_comes_stops_nothing() {
    let mut timer = timer(Fake {
        late: None,
        ..Fake::default()
    });
    let reports = play(&mut timer, true, 0, 200);
    assert!(reports.iter().all(Option::is_none));
    assert_eq!(timer.queries.timed, 4, "then none is free");
    // One lost: the others go on without it.
    timer.queries.ended.truncate(1);
    timer.queries.late = Some(1);
    if let Some(running) = &mut timer.running {
        running.waiting = [true, false, false, false];
    }
    play(&mut timer, true, 200, 128);
    assert_eq!(timer.mean_us(), Some(2_300));
}

#[test]
fn a_second_without_an_answer_has_no_mean() {
    let mut timer = timer(Fake::default());
    play(&mut timer, true, 0, 65);
    assert_eq!(timer.mean_us(), Some(2_300));
    timer.queries.late = None;
    play(&mut timer, true, 65, 128);
    assert_eq!(timer.mean_us(), None);
}

#[test]
fn a_time_of_zero_is_none() {
    let mut timer = timer(Fake {
        ns: 0,
        ..Fake::default()
    });
    play(&mut timer, true, 0, 128);
    assert_eq!(timer.mean_us(), None);
}

#[test]
fn the_mean_is_rounded_and_never_overflows() {
    let mean = |times: &[u64]| {
        let mut mean = Mean::default();
        for &ns in times {
            mean.add(ns);
        }
        mean.tick(1.0);
        mean.last
    };
    assert_eq!(mean(&[1_000, 2_000]), Some(2));
    assert_eq!(mean(&[1_499]), Some(1));
    assert_eq!(mean(&[u64::MAX, u64::MAX]), Some(u32::MAX));
    assert_eq!(mean(&[]), None);
}

#[test]
fn what_is_drawn_is_sent_before_the_timing_stops_and_only_when_timed() {
    let mut timer = timer(Fake::default());
    let mut flushed = 0;
    timer.begin(false, 0.0);
    timer.end(|| flushed += 1);
    assert_eq!(flushed, 0);
    timer.begin(true, 0.0);
    timer.end(|| flushed += 1);
    assert_eq!(flushed, 1);
}

#[test]
fn an_older_context_without_the_extension_makes_no_query() {
    for version in ["3.2.0", "2.1 Metal - 88.1", "OpenGL ES 3.2 Mesa 24.0", ""] {
        let mut timer = timer(Fake {
            version,
            ..Fake::default()
        });
        let reports = play(&mut timer, true, 0, 128);
        assert!(reports.iter().all(Option::is_none), "{version}");
        play(&mut timer, false, 128, 2);
        assert_eq!(timer.queries.calls, 0, "{version}");
    }
    let mut timer = timer(Fake {
        version: "3.2.0",
        extension: true,
        ..Fake::default()
    });
    play(&mut timer, true, 0, 128);
    assert_eq!(timer.mean_us(), Some(2_300));
}

#[test]
fn a_desktop_opengls_version_is_read_from_its_text() {
    for (text, version) in [
        ("4.6.0 NVIDIA 560.94", Some((4, 6))),
        ("4.5 (Compatibility Profile) Mesa 24.0.9", Some((4, 5))),
        ("4.1 Metal - 88.1", Some((4, 1))),
        ("3.10", Some((3, 10))),
        ("2.1.0 - Build 8.15.10", Some((2, 1))),
        ("OpenGL ES 3.2 Mesa 24.0.9", None),
        ("WebGL 2.0", None),
        ("4", None),
        ("", None),
    ] {
        assert_eq!(desktop_version(text), version, "{text}");
    }
}
