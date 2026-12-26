//! The server's own log lines on stdout, for journald: this crate's lines
//! at `info` and above, one a line, never another crate's.

use std::io::Write as _;

use log::{Level, LevelFilter, Log, Metadata, Record};

/// Writes this crate's lines to stdout.
struct Stdout;

impl Log for Stdout {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= Level::Info && metadata.target().starts_with("shuyi_server")
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{} {}", record.level(), record.args());
        }
    }

    /// Nothing waits: Rust's stdout writes a line at its end.
    fn flush(&self) {}
}

static LOGGER: Stdout = Stdout;

/// Installs the stdout logger, unless the program set one.
pub(crate) fn install() {
    if log::set_logger(&LOGGER).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}

#[cfg(test)]
mod tests;
