//! The bridge in a test thread, with a `tungstenite` client playing the
//! page: its hello, then the link's server over the toy game on the
//! headless backend, as the toy's link host runs it (`crate::toy::link`),
//! and `attach` talking to it through the bridge.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use shuyi_platform::App;
use shuyi_platform::headless::HeadlessPlatform;
use shuyi_platform::link::{Handled, Server};
use shuyi_ui::perf::PerfClock;
use shuyi_ui::toy;
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::HandshakeError;

use super::*;
use crate::contract::attach::{AttachInput, attach};
use crate::contract::codes;
use crate::frame_png::Step;
use crate::toy::link::{GAME, LinkHost, TOKEN};

const PAGE_ORIGIN: &str = "http://127.0.0.1:8000";

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-serve-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn bridge() -> Bridge {
    Bridge::start(&ServeInput::default(), TOKEN.to_owned()).unwrap()
}

/// Waits for the bridge to print a line holding `needle`, skipping others.
/// At most ten seconds in all, however many other lines come.
fn wait_for(bridge: &Bridge, needle: &str) {
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while std::time::Instant::now() < until {
        match bridge.next_line(Duration::from_millis(100)) {
            Some(line) if line.contains(needle) => return,
            _ => {}
        }
    }
    panic!("the bridge never printed `{needle}`");
}

fn input(address: SocketAddr, steps: Vec<Step>) -> AttachInput {
    AttachInput {
        address: address.to_string(),
        token: TOKEN.to_owned(),
        steps,
        ..AttachInput::default()
    }
}

/// A WebSocket to `address`, as a page served from `origin` opens one.
fn dial(address: SocketAddr, origin: &str) -> Result<WebSocket<TcpStream>, tungstenite::Error> {
    let mut request = format!("ws://{address}/").into_client_request()?;
    request
        .headers_mut()
        .insert("Origin", origin.parse().unwrap());
    let stream = TcpStream::connect(address)?;
    match tungstenite::client(request, stream) {
        Ok((ws, _)) => Ok(ws),
        Err(HandshakeError::Failure(e)) => Err(e),
        Err(HandshakeError::Interrupted(_)) => panic!("a blocking handshake was interrupted"),
    }
}

fn page_hello(token: &str) -> Message {
    let hello = Page::Hello {
        token: token.to_owned(),
        link: VERSION,
        game: GAME.to_owned(),
    };
    Message::text(hello.to_line())
}

