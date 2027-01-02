//! Playing online through the Harness: from the title to a room and back,
//! over the in-memory network, read through the screen's plain data
//! ([`View`]). The server is a `Director` stepped beside the frames, as
//! `trails-server` steps it beside the players.

use std::cell::RefCell;
use std::rc::Rc;

use shuyi::core::prelude::{ContentHash, Made};
use shuyi::net::director::{Director, DirectorConfig};
use shuyi::net::room::{Outbox, RoomGame, Seat};
use shuyi::net::{Channel, MemoryEndpoint, MemoryNetwork, PeerId, Transport};
use shuyi::prelude::test::Harness;
use shuyi::prelude::{SystemEvent, UiAction};
use shuyi_cli::prelude::{BasicTools, encode_png};
use trails::online::Host;
use trails::online::screen::{Arena, Line, RoomView, View, Who};
use trails::room::Trails;
use trails::{Data, Own};

use crate::{FRAME, at_title};

/// A server on the in-memory network, and who it linked.
struct Server {
    net: MemoryNetwork,
    end: MemoryEndpoint,
    director: Director<Trails>,
    linked: Vec<PeerId>,
}

impl Server {
    fn new(config: DirectorConfig, made: Made) -> Rc<RefCell<Self>> {
        let trails = Trails::load().unwrap_or_else(|e| panic!("{e}"));
        let mut net = MemoryNetwork::new();
        let end = net.endpoint();
        Rc::new(RefCell::new(Self {
            net,
            end,
            director: Director::new(config, trails, made, 3),
            linked: Vec::new(),
        }))
    }

    /// The machine whose every link is to this server.
    fn host(server: &Rc<RefCell<Self>>) -> Host {
        let server = Rc::clone(server);
        Host {
            connect: Rc::new(move |url| {
                assert_eq!(url, "ws://127.0.0.1:7777/play");
                let server = &mut *server.borrow_mut();
                let end = server.net.endpoint();
                server.net.connect(server.end.id(), end.id());
                server.linked.push(end.id());
                Ok(Box::new(end))
            }),
            ..Host::default()
        }
    }

    /// One step of its rooms.
    fn step(&mut self) {
        for event in self.end.poll() {
            self.director.on_event(event);
        }
        let mut out = Outbox::new();
        self.director.step(&mut out);
        for (peer, frame) in &out.frames {
            let _ = self.end.send(*peer, Channel::Reliable, &frame.encode());
        }
        for peer in &out.drop {
            self.end.disconnect(*peer);
        }
        self.net.step();
    }

    /// The server's end: every link closes.
    fn stop(&mut self) {
        for peer in self.linked.drain(..) {
            self.end.disconnect(peer);
        }
        self.net.step();
    }

    fn humans(&self) -> usize {
        let rooms = self.director.rooms();
        rooms
            .map(|(_, room)| {
                room.seats()
                    .iter()
                    .filter(|s| matches!(s, Seat::Human(_)))
                    .count()
            })
            .sum()
    }
}

/// The game at its title on `host`.
fn on(host: Host) -> Harness<Data> {
    let mut h = at_title(1);
    h.ctx_mut().game.own.online.host = host;
    h
}

/// "Play online" from the title.
fn play_online(h: &mut Harness<Data>) {
    h.act(UiAction::Down);
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title", "online"]);
}

fn view(h: &Harness<Data>) -> View {
    let arena = h.screen::<Arena>();
    arena.map_or_else(|| panic!("{:?}", h.screens()), |a| a.view(false))
}

fn room(h: &Harness<Data>) -> RoomView {
    match view(h) {
        View::Room(room) => *room,
        View::Line(line) => panic!("no room: {line:?}"),
    }
}

/// `seconds` of the game beside its server, 15 steps of it a second. The
/// lines shown, each once as it came.
fn run(h: &mut Harness<Data>, server: &Rc<RefCell<Server>>, seconds: u32) -> Vec<Line> {
    let mut lines = Vec::new();
    for _ in 0..seconds * Trails::STEPS_PER_SECOND {
        server.borrow_mut().step();
        for _ in 0..4 {
            h.wait(FRAME);
            if let View::Line(line) = view(h)
                && lines.last() != Some(&line)
            {
                lines.push(line);
            }
        }
    }
    lines
}

