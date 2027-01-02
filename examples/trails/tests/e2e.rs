//! The game's own way online over a real socket (2790): the front door's
//! `connect`, as the window's build links, to `shuyi-server` serving
//! `Trails` on 127.0.0.1. Only where the window's backend is built, and
//! run in CI on Linux.
#![cfg(all(feature = "window", feature = "online", not(target_family = "wasm")))]

use std::thread::sleep;
use std::time::{Duration, Instant};

use shuyi::core::prelude::{SeatInput, SimRng};
use shuyi::net::room::{Lost, RoomGame, RoomSession, SessionState};
use shuyi_server::{Server, ServerConfig};
use trails::room::Trails;

/// The room's steps the player rides: 4 seconds.
const STEPS: u32 = 60;

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "a real socket and a wall clock: CI runs it on Linux, `-- --ignored` here"
)]
fn a_player_rides_60_steps_over_a_real_socket_until_the_server_stops() {
    let trails = || Trails::load().unwrap_or_else(|e| panic!("{e}"));
    let listen = "127.0.0.1:0".parse().unwrap_or_else(|e| panic!("{e:?}"));
    let server = Server::bind(ServerConfig::new().with_listen(listen), trails())
        .unwrap_or_else(|e| panic!("binds: {e}"));
    let url = format!("ws://{}/play", server.local_addr());
    let handle = server.handle();
    let thread = std::thread::spawn(move || server.run());

    let mut link = shuyi::net::connect(&url).unwrap_or_else(|e| panic!("{url}: {e}"));
    let mut session = RoomSession::new(trails());
    let mut rng = SimRng::new(5);
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut steps = 0;
    while steps < STEPS {
        assert!(Instant::now() < deadline, "{steps}: {:?}", session.state());
        let ride = match (session.sim(), session.state()) {
            (Some(sim), SessionState::Riding { seat, .. }) => {
                steps += 1;
                Trails::bot_input(sim, *seat, &mut rng)
            }
            _ => SeatInput::default(),
        };
        session.update(&mut *link, &ride);
        assert_eq!(session.warning(), None);
        assert!(!session.state().is_over(), "{:?}", session.state());
        sleep(Duration::from_secs(1) / Trails::STEPS_PER_SECOND);
    }
    assert_eq!(session.roster().humans(), 1);

    handle.shutdown();
    while !session.state().is_over() {
        assert!(Instant::now() < deadline, "{:?}", session.state());
        session.update(&mut *link, &SeatInput::default());
        sleep(Duration::from_millis(20));
    }
    let lost = session.state();
    assert!(
        matches!(lost, SessionState::Lost(Lost::Closing | Lost::Link(_))),
        "{lost:?}"
    );
    thread
        .join()
        .unwrap_or_else(|e| panic!("the server's thread: {e:?}"))
        .unwrap_or_else(|e| panic!("the server: {e}"));
}
