//! Players in rooms: shared steps and hashes, seats given back to the
//! bot, the cuts that leave the others playing, and the stop.

use std::collections::BTreeMap;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use shuyi_net::director::DirectorConfig;
use shuyi_net::room::testing::Dots;
use shuyi_net::room::wire::{ClientMsg, Frame};
use shuyi_net::room::{Advance, RoomClient, RoomGame, SeatKind};
use shuyi_server::{ServerConfig, ServerError};
use tokio::time::{Instant, interval, sleep, timeout};
use tokio_tungstenite::tungstenite::Message;

use crate::common::{
    Loud, PATIENCE, Running, Ws, connect, connect_small, dots, ends, next_frame, play, say, stats,
    stats_reach,
};

/// What a player saw of its room.
#[derive(Debug, Default)]
struct Seen {
    /// The room's hash at each checked step, by round and step.
    hashes: BTreeMap<(u32, u32), u64>,
    /// Step frames received.
    steps: u32,
    /// Times its own sim differed from the room's, or fell behind.
    resyncs: u32,
    /// The most humans a roster held.
    humans: usize,
}

/// Follows the room as a game does, a step at a time, until it has seen
/// `steps` steps.
async fn follow(ws: &mut Ws, steps: u32) -> Seen {
    let mut client = RoomClient::new(Dots);
    let mut seen = Seen::default();
    let mut round = 0;
    let mut tick = interval(Duration::from_secs(1) / Dots::STEPS_PER_SECOND);
    let deadline = Instant::now() + Duration::from_secs(60);
    say(ws, &ClientMsg::hello(dots())).await;
    say(ws, &ClientMsg::Play).await;
    while seen.steps < steps {
        assert!(Instant::now() < deadline, "{seen:?}");
        tokio::select! {
            read = ws.next() => {
                let Some(Ok(Message::Binary(bytes))) = read else { continue };
                client.on_frame(&bytes).unwrap_or_else(|e| panic!("a frame of the room: {e:?}"));
                match Frame::decode::<Dots>(&bytes).unwrap_or_else(|e| panic!("a frame: {e:?}")) {
                    Frame::Step { step, hash, .. } => {
                        seen.steps += 1;
                        if let Some(hash) = hash {
                            seen.hashes.insert((round, step), hash);
                        }
                    }
                    Frame::Joined { round_start, roster, .. } => {
                        round = round_start.round;
                        seen.humans = seen.humans.max(roster.humans());
                    }
                    Frame::RoundStart(start) => round = start.round,
                    Frame::Roster { roster, .. } => seen.humans = seen.humans.max(roster.humans()),
                    _ => {}
                }
            }
            _ = tick.tick() => {
                match client.advance() {
                    Advance::Resync(bytes) | Advance::Desynced(bytes) => {
                        seen.resyncs += 1;
                        ws.send(Message::Binary(bytes.into())).await.unwrap_or_else(|e| panic!("sent: {e:?}"));
                    }
                    Advance::Closed => panic!("the server closed"),
                    _ => {}
                }
                if let Some(bytes) = client.alive() {
                    ws.send(Message::Binary(bytes.into())).await.unwrap_or_else(|e| panic!("sent: {e:?}"));
                }
            }
        }
    }
    seen
}

#[tokio::test]
async fn two_players_share_a_room_and_its_hashes_for_300_steps() {
    let server = Running::start(ServerConfig::new(), Dots);
    let mut a = connect(server.addr).await.expect("a links");
    let mut b = connect(server.addr).await.expect("b links");
    let (seen_a, seen_b) = tokio::join!(follow(&mut a, 300), follow(&mut b, 300));
    // Seated together: the warm room took both.
    assert_eq!(seen_a.humans, 2);
    assert_eq!(seen_b.humans, 2);
    let stats = stats(server.addr).await;
    assert_eq!(stats["director"]["rooms"], 1, "{stats}");
    assert_eq!(stats["director"]["humans"], 2, "{stats}");
    // Each client's sim equals the room's at every check it made...
    assert_eq!((seen_a.resyncs, seen_b.resyncs), (0, 0));
    // ... and both saw the room's same hashes, at every check of the 300
    // steps (one each 15).
    let both: Vec<_> = seen_a
        .hashes
        .iter()
        .filter_map(|(at, hash)| seen_b.hashes.get(at).map(|other| (at, hash, other)))
        .collect();
    assert!(both.len() >= 19, "{} checks in common", both.len());
    for (at, hash, other) in both {
        assert_eq!(hash, other, "at {at:?}");
    }
    server.stop().expect("stops");
}