/// The frame as a PNG.
fn picture(h: &Harness<Data>) -> Vec<u8> {
    let image = BasicTools::<UiAction, Own>::picture(h, 1).unwrap_or_else(|e| panic!("{e}"));
    encode_png(image.width, image.height, &image.rgba).unwrap_or_else(|e| panic!("{e}"))
}

fn serving() -> Rc<RefCell<Server>> {
    Server::new(DirectorConfig::new(), trails::made())
}

#[test]
fn from_the_title_into_a_room_until_the_server_stops_and_back() {
    let server = serving();
    let mut h = on(Server::host(&server));
    let title = h.snapshot();
    assert!(title.contains("play online"), "{title}");
    play_online(&mut h);
    assert_eq!(view(&h), View::Line(Line::Connecting));
    let lines = run(&mut h, &server, 1);
    assert_eq!(lines, [Line::Connecting, Line::Finding]);
    let shown = room(&h);
    let you = shown.you.unwrap_or_else(|| panic!("no seat: {shown:?}"));
    assert_eq!(shown.seats.len(), Trails::SEATS);
    for (seat, (who, _)) in shown.seats.iter().enumerate() {
        assert_eq!(*who, if seat == you { Who::You } else { Who::Bot });
    }
    assert!(shown.scene.riders[you].riding);
    let shot = h.snapshot();
    assert!(shot.contains("you 0") && shot.contains("bots"), "{shot}");

    server.borrow_mut().stop();
    h.wait(0.5);
    assert_eq!(view(&h), View::Line(Line::Lost));
    assert!(h.snapshot().contains("Lost the connection"));
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title"]);
    // Offline play is still there.
    h.act(UiAction::Up);
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title", "arena"]);
}

#[test]
fn a_turn_reaches_the_room_and_turns_the_players_rider() {
    let server = serving();
    let mut h = on(Server::host(&server));
    play_online(&mut h);
    run(&mut h, &server, 1);
    let before = room(&h);
    let you = before.you.unwrap_or_else(|| panic!("no seat"));
    let heading = before.scene.riders[you].heading;
    let turn = trails::bots::moves(heading)[1];
    h.act(crate::action(turn));
    let mut turned = false;
    for _ in 0..10 {
        server.borrow_mut().step();
        for _ in 0..4 {
            h.wait(FRAME);
            turned |= room(&h).scene.riders[you].heading == turn;
        }
    }
    assert!(turned, "the rider never turned {turn:?}");
}

#[test]
fn cancel_asks_before_it_leaves_and_the_room_rides_on_meanwhile() {
    let server = serving();
    let mut h = on(Server::host(&server));
    play_online(&mut h);
    run(&mut h, &server, 1);
    assert_eq!(server.borrow().humans(), 1);
    h.act(UiAction::Cancel);
    assert!(h.snapshot().contains("Leave the room?"));
    let before = room(&h).scene;
    run(&mut h, &server, 1);
    assert_ne!(room(&h).scene, before, "the room stopped");
    let asks = |h: &Harness<Data>| h.screen::<Arena>().is_some_and(Arena::is_leaving);
    assert!(asks(&h));
    // Cancel again rides on, and Confirm leaves.
    h.act(UiAction::Cancel);
    assert!(!asks(&h));
    h.act(UiAction::Cancel);
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title"]);
    server.borrow_mut().step();
    server.borrow_mut().step();
    assert_eq!(server.borrow().humans(), 0, "the bot has its seat back");
}

#[test]
fn a_room_rides_on_without_the_windows_focus() {
    let server = serving();
    let mut h = on(Server::host(&server));
    play_online(&mut h);
    run(&mut h, &server, 1);
    h.system(SystemEvent::FocusLost);
    // Past the five silent seconds the server allows.
    run(&mut h, &server, 7);
    assert_eq!(h.screens(), ["title", "online"]);
    assert!(matches!(view(&h), View::Room(_)));
    assert_eq!(server.borrow().humans(), 1);
}

