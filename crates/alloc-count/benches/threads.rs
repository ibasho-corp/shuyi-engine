//! What the counting allocator costs when several threads allocate at
//! once, against the system's allocator alone (ADR-0263): on 1 thread, on
//! 4, and on one a core. Each thread allocates, grows and frees blocks,
//! and one in sixteen is freed by another thread.
//!
//! ```text
//! cargo bench -p shuyi-alloc-count --bench threads            # the table
//! cargo bench -p shuyi-alloc-count --bench threads -- --parts # and the parts
//! cargo bench -p shuyi-alloc-count --bench threads -- --check # and the budget
//! cargo bench -p shuyi-alloc-count --bench threads -- --check --slow # fails
//! ```
//!
//! Every allocator is measured in the same run, in turn, so the machine's
//! speed and what else runs on it touch them alike. `--check` fails when
//! the counter adds more to a call than its budget, a share of what the
//! system's allocator takes ([`budget`], ADR-0325): CI's `test` job runs it
//! on Windows and Linux. It also fails when that budget would pass
//! [`Shared`], the design this one replaced: each count one atomic word the
//! whole process shares. `--slow` judges [`OneWord`] in the counter's
//! place, the counter with one such word, to see the check fail.

// The allocators are called directly, as a program calls its global one,
// and the process's CPU time has no safe reading.
#![allow(unsafe_code, clippy::print_stdout)]

use std::alloc::{GlobalAlloc, Layout, System, handle_alloc_error};
use std::cell::Cell;
use std::hint::black_box;
use std::process::ExitCode;
use std::sync::Barrier;
use std::sync::atomic::{
    AtomicPtr, AtomicUsize,
    Ordering::{AcqRel, Relaxed},
};
use std::thread::LocalKey;
use std::time::{Duration, Instant};

use shuyi_alloc_count::{CountingAlloc, Tagged, tags};

// Beside this file, so `tests/budget.rs` can test it: a benchmark with a
// `main` of its own runs no `#[test]`.
#[path = "threads/budget.rs"]
mod budget;
use budget::{LINUX, Row, WINDOWS};

/// The counter measured: the one of every debug build.
static COUNTING: CountingAlloc<System, Tagged> = CountingAlloc::with_tags(System);
/// Every count in words the process shares.
static SHARED: Shared<true, true, true> = Shared::new();
/// [`SHARED`] without the peaks.
static NO_PEAK: Shared<true, false, true> = Shared::new();
/// [`SHARED`] without the counts by tag.
static NO_TAGS: Shared<true, true, false> = Shared::new();
/// The totals alone, with no peak.
static TOTALS: Shared<true, false, false> = Shared::new();
/// Each block's header and nothing counted: what a counter that is off
/// would still cost.
static HEADER: Shared<false, false, false> = Shared::new();

/// The counter with one word that all threads share.
static ONE_WORD: OneWord = OneWord {
    counter: CountingAlloc::with_tags(System),
    calls: Alone(AtomicUsize::new(0)),
};

std::thread_local! {
    /// What a thread kept before ADR-0263: its tag, and its own calls.
    static TAG: Cell<u16> = const { Cell::new(0) };
    static ALLOCS: Cell<u32> = const { Cell::new(0) };
    static FREES: Cell<u32> = const { Cell::new(0) };
}

fn count(calls: &'static LocalKey<Cell<u32>>) {
    let _ = calls.try_with(|calls| calls.set(calls.get().saturating_add(1)));
}

/// The counter as it was before ADR-0263: each count one atomic word the
/// whole process shares, and a header in front of each block. `COUNT`
/// counts at all, `PEAK` the peaks too, and `TAGS` by tag too.
struct Shared<const COUNT: bool, const PEAK: bool, const TAGS: bool> {
    calls: AtomicUsize,
    live: AtomicUsize,
    peak: AtomicUsize,
    /// Each tag's live bytes, blocks, allocated bytes and peak.
    tags: [[AtomicUsize; 4]; 256],
}

