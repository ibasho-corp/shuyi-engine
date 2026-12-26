use log::{Level, Log, Metadata, MetadataBuilder};

use super::Stdout;

fn line(target: &str, level: Level) -> Metadata<'_> {
    MetadataBuilder::new().target(target).level(level).build()
}

#[test]
fn only_this_crates_lines_at_info_and_above_are_written() {
    assert!(Stdout.enabled(&line("shuyi_server::serve", Level::Info)));
    assert!(Stdout.enabled(&line("shuyi_server", Level::Warn)));
    assert!(!Stdout.enabled(&line("shuyi_server::conn", Level::Debug)));
    // Another crate's lines may hold what this crate never logs.
    assert!(!Stdout.enabled(&line("tokio_tungstenite", Level::Info)));
    assert!(!Stdout.enabled(&line("tungstenite::protocol", Level::Warn)));
}