/// Waits on `ws` for a roster whose `seat` is the bot's; returns the
/// steps that came before it.
async fn bot_takes(ws: &mut Ws, seat: usize) -> u32 {
    let mut steps = 0;
    loop {
        match next_frame::<Dots>(ws)
            .await
            .unwrap_or_else(|| panic!("the link stays"))
        {
            Frame::Roster { roster, .. } if roster.seats[seat] == SeatKind::Bot => return steps,
            Frame::Step { .. } => steps += 1,
            _ => {}
        }
        assert!(steps < 75, "no roster in five seconds of steps");
    }
}

/// Reads `ws` for `steps` steps, saying it is alive.
async fn keeps_playing(ws: &mut Ws, steps: u32) {
    let mut seen = 0;
    while seen < steps {
        if let Frame::Step { .. } = next_frame::<Dots>(ws)
            .await
            .unwrap_or_else(|| panic!("still linked"))
        {
            seen += 1;
            if seen % 10 == 0 {
                say(ws, &ClientMsg::Alive).await;
            }
        }
    }
}

#[tokio::test]
async fn a_closed_socket_is_the_bots_seat_at_the_next_step() {
    let server = Running::start(ServerConfig::new(), Dots);
    let mut a = connect(server.addr).await.expect("a links");
    let mut b = connect(server.addr).await.expect("b links");
    let seat = play::<Dots>(&mut a, dots()).await.expect("a sits");
    play::<Dots>(&mut b, dots()).await.expect("b sits");
    drop(a);
    // The roster that gives it back comes before the next step's frame,
    // or after the one already on its way.
    assert!(bot_takes(&mut b, seat).await <= 1);
    keeps_playing(&mut b, 15).await;
}

#[tokio::test]
async fn a_message_too_long_cuts_its_player_and_the_others_play_on() {
    let config = ServerConfig::new().with_max_msg_bytes(64);
    let server = Running::start(config, Dots);
    let mut a = connect(server.addr).await.expect("a links");
    let mut b = connect(server.addr).await.expect("b links");
    let seat = play::<Dots>(&mut a, dots()).await.expect("a sits");
    play::<Dots>(&mut b, dots()).await.expect("b sits");
    // At the limit it is read; one byte past it is not.
    a.send(Message::Binary(vec![0x81; 64].into()))
        .await
        .expect("sent");
    keeps_playing(&mut a, 3).await;
    a.send(Message::Binary(vec![0x81; 65].into()))
        .await
        .expect("sent");
    assert!(ends(&mut a).await);
    assert!(bot_takes(&mut b, seat).await <= 2);
    keeps_playing(&mut b, 15).await;
}

#[tokio::test]
async fn a_text_message_cuts_its_player() {
    let server = Running::start(ServerConfig::new(), Dots);
    let mut a = connect(server.addr).await.expect("a links");
    play::<Dots>(&mut a, dots()).await.expect("a sits");
    a.send(Message::Text("play".into())).await.expect("sent");
    assert!(ends(&mut a).await);
    stats_reach(server.addr, "/director/humans", 0).await;
}