impl<const COUNT: bool, const PEAK: bool, const TAGS: bool> Shared<COUNT, PEAK, TAGS> {
    const fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            tags: [const { [const { AtomicUsize::new(0) }; 4] }; 256],
        }
    }

    /// The tag current on this thread, for a block's header.
    fn tag() -> u16 {
        if COUNT {
            TAG.try_with(Cell::get).unwrap_or(0)
        } else {
            tags::current()
        }
    }

    fn grew(&self, more: usize) {
        let live = self.live.fetch_add(more, Relaxed).wrapping_add(more);
        if PEAK {
            self.peak.fetch_max(live, Relaxed);
        }
    }

    fn tag_added(&self, tag: u16, size: usize) {
        if TAGS {
            let [live, blocks, allocated, peak] = &self.tags[usize::from(tag.min(255))];
            let now = live.fetch_add(size, Relaxed).wrapping_add(size);
            if PEAK {
                peak.fetch_max(now, Relaxed);
            }
            blocks.fetch_add(1, Relaxed);
            allocated.fetch_add(size, Relaxed);
        }
    }

    fn tag_removed(&self, tag: u16, size: usize) {
        if TAGS {
            let [live, blocks, ..] = &self.tags[usize::from(tag.min(255))];
            live.fetch_sub(size, Relaxed);
            blocks.fetch_sub(1, Relaxed);
        }
    }
}

/// The counter broken on purpose: one word more, which each call changes
/// and all threads share.
struct OneWord {
    counter: CountingAlloc<System, Tagged>,
    calls: Alone,
}

/// A word on cache lines of its own.
#[repr(align(128))]
struct Alone(AtomicUsize);

// SAFETY: each call is the counter's own, unchanged.
unsafe impl GlobalAlloc for OneWord {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.calls.0.fetch_add(1, Relaxed);
        // SAFETY: the caller's own guarantees.
        unsafe { self.counter.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        self.calls.0.fetch_add(1, Relaxed);
        // SAFETY: as `alloc`'s.
        unsafe { self.counter.dealloc(block, layout) }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        self.calls.0.fetch_add(1, Relaxed);
        // SAFETY: as `alloc`'s.
        unsafe { self.counter.realloc(block, layout, new_size) }
    }
}

/// `layout` with 8 bytes in front: every block here is aligned to 8.
fn with_header(layout: Layout) -> Layout {
    Layout::from_size_align(layout.size() + 8, 8).unwrap_or(layout)
}

// SAFETY: every block is `System`'s, 8 bytes after its start, for a layout
// 8 bytes bigger (`with_header`), and goes back the same way.
unsafe impl<const COUNT: bool, const PEAK: bool, const TAGS: bool> GlobalAlloc
    for Shared<COUNT, PEAK, TAGS>
{
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: a size above zero.
        let base = unsafe { System.alloc(with_header(layout)) };
        if base.is_null() {
            return base;
        }
        let tag = Self::tag();
        // SAFETY: the header's 8 bytes are in front of the block.
        let block = unsafe {
            base.add(6).cast::<u16>().write_unaligned(tag);
            base.add(8)
        };
        if COUNT {
            count(&ALLOCS);
            self.calls.fetch_add(1, Relaxed);
            self.grew(layout.size());
            self.tag_added(tag, layout.size());
        }
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // Never `alloc`'s, with no header in front of it (as the counter's).
        if block.is_null() {
            return;
        }
        // SAFETY: `block` is `alloc`'s, with its header in front of it.
        let tag = unsafe {
            let tag = block.sub(2).cast::<u16>().read_unaligned();
            System.dealloc(block.sub(8), with_header(layout));
            tag
        };
        if COUNT {
            count(&FREES);
            self.live.fetch_sub(layout.size(), Relaxed);
            self.tag_removed(tag, layout.size());
        }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if block.is_null() {
            return block;
        }
        // SAFETY: as `dealloc`'s, and the new size is small.
        let (old_tag, base) = unsafe {
            let old_tag = block.sub(2).cast::<u16>().read_unaligned();
            let outer = with_header(layout);
            (old_tag, System.realloc(block.sub(8), outer, new_size + 8))
        };
        if base.is_null() {
            return base;
        }
        let tag = Self::tag();
        // SAFETY: as `alloc`'s.
        let moved = unsafe {
            base.add(6).cast::<u16>().write_unaligned(tag);
            base.add(8)
        };
        if COUNT {
            count(&ALLOCS);
            self.calls.fetch_add(1, Relaxed);
            self.grew(new_size - layout.size());
            self.tag_removed(old_tag, layout.size());
            self.tag_added(tag, new_size);
        }
        moved
    }
}

