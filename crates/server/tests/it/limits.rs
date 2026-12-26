//! The caps on sockets: from one address, and all of them.

use std::time::Duration;

use shuyi_net::director::DirectorConfig;
use shuyi_net::room::testing::Dots;
use shuyi_server::ServerConfig;
use tokio::time::{Instant, sleep};

use crate::common::{PATIENCE, Running, Ws, connect, get, refusal};

/// Links `n` sockets, each of which must come in.
async fn link(addr: std::net::SocketAddr, n: usize) -> Vec<Ws> {
    let mut links = Vec::with_capacity(n);
    for k in 0..n {
        links.push(
            connect(addr)
                .await
                .unwrap_or_else(|e| panic!("link {k}: {e}")),
        );
    }
    links
}

/// A director that never lets a silent socket go while a test runs.
fn patient() -> DirectorConfig {
    DirectorConfig::new().with_hello_timeout_s(600)
}

#[tokio::test]
async fn the_fifth_socket_from_one_address_is_refused() {
    let server = Running::start(ServerConfig::new().with_director(patient()), Dots);
    let mut held = link(server.addr, 4).await;
    assert!(connect(server.addr).await.is_err());
    // Turned away before its head is read, with why.
    assert_eq!(refusal(server.addr).await, 429);
    // A request is a socket too.
    assert_ne!(get(server.addr, "/healthz").await.0, 200);
    // One gone, one more comes in, once the server has seen it go.
    drop(held.pop());
    let deadline = Instant::now() + PATIENCE;
    while connect(server.addr).await.is_err() {
        assert!(Instant::now() < deadline, "the slot never came back");
        sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
#[cfg_attr(
    target_os = "macos",
    ignore = "it holds 402 sockets, past macOS's default of 256 open files"
)]
async fn the_201st_socket_is_refused() {
    let config = ServerConfig::new()
        .with_per_ip(1000)
        .with_director(patient());
    assert_eq!(config.max_conns(), 200);
    let server = Running::start(config, Dots);
    let held = link(server.addr, 200).await;
    assert!(connect(server.addr).await.is_err());
    assert_eq!(held.len(), 200);
}

#[tokio::test]
async fn a_socket_past_max_conns_is_answered_busy() {
    let config = ServerConfig::new()
        .with_max_conns(3)
        .with_per_ip(1000)
        .with_director(patient());
    let server = Running::start(config, Dots);
    let held = link(server.addr, 3).await;
    assert_eq!(refusal(server.addr).await, 503);
    assert!(connect(server.addr).await.is_err());
    assert_eq!(held.len(), 3);
}