/// A page attached to a bridge: the toy game behind the link's server, in
/// a thread, until it is dropped.
struct PageHost {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl PageHost {
    /// The page, dialled from 127.0.0.1's origin, its hello said.
    fn attach(bridge: &Bridge) -> Self {
        let mut ws = dial(bridge.address(), PAGE_ORIGIN).unwrap();
        ws.send(page_hello(TOKEN)).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let thread = thread::spawn(move || run_page(ws, &stopping));
        wait_for(bridge, "page attached: Toy");
        Self {
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for PageHost {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The page's loop: each message read is a line for the server, its
/// answers sent one a message, and a frame about every millisecond.
fn run_page(mut ws: WebSocket<TcpStream>, stop: &AtomicBool) {
    let mut app = App::running(toy::game());
    let mut platform = HeadlessPlatform::new()
        .with_clock(PerfClock::fake())
        .with_fake_memory();
    let new_server = || Server::new(TOKEN.to_owned(), GAME.to_owned());
    let mut server = new_server();
    let mut out = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        loop {
            match read_now(&mut ws) {
                Ok(Some(Message::Text(text))) => match server.handle(&text, &app) {
                    Handled::Answer(answer) => out.push(answer),
                    Handled::Close(last) => {
                        out.extend(last);
                        out.push(Page::Close.to_line());
                        server = new_server();
                    }
                    Handled::Detached => out.push(Page::Detached.to_line()),
                    _ => {}
                },
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(_) => return,
            }
        }
        let mut input = Vec::new();
        server.input(&app, &mut input);
        platform.push_input(&input);
        let _ = app.frame_after(&mut platform, 1.0 / 60.0);
        out.extend(server.after_frame(&app));
        if server.wants_screenshot() {
            out.push(server.screenshot(b"\x89PNG", 2, 1));
        }
        if server.wants_snapshot() {
            let snapshot = app.heap_snapshot(&mut platform);
            out.push(server.snapshot(&app, snapshot));
        }
        for line in out.drain(..) {
            if ws.send(Message::text(line)).is_err() {
                return;
            }
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _ = ws.close(None);
}

/// Makes a read of `stream` fail past `wait`, so a test that waits for
/// what never comes fails, not hangs. Never for a socket read again after
/// a timeout: on Windows, a read that times out can lose what arrives as
/// it ends (4224).
#[expect(
    clippy::disallowed_methods,
    reason = "a test's read that times out fails the test: none is read again after it"
)]
fn give_up_after(stream: &TcpStream, wait: Duration) {
    stream.set_read_timeout(Some(wait)).unwrap();
}

/// A client attached by hand: its hello said and answered.
fn raw_client(address: SocketAddr) -> (TcpStream, BufReader<TcpStream>) {
    let mut stream = TcpStream::connect(address).unwrap();
    let hello = Request::Hello {
        token: TOKEN.to_owned(),
        link: VERSION,
    };
    stream
        .write_all(format!("{}\n", hello.to_line()).as_bytes())
        .unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert!(
        matches!(Answer::from_line(&line), Ok(Answer::Hello { .. })),
        "{line}"
    );
    (stream, reader)
}

#[test]
fn its_arguments_are_a_port_and_an_origin() {
    assert_eq!(parse_args(&args(&["--serve"])), Ok(ServeInput::default()));
    let parsed = parse_args(&args(&[
        "--serve",
        "--port",
        "7878",
        "--origin",
        "http://192.168.1.5:8000/",
    ]))
    .unwrap();
    assert_eq!(parsed.port, 7878);
    assert_eq!(parsed.origin.as_deref(), Some("http://192.168.1.5:8000"));
    for wrong in [
        &["--serve", "--port", "70000"][..],
        &["--serve", "--port"],
        &["--serve", "--origin", "192.168.1.5"],
        &["--serve", "127.0.0.1:1"],
        &["--serve", "--token", TOKEN],
    ] {
        assert!(parse_args(&args(wrong)).is_err(), "{wrong:?}");
    }
    assert!(usage("shuyi").contains("attach --serve [--port P] [--origin <url>]"));
}

#[test]
fn a_page_must_come_from_loopback_or_the_origin_named() {
    for origin in [
        "http://127.0.0.1",
        "http://127.0.0.1:8000",
        "http://localhost",
        "http://localhost:5173",
    ] {
        assert!(origin_allowed(Some(origin), None), "{origin}");
    }
    for origin in [
        "https://127.0.0.1:8000",
        "http://127.0.0.1.evil.example",
        "http://localhost.evil.example:80",
        "http://evil.example",
        "http://127.0.0.1:port",
        "http://192.168.1.5:8000",
        "null",
        "",
    ] {
        assert!(!origin_allowed(Some(origin), None), "{origin}");
    }
    assert!(!origin_allowed(None, None));
    let named = Some("http://192.168.1.5:8000");
    assert!(origin_allowed(Some("http://192.168.1.5:8000"), named));
    assert!(origin_allowed(
        Some("http://192.168.1.5:8000"),
        Some("http://192.168.1.5:8000/")
    ));
    assert!(!origin_allowed(Some("http://192.168.1.5:8001"), named));
    assert!(!origin_allowed(None, named));
}

#[test]
fn the_hash_names_the_loopback_port_and_a_random_token() {
    let a = random_token().unwrap();
    let b = random_token().unwrap();
    assert_eq!(a.len(), 32);
    assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a, b);
    let bridge = bridge();
    assert!(bridge.address().ip().is_loopback());
    assert_eq!(
        bridge.hash(),
        format!("#link=127.0.0.1:{}&token={TOKEN}", bridge.address().port())
    );
}

/// `attach` through the bridge and the page gets what it gets over a
/// direct link to the same game; and once its client has gone, the page
/// takes the next one's hello.
#[test]
fn through_the_bridge_attach_gets_what_a_direct_link_gets() {
    let bridge = bridge();
    let _page = PageHost::attach(&bridge);
    let direct = LinkHost::start();
    let asked = |address: SocketAddr| {
        let mut asked = input(address, vec![Step::Keys("f".into())]);
        asked.frames = 2;
        asked.screenshot = Some("shot.png".to_owned());
        asked
    };
    let (dir_bridged, dir_direct) = (scratch("bridged"), scratch("direct"));
    let bridged = attach(&asked(bridge.address()), &dir_bridged);
    let direct_address: SocketAddr = direct.address().parse().unwrap();
    let straight = attach(&asked(direct_address), &dir_direct);
    assert!(bridged.ok, "{bridged:?}");
    let (b, s) = (bridged.result.unwrap(), straight.result.unwrap());
    assert_eq!(
        (b.link, b.game.as_str(), b.phase.as_str()),
        (s.link, s.game.as_str(), s.phase.as_str())
    );
    assert_eq!((&b.screens, &b.top_screen), (&s.screens, &s.top_screen));
    assert_eq!(b.screens, ["home", "menu"]);
    assert_eq!(b.frame, s.frame);
    assert_eq!(b.screenshot, s.screenshot);
    assert_eq!(
        std::fs::read(dir_bridged.join("shot.png")).unwrap(),
        std::fs::read(dir_direct.join("shot.png")).unwrap()
    );
    assert_eq!(bridged.limits, straight.limits);
    wait_for(&bridge, "client went");
    // The next client: the page's server waited for its hello.
    let again = attach(&input(bridge.address(), Vec::new()), &dir_bridged);
    assert!(again.ok, "{again:?}");
    assert_eq!(again.result.unwrap().screens, ["home", "menu"]);
}

#[test]
fn a_page_from_another_origin_is_refused_with_403() {
    let bridge = bridge();
    let Err(tungstenite::Error::Http(response)) = dial(bridge.address(), "http://evil.example")
    else {
        panic!("the page was let in");
    };
    assert_eq!(response.status(), 403);
    wait_for(&bridge, "refused a page from http://evil.example");
}

#[test]
fn a_page_whose_hello_has_the_wrong_token_is_closed() {
    let bridge = bridge();
    let mut ws = dial(bridge.address(), PAGE_ORIGIN).unwrap();
    ws.send(page_hello("fedcba9876543210fedcba9876543210"))
        .unwrap();
    wait_for(&bridge, "refused a page whose hello had the wrong token");
    assert!(!matches!(ws.read(), Ok(Message::Text(_))));
    // No page is attached, so a client hears so.
    let answer = attach(&input(bridge.address(), Vec::new()), &scratch("no-page"));
    assert!(
        answer
            .error
            .as_deref()
            .unwrap_or_default()
            .contains("no web page"),
        "{answer:?}"
    );
}

#[test]
fn a_client_while_no_page_is_attached_is_told_to_open_it() {
    let bridge = bridge();
    let answer = attach(&input(bridge.address(), Vec::new()), &scratch("none"));
    assert_eq!(answer.code.as_deref(), Some(codes::LINK_LOST.0));
    let error = answer.error.unwrap();
    assert!(
        error.contains("no web page is attached") && error.contains(&bridge.hash()),
        "{error}"
    );
    wait_for(&bridge, "refused a client: no page is attached");
}

#[test]
fn a_client_whose_hello_has_the_wrong_token_is_closed() {
    let bridge = bridge();
    let _page = PageHost::attach(&bridge);
    let mut wrong = input(bridge.address(), Vec::new());
    wrong.token = "fedcba9876543210fedcba9876543210".to_owned();
    let answer = attach(&wrong, &scratch("token"));
    assert_eq!(
        answer.code.as_deref(),
        Some(codes::LINK_TOKEN.0),
        "{answer:?}"
    );
    wait_for(&bridge, "refused a client whose hello had the wrong token");
}

#[test]
fn a_second_page_hears_busy() {
    let bridge = bridge();
    let _page = PageHost::attach(&bridge);
    let mut second = dial(bridge.address(), PAGE_ORIGIN).unwrap();
    second.send(page_hello(TOKEN)).unwrap();
    let Ok(Message::Text(text)) = second.read() else {
        panic!("no answer");
    };
    assert_eq!(Answer::from_line(&text), Ok(Answer::Busy));
    wait_for(&bridge, "refused a second page");
}

#[test]
fn a_second_client_hears_busy_and_the_page_going_closes_the_first() {
    let bridge = bridge();
    let page = PageHost::attach(&bridge);
    let (_first, mut reader) = raw_client(bridge.address());
    wait_for(&bridge, "client attached");
    let answer = attach(&input(bridge.address(), Vec::new()), &scratch("busy"));
    assert_eq!(answer.code.as_deref(), Some(codes::LINK_LOST.0));
    assert!(answer.error.unwrap().contains("another client"));
    wait_for(&bridge, "refused a second client");
    // The page goes: the first client hears why, and is closed.
    drop(page);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let Ok(Answer::Error { error }) = Answer::from_line(&line) else {
        panic!("{line}");
    };
    assert!(error.contains("closed its link"), "{error}");
    line.clear();
    assert_eq!(reader.read_line(&mut line).unwrap_or(0), 0, "{line}");
    wait_for(&bridge, "page went: Toy");
}

/// The next text message the page reads (at most 10 seconds).
fn page_reads(page: &mut WebSocket<TcpStream>) -> String {
    match page.read() {
        Ok(Message::Text(text)) => text.to_string(),
        other => panic!("the page read {other:?}"),
    }
}

/// A client's hello line.
fn hello_line() -> String {
    let hello = Request::Hello {
        token: TOKEN.to_owned(),
        link: VERSION,
    };
    format!("{}\n", hello.to_line())
}

/// What the page sends after its client went, until it says it took that
/// (`Page::Detached`), was for that client: a late answer and a late close
/// never reach the next client, whose hello waits for the page.
#[test]
fn a_late_message_for_a_client_that_went_never_reaches_the_next() {
    let bridge = bridge();
    let mut page = dial(bridge.address(), PAGE_ORIGIN).unwrap();
    give_up_after(page.get_ref(), Duration::from_secs(10));
    page.send(page_hello(TOKEN)).unwrap();
    wait_for(&bridge, "page attached: Toy");
    let answer = Answer::Hello {
        link: VERSION,
        game: GAME.to_owned(),
    }
    .to_line();
    // Client A says hello, is answered, and goes.
    let mut a = TcpStream::connect(bridge.address()).unwrap();
    a.write_all(hello_line().as_bytes()).unwrap();
    assert_eq!(page_reads(&mut page), hello_line().trim_end());
    page.send(Message::text(answer.clone())).unwrap();
    let mut a_reader = BufReader::new(a.try_clone().unwrap());
    let mut line = String::new();
    a_reader.read_line(&mut line).unwrap();
    assert_eq!(line.trim_end(), answer);
    drop((a, a_reader));
    assert_eq!(page_reads(&mut page), Request::Detached.to_line());
    // Client B comes before the page has taken that.
    let mut b = TcpStream::connect(bridge.address()).unwrap();
    b.write_all(hello_line().as_bytes()).unwrap();
    thread::sleep(Duration::from_millis(100));
    let late = Answer::Error {
        error: "late, for A".to_owned(),
    };
    page.send(Message::text(late.to_line())).unwrap();
    page.send(Message::text(Page::Close.to_line())).unwrap();
    page.send(Message::text(Page::Detached.to_line())).unwrap();
    // Only now does B's hello reach the page, and B hears its own answer.
    assert_eq!(page_reads(&mut page), hello_line().trim_end());
    page.send(Message::text(answer.clone())).unwrap();
    let mut b_reader = BufReader::new(b.try_clone().unwrap());
    give_up_after(&b, Duration::from_secs(10));
    let mut line = String::new();
    b_reader.read_line(&mut line).unwrap();
    assert_eq!(line.trim_end(), answer);
}

/// At most `MAX_PENDING` connections may be saying who they are: one past
/// that is closed at once, without the token.
#[test]
fn connections_that_say_nothing_are_capped() {
    let bridge = bridge();
    let idle: Vec<TcpStream> = (0..MAX_PENDING)
        .map(|_| TcpStream::connect(bridge.address()).unwrap())
        .collect();
    thread::sleep(Duration::from_millis(300));
    let mut over = TcpStream::connect(bridge.address()).unwrap();
    give_up_after(&over, Duration::from_secs(5));
    match over.read(&mut [0; 1]) {
        Ok(0) => {}
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted
            ) => {}
        other => panic!("the connection past the cap stayed open: {other:?}"),
    }
    drop(idle);
}

/// `serve` prints the hash first, then the bridge's lines, until it is told
/// to stop; a port already taken is a setup to fix.
#[test]
fn serve_prints_the_hash_then_each_line_until_stopped() {
    let printed = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let done = Arc::new(AtomicBool::new(false));
    let (into, told) = (Arc::clone(&printed), Arc::clone(&done));
    let thread = thread::spawn(move || {
        serve(
            &ServeInput::default(),
            |line| into.lock().unwrap().push(line.to_owned()),
            || told.load(Ordering::Relaxed),
        )
    });
    let seen = |needle: &str| {
        for _ in 0..1_000 {
            if let Some(line) = printed.lock().unwrap().iter().find(|l| l.contains(needle)) {
                return line.clone();
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("never printed `{needle}`");
    };
    let hash = seen("#link=");
    assert!(printed.lock().unwrap()[0].starts_with("#link=127.0.0.1:"));
    let address: SocketAddr = hash["#link=".len()..hash.find('&').unwrap()]
        .parse()
        .unwrap();
    let token = &hash[hash.find("&token=").unwrap() + "&token=".len()..];
    let mut page = dial(address, PAGE_ORIGIN).unwrap();
    page.send(page_hello(token)).unwrap();
    seen("page attached: Toy");
    done.store(true, Ordering::Relaxed);
    assert_eq!(thread.join().unwrap(), 0);

    let in_use = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = in_use.local_addr().unwrap().port();
    let input = ServeInput {
        port,
        ..ServeInput::default()
    };
    assert_eq!(serve(&input, |_| {}, || true), 3);
}

#[test]
fn a_page_of_another_link_version_or_with_no_hello_is_refused() {
    let bridge = bridge();
    let mut page = dial(bridge.address(), PAGE_ORIGIN).unwrap();
    let hello = Page::Hello {
        token: TOKEN.to_owned(),
        link: VERSION + 1,
        game: GAME.to_owned(),
    };
    page.send(Message::text(hello.to_line())).unwrap();
    wait_for(&bridge, "refused a page of link version");
    let mut page = dial(bridge.address(), PAGE_ORIGIN).unwrap();
    page.send(Message::binary(vec![1, 2, 3])).unwrap();
    wait_for(&bridge, "refused a page that said no hello");
}

#[test]
fn a_client_of_another_link_version_hears_the_bridges() {
    let bridge = bridge();
    let mut client = TcpStream::connect(bridge.address()).unwrap();
    let hello = Request::Hello {
        token: TOKEN.to_owned(),
        link: VERSION + 1,
    };
    client
        .write_all(format!("{}\n", hello.to_line()).as_bytes())
        .unwrap();
    let mut line = String::new();
    BufReader::new(client).read_line(&mut line).unwrap();
    assert!(
        matches!(Answer::from_line(&line), Ok(Answer::Hello { link, .. }) if link == VERSION),
        "{line}"
    );
    wait_for(&bridge, "refused a client of another link version");
}

/// `detached` is the bridge's own line: a client that sends it is let go,
/// and the page hears only the bridge's, once.
#[test]
fn a_client_that_sends_the_bridges_detached_is_let_go() {
    let bridge = bridge();
    let mut page = dial(bridge.address(), PAGE_ORIGIN).unwrap();
    give_up_after(page.get_ref(), Duration::from_secs(10));
    page.send(page_hello(TOKEN)).unwrap();
    wait_for(&bridge, "page attached: Toy");
    let mut a = TcpStream::connect(bridge.address()).unwrap();
    a.write_all(hello_line().as_bytes()).unwrap();
    assert_eq!(page_reads(&mut page), hello_line().trim_end());
    a.write_all(format!("{}\n", Request::Detached.to_line()).as_bytes())
        .unwrap();
    wait_for(
        &bridge,
        "client let go: it sent the bridge's own `detached`",
    );
    // The bridge's own, then nothing more from the client.
    assert_eq!(page_reads(&mut page), Request::Detached.to_line());
    give_up_after(page.get_ref(), Duration::from_millis(200));
    assert!(page.read().is_err(), "the page heard more");
    give_up_after(&a, Duration::from_secs(5));
    match a.read(&mut [0; 1]) {
        Ok(0) => {}
        Err(e) if !matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
        other => panic!("the client stayed attached: {other:?}"),
    }
}

/// When the page closes a client, the next one waits for it to take a
/// `Detached` too: a second close the page sends for the first client's
/// later lines never closes the next.
#[test]
fn after_the_page_closes_a_client_a_stale_close_never_reaches_the_next() {
    let bridge = bridge();
    let mut page = dial(bridge.address(), PAGE_ORIGIN).unwrap();
    give_up_after(page.get_ref(), Duration::from_secs(10));
    page.send(page_hello(TOKEN)).unwrap();
    wait_for(&bridge, "page attached: Toy");
    let mut a = TcpStream::connect(bridge.address()).unwrap();
    a.write_all(hello_line().as_bytes()).unwrap();
    assert_eq!(page_reads(&mut page), hello_line().trim_end());
    page.send(Message::text(Page::Close.to_line())).unwrap();
    wait_for(&bridge, "client closed by the page");
    assert_eq!(page_reads(&mut page), Request::Detached.to_line());
    let mut b = TcpStream::connect(bridge.address()).unwrap();
    b.write_all(hello_line().as_bytes()).unwrap();
    thread::sleep(Duration::from_millis(100));
    page.send(Message::text(Page::Close.to_line())).unwrap();
    page.send(Message::text(Page::Detached.to_line())).unwrap();
    assert_eq!(page_reads(&mut page), hello_line().trim_end());
    let answer = Answer::Hello {
        link: VERSION,
        game: GAME.to_owned(),
    }
    .to_line();
    page.send(Message::text(answer.clone())).unwrap();
    give_up_after(&b, Duration::from_secs(10));
    let mut line = String::new();
    BufReader::new(b.try_clone().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert_eq!(line.trim_end(), answer);
    drop(a);
}