/// The blocks a thread holds at once.
const HELD: usize = 64;
/// The size of a block another thread frees.
const HANDED: usize = 96;

/// Where a thread finds the blocks the one before it leaves, on cache
/// lines of its own.
#[repr(align(128))]
struct Mailbox(AtomicPtr<u8>);

fn layout(size: usize) -> Layout {
    Layout::from_size_align(size, 8).unwrap_or(Layout::new::<u64>())
}

/// `block`, just made for `layout`; the run ends without the memory for it.
fn made(block: *mut u8, layout: Layout) -> *mut u8 {
    // Returned where it isn't null, so CodeQL sees it checked.
    if !block.is_null() {
        return block;
    }
    handle_alloc_error(layout)
}

/// `rounds` times on one thread: a block allocated, one in four grown, an
/// older one freed, and one in sixteen left in the `next` thread's mailbox
/// for it to free, and one taken from its `own`. Gives the calls made.
fn work(heap: &dyn GlobalAlloc, rounds: usize, own: &Mailbox, next: &Mailbox) -> usize {
    let mut held = [(std::ptr::null_mut::<u8>(), 0usize); HELD];
    let mut calls = 0;
    let mut dice = 0x9E37_79B9_u32;
    // SAFETY: each block is freed once, with the layout it was made or
    // grown with, by whoever took it out of `held` or the mailbox.
    unsafe {
        for round in 0..rounds {
            dice ^= dice << 13;
            dice ^= dice >> 17;
            dice ^= dice << 5;
            let random = dice as usize;
            let mut size = 16 + (random & 0xFF);
            let mut block = made(heap.alloc(layout(size)), layout(size));
            block.write(1);
            calls += 1;
            if round % 4 == 0 {
                let grown = heap.realloc(block, layout(size), size * 2);
                size *= 2;
                block = made(grown, layout(size));
                calls += 1;
            }
            let (old, old_size) = std::mem::replace(&mut held[(random >> 8) % HELD], (block, size));
            if !old.is_null() {
                heap.dealloc(black_box(old), layout(old_size));
                calls += 1;
            }
            if round % 16 == 0 {
                let given = made(heap.alloc(layout(HANDED)), layout(HANDED));
                given.write(2);
                calls += 1;
                // One the next thread hasn't taken yet comes back here.
                let back = next.0.swap(given, AcqRel);
                let theirs = own.0.swap(std::ptr::null_mut(), AcqRel);
                for block in [back, theirs] {
                    if !block.is_null() {
                        heap.dealloc(black_box(block), layout(HANDED));
                        calls += 1;
                    }
                }
            }
        }
        for (block, size) in held {
            if !block.is_null() {
                heap.dealloc(block, layout(size));
                calls += 1;
            }
        }
    }
    calls
}

/// What a run took for each call to the allocator, in nanoseconds: of CPU,
/// all threads together, and by the clock.
#[derive(Clone, Copy)]
struct Cost {
    cpu: f64,
    wall: f64,
}

/// [`work`] on `threads` threads at once, started together.
fn run(heap: &(dyn GlobalAlloc + Sync), threads: usize, rounds: usize) -> Cost {
    let mailboxes: Vec<Mailbox> = (0..threads)
        .map(|_| Mailbox(AtomicPtr::new(std::ptr::null_mut())))
        .collect();
    let start = Barrier::new(threads + 1);
    let (cpu, clock, calls) = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|n| {
                let (own, next) = (&mailboxes[n], &mailboxes[(n + 1) % threads]);
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    work(heap, rounds, own, next)
                })
            })
            .collect();
        let (cpu, clock) = (cpu_time(), Instant::now());
        start.wait();
        let calls: usize = workers.into_iter().filter_map(|w| w.join().ok()).sum();
        (cpu_time().saturating_sub(cpu), clock.elapsed(), calls)
    });
    for mailbox in mailboxes {
        let left = mailbox.0.into_inner();
        if !left.is_null() {
            // SAFETY: a block nobody took, from `heap`.
            unsafe { heap.dealloc(left, layout(HANDED)) };
        }
    }
    #[allow(clippy::cast_precision_loss)]
    let per_call = |time: Duration| time.as_nanos() as f64 / calls as f64;
    Cost {
        cpu: per_call(cpu),
        wall: per_call(clock),
    }
}

