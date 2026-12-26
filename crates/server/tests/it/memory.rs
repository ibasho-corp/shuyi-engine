//! The server fits the smallest host (2618's: 1 GB, the service capped at
//! 384 MB): under 256 MB with every socket it allows held and every room
//! open. Linux only, where `/proc` says.

use std::time::Duration;

use shuyi_net::director::DirectorConfig;
use shuyi_net::room::testing::Dots;
use shuyi_server::ServerConfig;

use crate::common::{Running, connect};

/// This process's resident memory, in kilobytes.
fn resident_kb() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_else(|e| panic!("{e}"));
    status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|kb| kb.parse().ok())
        .unwrap_or_else(|| panic!("no VmRSS in {status}"))
}

#[tokio::test]
async fn two_hundred_idle_sockets_and_ten_rooms_fit_in_256_mb() {
    let director = DirectorConfig::new()
        .with_rooms_max(10)
        .with_rooms_warm(10)
        .with_hello_timeout_s(600);
    let config = ServerConfig::new().with_per_ip(200).with_director(director);
    let server = Running::start(config, Dots);
    let mut held = Vec::new();
    for _ in 0..200 {
        held.push(connect(server.addr).await.expect("in"));
    }
    // The rooms run a few rounds of bots meanwhile.
    tokio::time::sleep(Duration::from_secs(3)).await;
    let kb = resident_kb();
    // This process holds the 200 clients too: the server alone is less.
    assert!(kb < 256 * 1024, "{kb} kB resident");
    assert_eq!(held.len(), 200);
}