#[test]
fn a_crashed_player_watches_and_then_sees_who_won() {
    let server = serving();
    let mut h = on(Server::host(&server));
    play_online(&mut h);
    run(&mut h, &server, 1);
    let (mut watched, mut over) = (false, false);
    for _ in 0..240 {
        run(&mut h, &server, 1);
        let shown = room(&h);
        let shot = h.snapshot();
        if shown.watching {
            if !watched {
                // Its line reads over the arena.
                insta::assert_binary_snapshot!("watching.png", picture(&h));
            }
            watched = true;
            assert!(shot.contains("Watching until the next round"), "{shot}");
        }
        if shown.over.is_some() {
            over = true;
            assert!(shot.contains("the round"), "{shot}");
            break;
        }
    }
    assert!(watched && over, "watched {watched}, over {over}");
    // Between two rounds Cancel leaves at once, as offline.
    h.act(UiAction::Cancel);
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn a_full_server_is_asked_again_once_its_wait_is_over() {
    let config = DirectorConfig::new()
        .with_rooms_max(0)
        .with_rooms_warm(0)
        .with_retry_after_s(3);
    let server = Server::new(config, trails::made());
    let mut h = on(Server::host(&server));
    play_online(&mut h);
    let lines = run(&mut h, &server, 8);
    let busy = [3, 2, 1].map(Line::Busy);
    let asked = [Line::Connecting, Line::Finding];
    assert!(
        lines.starts_with(&[asked.as_slice(), &busy, &asked[1..], &busy].concat()),
        "{lines:?}"
    );
    let shot = h.snapshot();
    assert!(
        shot.contains("All rooms are full. Trying again in"),
        "{shot}"
    );
    h.act(UiAction::Cancel);
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn a_server_of_another_build_says_so_and_is_not_asked_again() {
    let made = trails::made();
    let other = Made::new(made.game.clone(), ContentHash(made.content.0 ^ 1));
    let server = Server::new(DirectorConfig::new(), other);
    let mut h = on(Server::host(&server));
    play_online(&mut h);
    let lines = run(&mut h, &server, 20);
    assert_eq!(lines.last(), Some(&Line::NewVersion { reload: false }));
    assert_eq!(server.borrow().linked.len(), 1);
    assert!(h.snapshot().contains("A new version is out"));
    assert!(!h.snapshot().contains("Reload"));
    // In a page, loading it again brings the new build.
    h.ctx_mut().platform.target = "web".into();
    h.wait(FRAME);
    assert!(h.snapshot().contains("Reload the page"));
    h.act(UiAction::Cancel);
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn no_network_and_a_page_with_no_safe_server_say_so() {
    let mut h = on(Host::default());
    play_online(&mut h);
    h.wait(FRAME);
    assert_eq!(view(&h), View::Line(Line::Lost));
    let secure = Host {
        secure_page: true,
        ..Host::default()
    };
    let mut h = on(secure);
    play_online(&mut h);
    h.wait(FRAME);
    assert_eq!(view(&h), View::Line(Line::Insecure));
    assert!(h.snapshot().contains("needs a wss://"));
}

#[test]
fn the_server_file_found_at_run_time_names_the_server() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let urls = Rc::clone(&asked);
    let host = Host {
        file: Rc::new(|| {
            let text = r#"(server: "wss://play.example.com/play")"#.to_owned();
            Box::pin(std::future::ready(Ok(Some(text))))
        }),
        connect: Rc::new(move |url| {
            urls.borrow_mut().push(url.to_owned());
            Err("a test".to_owned())
        }),
        ..Host::default()
    };
    let mut h = on(host);
    play_online(&mut h);
    h.wait(0.5);
    assert_eq!(*asked.borrow(), ["wss://play.example.com/play"]);
}

#[test]
fn the_room_as_a_picture() {
    let server = serving();
    let mut h = on(Server::host(&server));
    play_online(&mut h);
    run(&mut h, &server, 1);
    insta::assert_binary_snapshot!("online.png", picture(&h));
}
