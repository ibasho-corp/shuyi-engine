//! The address a socket counts as, behind a proxy and not: only the
//! proxy's own sockets are read for its header.

use std::net::SocketAddr;

use shuyi_net::director::DirectorConfig;
use shuyi_net::room::testing::Dots;
use shuyi_server::{Proxy, ProxyHeader, ServerConfig};

use crate::common::{Running, Ws, connect_with};

/// A server whose sockets from 127.0.0.1 may come from `proxy`.
fn server(proxy: Option<Proxy>) -> Running {
    let director = DirectorConfig::new().with_hello_timeout_s(600);
    let config = ServerConfig::new()
        .with_director(director)
        .with_behind_proxy(proxy);
    assert_eq!(config.per_ip(), 4);
    Running::start(config, Dots)
}

/// Links five sockets, the `n`th with `header` set to `value(n)`: which
/// came in.
async fn five(
    addr: SocketAddr,
    header: &str,
    value: impl Fn(usize) -> String,
) -> (Vec<bool>, Vec<Ws>) {
    let mut came = Vec::new();
    let mut held = Vec::new();
    for n in 0..5 {
        match connect_with(addr, &[(header, &value(n))]).await {
            Ok(ws) => {
                came.push(true);
                held.push(ws);
            }
            Err(_) => came.push(false),
        }
    }
    (came, held)
}

const FOUR_IN: [bool; 5] = [true, true, true, true, false];

#[tokio::test]
async fn behind_a_proxy_the_right_most_forwarded_address_counts() {
    let server = server(Some(Proxy::new(ProxyHeader::XForwardedFor)));
    // Forged on the left, the same on the right: one address.
    let (came, _held) = five(server.addr, "X-Forwarded-For", |n| {
        format!("198.51.100.{n}, 203.0.113.7")
    })
    .await;
    assert_eq!(came, FOUR_IN);
    // Five on the right: five addresses.
    let (came, _also) = five(server.addr, "X-Forwarded-For", |n| {
        format!("203.0.113.7, 203.0.113.{}", 10 + n)
    })
    .await;
    assert_eq!(came, [true; 5]);
}

#[tokio::test]
async fn behind_a_proxy_cf_connecting_ip_counts() {
    let server = server(Some(Proxy::new(ProxyHeader::CfConnectingIp)));
    let (came, _held) = five(server.addr, "CF-Connecting-IP", |_| {
        "203.0.113.7".to_owned()
    })
    .await;
    assert_eq!(came, FOUR_IN);
    let (came, _also) = five(server.addr, "CF-Connecting-IP", |n| {
        format!("203.0.113.{}", 10 + n)
    })
    .await;
    assert_eq!(came, [true; 5]);
}

#[tokio::test]
async fn without_a_proxy_a_forged_header_changes_nothing() {
    let server = server(None);
    let (came, _held) = five(server.addr, "X-Forwarded-For", |n| format!("203.0.113.{n}")).await;
    assert_eq!(came, FOUR_IN);
}

#[tokio::test]
async fn from_a_peer_other_than_the_proxy_a_forged_header_changes_nothing() {
    let elsewhere = vec!["10.0.0.1".parse().expect("an address")];
    for header in [ProxyHeader::CfConnectingIp, ProxyHeader::XForwardedFor] {
        let server = server(Some(Proxy::new(header).with_from(elsewhere.clone())));
        let name = match header {
            ProxyHeader::CfConnectingIp => "CF-Connecting-IP",
            _ => "X-Forwarded-For",
        };
        let (came, _held) = five(server.addr, name, |n| format!("203.0.113.{n}")).await;
        assert_eq!(came, FOUR_IN, "{name}");
    }
}