/// The CPU time this process has used, all its threads together: its
/// cycles, as `GetProcessTimes` counts only in the clock's ticks of 15.6
/// milliseconds, too coarse for a run on one thread.
#[cfg(windows)]
fn cpu_time() -> Duration {
    use std::sync::OnceLock;
    static CYCLES_A_NANO: OnceLock<f64> = OnceLock::new();
    let nano = CYCLES_A_NANO.get_or_init(|| {
        // This thread spins, so its cycles go by at the clock's rate,
        // unless it was set aside meanwhile: the fastest of many is right.
        (0..200)
            .map(|_| {
                let (from, clock) = (cycles(), Instant::now());
                while clock.elapsed() < Duration::from_micros(500) {
                    std::hint::spin_loop();
                }
                #[allow(clippy::cast_precision_loss)]
                let spent = (cycles() - from) as f64;
                spent / clock.elapsed().as_secs_f64() / 1e9
            })
            .fold(0.1, f64::max)
    });
    #[allow(clippy::cast_precision_loss)]
    let seconds = cycles() as f64 / nano / 1e9;
    Duration::from_secs_f64(seconds)
}

/// The cycles this process has used, all its threads together.
#[cfg(windows)]
fn cycles() -> u64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn QueryProcessCycleTime(process: *mut core::ffi::c_void, cycles: *mut u64) -> i32;
    }
    let mut cycles = 0;
    // SAFETY: the current process's handle needs no closing, and the
    // pointer is to the 8 bytes written.
    unsafe { QueryProcessCycleTime(GetCurrentProcess(), &raw mut cycles) };
    cycles
}

/// The CPU time this process has used, all its threads together.
#[cfg(target_os = "linux")]
fn cpu_time() -> Duration {
    #[repr(C)]
    struct Timespec {
        seconds: core::ffi::c_long,
        nanos: core::ffi::c_long,
    }
    unsafe extern "C" {
        fn clock_gettime(clock: core::ffi::c_int, time: *mut Timespec) -> core::ffi::c_int;
    }
    /// `CLOCK_PROCESS_CPUTIME_ID`, `clock_gettime(2)`.
    const PROCESS: core::ffi::c_int = 2;
    let mut time = Timespec {
        seconds: 0,
        nanos: 0,
    };
    // SAFETY: `time` is a `timespec` to write.
    unsafe { clock_gettime(PROCESS, &raw mut time) };
    let part = |n: core::ffi::c_long| u64::try_from(n).unwrap_or(0);
    Duration::from_secs(part(time.seconds)) + Duration::from_nanos(part(time.nanos))
}