#[tokio::test]
async fn a_flood_cuts_its_player_and_the_others_play_on() {
    let director = DirectorConfig::new().with_msgs_per_second(30);
    let server = Running::start(ServerConfig::new().with_director(director), Dots);
    let mut a = connect(server.addr).await.expect("a links");
    let mut b = connect(server.addr).await.expect("b links");
    let seat = play::<Dots>(&mut a, dots()).await.expect("a sits");
    play::<Dots>(&mut b, dots()).await.expect("b sits");
    for _ in 0..40 {
        a.feed(Message::Binary(ClientMsg::Alive.encode().into()))
            .await
            .expect("sent");
    }
    a.flush().await.expect("sent");
    assert!(ends(&mut a).await);
    assert!(bot_takes(&mut b, seat).await <= 2);
    keeps_playing(&mut b, 15).await;
    assert_eq!(stats(server.addr).await["director"]["refused"]["flood"], 1);
}

#[tokio::test]
async fn a_player_that_stops_reading_is_cut_when_its_queue_is_full() {
    let config = ServerConfig::new().with_queue_max(16);
    let server = Running::start(config, Loud);
    let mut slow = connect_small(server.addr).await;
    let mut b = connect(server.addr).await.expect("b links");
    let seat = play::<Loud>(&mut slow, Loud.made()).await.expect("seated");
    play::<Loud>(&mut b, Loud.made()).await.expect("b sits");
    // It stops reading, and says it is alive all the same: it is cut for
    // its queue, not for its silence.
    let alive = async {
        loop {
            say(&mut slow, &ClientMsg::Alive).await;
            sleep(Duration::from_millis(500)).await;
        }
    };
    let watch = async {
        let mut alive_b = Instant::now();
        loop {
            match next_frame::<Loud>(&mut b).await.expect("b stays") {
                Frame::Roster { roster, .. } if roster.seats[seat] == SeatKind::Bot => break,
                _ => {}
            }
            if alive_b.elapsed() > Duration::from_millis(500) {
                say(&mut b, &ClientMsg::Alive).await;
                alive_b = Instant::now();
            }
        }
    };
    // Its queue fills in a few seconds: a cut by silence would take 5 after
    // the server stopped reading it, and is told apart by `queue_cuts`.
    let cut = timeout(Duration::from_secs(20), async {
        tokio::select! {
            () = alive => unreachable!("it says it is alive forever"),
            () = watch => {}
        }
    });
    cut.await.expect("the slow player is cut in time");
    assert_eq!(stats(server.addr).await["queue_cuts"], 1);
    // B, which reads, plays on.
    let deadline = Instant::now() + Duration::from_secs(1);
    while Instant::now() < deadline {
        next_frame::<Loud>(&mut b).await.expect("b stays");
    }
}

#[tokio::test]
async fn a_stop_sends_every_player_closing() {
    let server = Running::start(ServerConfig::new(), Dots);
    let mut a = connect(server.addr).await.expect("a links");
    let mut b = connect(server.addr).await.expect("b links");
    play::<Dots>(&mut a, dots()).await.expect("a sits");
    // One in a room, one only greeted.
    say(&mut b, &ClientMsg::hello(dots())).await;
    assert_eq!(next_frame::<Dots>(&mut b).await, Some(Frame::Welcome));
    let stopped = tokio::task::spawn_blocking(move || server.stop());
    for ws in [&mut a, &mut b] {
        let closing = timeout(PATIENCE, async {
            while let Some(frame) = next_frame::<Dots>(ws).await {
                if frame == Frame::Closing {
                    return true;
                }
            }
            false
        });
        assert!(closing.await.expect("in time"));
        assert!(ends(ws).await);
    }
    stopped.await.expect("joined").expect("stops cleanly");
}

#[test]
fn run_on_a_port_in_use_says_so() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").expect("binds");
    let addr = taken.local_addr().expect("an address");
    let error = shuyi_server::run(ServerConfig::new().with_listen(addr), Dots)
        .expect_err("the port is taken");
    assert!(
        matches!(error, ServerError::Bind { addr: at, .. } if at == addr),
        "{error}"
    );
}
