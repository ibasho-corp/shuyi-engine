//! The heap counter's budget: what it may add to a call to the allocator
//! (ADR-0263 §7, as ADR-0325 amends it). Plain numbers in, words out, so
//! `tests/budget.rs` feeds it the tables that CI's runners measured.
//!
//! Each bound is a share of what a call to the system's allocator takes in
//! the same run, on as many threads: a runner's speed moves both alike, and
//! the price of an atomic change, which differs fivefold between runners'
//! processors, moves neither.

/// What one allocator took on one number of threads, the middle of its
/// runs, in nanoseconds of CPU a call.
pub struct Row {
    pub name: &'static str,
    pub threads: usize,
    /// The whole call.
    pub cpu: f64,
    /// What it took over the system's allocator in the same turn.
    pub over: f64,
}

/// The name of the system's allocator alone: the yardstick's rows.
pub const SYSTEM: &str = "system alone";

/// What an allocator may add to a call, as shares of what the call takes
/// with [`SYSTEM`].
pub struct Budget {
    /// On one thread: at least 1.6 times the most seen on CI's runners, 0.91
    /// on Linux and 0.47 on Windows, as one Linux job read 1.36 and nobody
    /// knows why. What the design before ADR-0263 costs is past it wherever
    /// atomic changes are dear.
    alone: f64,
    /// On several threads at once: between the counter's most, 0.46, and
    /// the least with one word that all threads change, 0.62.
    together: f64,
}

/// Linux's: its allocator is quick, so the counter's share is high.
pub const LINUX: Budget = Budget {
    alone: 1.6,
    together: 0.55,
};

/// Windows's, whose allocator takes about twice as long on one thread.
pub const WINDOWS: Budget = Budget {
    alone: 0.75,
    together: 0.55,
};

/// A number of threads on which an allocator is over its budget.
pub struct Over {
    pub threads: usize,
    /// By how much, and what to look for.
    pub words: String,
}

impl Budget {
    /// Where the allocator `name` is over the budget. Without the system's
    /// row beside it nothing can be told, and that is over too.
    pub fn over(&self, rows: &[Row], name: &str) -> Vec<Over> {
        let check = |row: &Row| {
            let threads = row.threads;
            let system = rows
                .iter()
                .find(|other| other.name == SYSTEM && other.threads == threads)
                .map_or(0.0, |system| system.cpu);
            let (share, hint) = if threads == 1 {
                (self.alone, "does it do more for each call?")
            } else {
                (self.together, "do threads write the same words again?")
            };
            let budget = system * share;
            (row.over > budget).then(|| Over {
                threads,
                words: format!(
                    "threads: {threads}. The heap counter ({name}) adds {:.1} ns of CPU to a \
                     call, over its budget of {budget:.1} ns, {share} times the {system:.1} ns \
                     the system's allocator takes: {hint}",
                    row.over,
                ),
            })
        };
        let named = rows.iter().filter(|row| row.name == name);
        named.filter_map(check).collect()
    }
}