/// Elsewhere the clock stands in for it: right on one thread only.
#[cfg(not(any(windows, target_os = "linux")))]
fn cpu_time() -> Duration {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

/// An allocator's name in the table, and itself.
type Entry = (&'static str, &'static (dyn GlobalAlloc + Sync));

/// The allocators always measured, the system's alone first.
const MAIN: [Entry; 3] = [(budget::SYSTEM, &System), (BEFORE, &SHARED), COUNTER];
/// The counter.
const COUNTER: Entry = ("counting", &COUNTING);
/// [`SHARED`]'s name.
const BEFORE: &str = "shared words";
/// The counter broken on purpose, with `--slow`.
const SLOW: Entry = ("one word shared", &ONE_WORD);
/// [`SHARED`]'s parts, with `--parts`.
const PARTS: [Entry; 4] = [
    ("shared, no peak", &NO_PEAK),
    ("shared, no tags", &NO_TAGS),
    ("shared, totals only", &TOTALS),
    ("header only", &HEADER),
];

/// One allocator's runs on one number of threads.
struct Runs {
    name: &'static str,
    threads: usize,
    costs: Vec<Cost>,
    /// What each run's CPU was over the system's in the same turn.
    over: Vec<f64>,
}

/// `all`, the least first.
fn sorted(all: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut all: Vec<f64> = all.collect();
    all.sort_by(f64::total_cmp);
    all
}

fn middle(all: impl Iterator<Item = f64>) -> f64 {
    let all = sorted(all);
    all[all.len() / 2]
}

impl Runs {
    /// What the budget is checked on.
    fn row(&self) -> Row {
        Row {
            name: self.name,
            threads: self.threads,
            cpu: middle(self.costs.iter().map(|cost| cost.cpu)),
            over: middle(self.over.iter().copied()),
        }
    }
}

/// Runs each of `entries` on `threads` threads `repeats` times, in turn,
/// after a turn that isn't kept.
fn measure(entries: &[Entry], threads: usize, rounds: usize, repeats: usize) -> Vec<Runs> {
    let row = |&(name, _): &Entry| Runs {
        name,
        threads,
        costs: Vec::new(),
        over: Vec::new(),
    };
    let mut rows: Vec<Runs> = entries.iter().map(row).collect();
    for turn in 0..=repeats {
        let costs: Vec<Cost> = entries
            .iter()
            .map(|&(_, heap)| run(heap, threads, rounds))
            .collect();
        if turn > 0 {
            for (row, &cost) in rows.iter_mut().zip(&costs) {
                row.costs.push(cost);
                row.over.push(cost.cpu - costs[0].cpu);
            }
        }
    }
    rows
}

/// What `--check` finds wrong: `judged` over its budget, or a budget too
/// wide to tell. The design before ADR-0263 is measured in the same run,
/// and its threads wait for each other on every processor.
fn check(rows: &[Row], judged: &str) -> Vec<String> {
    let budget = if cfg!(windows) { WINDOWS } else { LINUX };
    let over = budget.over(rows, judged).into_iter();
    let mut wrong: Vec<String> = over.map(|over| over.words).collect();
    if !budget
        .over(rows, BEFORE)
        .iter()
        .any(|over| over.threads > 1)
    {
        wrong.push(format!(
            "The budget passes the allocator whose threads all write the same words \
             ({BEFORE}): it can't tell a slow counter"
        ));
    }
    wrong
}

/// The processor's own name for itself.
#[cfg(target_arch = "x86_64")]
fn processor() -> String {
    use std::arch::x86_64::__cpuid;
    if __cpuid(0x8000_0000).eax < 0x8000_0004 {
        return "unknown".to_owned();
    }
    let words = (0x8000_0002..=0x8000_0004).map(__cpuid);
    let name: Vec<u8> = words
        .flat_map(|four| [four.eax, four.ebx, four.ecx, four.edx])
        .flat_map(u32::to_le_bytes)
        .take_while(|&byte| byte != 0)
        .collect();
    String::from_utf8_lossy(&name).trim().to_owned()
}

/// Its kind alone, where no instruction gives the name.
#[cfg(not(target_arch = "x86_64"))]
fn processor() -> &'static str {
    std::env::consts::ARCH
}

fn main() -> ExitCode {
    let asked = |flag: &str| std::env::args().any(|a| a == flag);
    // `cargo bench` says so; `cargo test --all-targets` runs this once,
    // small, to see that it works.
    let (rounds, repeats) = if asked("--bench") {
        (200_000, 21)
    } else {
        (2_000, 1)
    };
    println!("processor: {}", processor());
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let mut entries = MAIN.to_vec();
    if asked("--parts") {
        entries.extend(PARTS);
    }
    if asked("--slow") {
        entries.push(SLOW);
    }
    let mut counts = vec![1, 4, cores];
    counts.sort_unstable();
    counts.dedup();
    println!("{cores} cores; nanoseconds for each call, {repeats} runs of each, in turn");
    println!(
        "| Threads | Allocator | CPU least | CPU middle | CPU most | Over the system's | Clock |"
    );
    println!(
        "| ------- | --------- | --------- | ---------- | -------- | ----------------- | ----- |"
    );
    let mut rows = Vec::new();
    for threads in counts {
        for runs in measure(&entries, threads, rounds, repeats) {
            let row = runs.row();
            let cpu = sorted(runs.costs.iter().map(|cost| cost.cpu));
            println!(
                "| {} | {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
                row.threads,
                row.name,
                cpu[0],
                row.cpu,
                cpu[cpu.len() - 1],
                row.over,
                middle(runs.costs.iter().map(|cost| cost.wall)),
            );
            rows.push(row);
        }
    }
    let judged = if asked("--slow") { SLOW.0 } else { COUNTER.0 };
    let wrong = if asked("--check") {
        check(&rows, judged)
    } else {
        Vec::new()
    };
    for line in &wrong {
        println!("{line}");
    }
    if wrong.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
