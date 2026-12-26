//! The port's other answers: `/healthz`, `/stats` and the rest.

use std::time::Duration;

use futures_util::SinkExt;
use shuyi_net::room::testing::Dots;
use shuyi_server::{Proxy, ProxyHeader, ServerConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::Message;

use crate::common::{
    PATIENCE, Running, connect, connect_with, dots, ends, get, logged, play, stats, stats_reach,
};

#[tokio::test]
async fn the_log_names_no_address() {
    let proxy = Proxy::new(ProxyHeader::XForwardedFor);
    let server = Running::start(ServerConfig::new().with_behind_proxy(Some(proxy)), Dots);
    let port = server.addr.port();
    let forwarded = [("X-Forwarded-For", "198.51.100.3, 203.0.113.7")];
    let mut ws = connect_with(server.addr, &forwarded).await.expect("links");
    play::<Dots>(&mut ws, dots()).await.expect("sits");
    ws.send(Message::Text("cut me".into())).await.expect("sent");
    assert!(ends(&mut ws).await);
    let _ = get(server.addr, "/stats").await;
    server.stop().expect("stops");
    // Every server of this program has logged by now, this one included.
    let lines = logged();
    let start = format!("listening on port {port} for dots");
    assert!(lines.iter().any(|line| line.contains(&start)), "{lines:#?}");
    assert!(
        lines.iter().any(|line| line.ends_with("stopped")),
        "{lines:#?}"
    );
    for line in &lines {
        for address in ["127.0.0.1", "198.51.100.", "203.0.113.", "::1"] {
            assert!(!line.contains(address), "{line}");
        }
        assert!(!line.contains("cut me"), "{line}");
    }
}

#[tokio::test]
async fn healthz_is_ok() {
    let server = Running::start(ServerConfig::new(), Dots);
    assert_eq!(get(server.addr, "/healthz").await, (200, "ok".to_owned()));
}

#[tokio::test]
async fn stats_holds_every_field_the_docs_list() {
    let server = Running::start(ServerConfig::new(), Dots);
    let mut ws = connect(server.addr).await.expect("links");
    play::<Dots>(&mut ws, dots()).await.expect("sits");
    stats_reach(server.addr, "/director/humans", 1).await;
    let stats = stats(server.addr).await;
    assert_eq!(stats["engine"], env!("CARGO_PKG_VERSION"));
    assert_eq!(stats["made"]["game"], "dots");
    assert_eq!(stats["made"]["engine"], dots().engine);
    assert_eq!(stats["made"]["content"], "0000000000000000");
    assert_eq!(stats["connections"], 2, "the player and this request");
    assert_eq!(stats["queue_cuts"], 0);
    let director = &stats["director"];
    assert_eq!(director["rooms"], 1);
    assert_eq!(director["humans"], 1);
    assert_eq!(director["bots"], 7);
    assert_eq!(director["watchers"], 0);
    assert_eq!(director["peers"], 1);
    for kind in ["other_build", "busy", "protocol", "flood", "desynced"] {
        assert_eq!(director["refused"][kind], 0, "{kind}");
    }
    for field in ["uptime_s", "skipped_steps", "bytes_sent"] {
        assert!(stats[field].is_u64(), "{field}: {stats}");
    }
    assert!(stats["bytes_sent"].as_u64() > Some(0));
}

#[tokio::test]
async fn anything_else_is_not_found() {
    let server = Running::start(ServerConfig::new(), Dots);
    for path in ["/", "/index.html", "/stats/", "/healthz/x"] {
        assert_eq!(get(server.addr, path).await.0, 404, "{path}");
    }
    // `/play` without the upgrade.
    assert_eq!(get(server.addr, "/play").await.0, 400);
}

#[tokio::test]
async fn a_head_that_comes_in_pieces_within_5_seconds_is_answered() {
    let server = Running::start(ServerConfig::new(), Dots);
    let mut stream = TcpStream::connect(server.addr).await.expect("connects");
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\n")
        .await
        .expect("sent");
    sleep(Duration::from_secs(3)).await;
    stream.write_all(b"Host: test\r\n\r\n").await.expect("sent");
    let mut text = String::new();
    timeout(PATIENCE, stream.read_to_string(&mut text))
        .await
        .expect("an answer in time")
        .expect("read");
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n"), "{text}");
}
