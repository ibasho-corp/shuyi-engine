//! A SIGTERM stops the server as a game's service manager stops it: every
//! player is sent `Closing`, and `run` returns `Ok`, so the program exits
//! 0. Unix only, and a program of its own: the signal goes to the whole
//! process.
#![cfg(unix)]

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use shuyi_net::room::RoomGame;
use shuyi_net::room::testing::Dots;
use shuyi_net::room::wire::{ClientMsg, Frame};
use shuyi_server::{Server, ServerConfig};
use tokio::net::TcpStream;
use tokio::time::{Instant, sleep, timeout, timeout_at};
use tokio_tungstenite::client_async;
use tokio_tungstenite::tungstenite::Message;

const PATIENCE: Duration = Duration::from_secs(10);

#[tokio::test]
async fn sigterm_sends_every_player_closing_and_returns_ok() {
    let config = ServerConfig::new().with_listen("127.0.0.1:0".parse().expect("an address"));
    let server = Server::bind(config, Dots).expect("binds");
    let addr = server.local_addr();
    let serving = std::thread::spawn(move || server.run());
    let mut players = Vec::new();
    for _ in 0..2 {
        let stream = TcpStream::connect(addr).await.expect("connects");
        let (mut ws, _) = client_async(format!("ws://{addr}/play"), stream)
            .await
            .expect("a handshake");
        let hello = ClientMsg::hello(Dots.made()).encode();
        ws.send(Message::Binary(hello.into())).await.expect("sent");
        players.push(ws);
    }
    // Welcomed: the server took the socket, so its signal handlers exist
    // (they are registered before its first accept).
    for ws in &mut players {
        let Some(Ok(Message::Binary(bytes))) = timeout(PATIENCE, ws.next()).await.expect("in time")
        else {
            panic!("no welcome");
        };
        assert_eq!(Frame::decode::<Dots>(&bytes), Ok(Frame::Welcome));
    }
    // From the signal: `Closing` to each player, its link closed, and `run`
    // returned, within the 2 seconds a stop gives the links, and more.
    let deadline = Instant::now() + Duration::from_secs(4);
    let pid = std::process::id().to_string();
    let killed = tokio::task::spawn_blocking(move || {
        std::process::Command::new("kill")
            .args(["-TERM", &pid])
            .status()
    })
    .await
    .expect("joined")
    .expect("kill runs");
    assert!(killed.success());
    for ws in &mut players {
        // Read to the link's end, which answers the server's close.
        let closing = timeout_at(deadline, async {
            let mut closing = false;
            while let Some(Ok(message)) = ws.next().await {
                if let Message::Binary(bytes) = message
                    && Frame::decode::<Dots>(&bytes) == Ok(Frame::Closing)
                {
                    closing = true;
                }
            }
            closing
        });
        assert!(closing.await.expect("in time"));
    }
    while !serving.is_finished() {
        assert!(Instant::now() < deadline, "the server didn't stop");
        sleep(Duration::from_millis(10)).await;
    }
    let result = serving.join().expect("the server's thread ends");
    assert!(result.is_ok(), "{result:?}");
}
