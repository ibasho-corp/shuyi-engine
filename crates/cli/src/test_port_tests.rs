//! `test_port::Refused` does what its name says, on each system the
//! tests run on: a connect to its address is refused, soon, and its port
//! stays its own. They are here, not in `test_port.rs`, which the network
//! tests of `shuyi-app` and `shuyi` include whole.

// Ticket 4245.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use socket2::{Domain, Protocol, Socket, Type};

use crate::test_port::Refused;

/// How long a refusal may take. Linux and macOS refuse at the first
/// packet; Windows tries the connect again before it gives up, about two
/// seconds on the loopback.
const SOON: Duration = if cfg!(windows) {
    Duration::from_secs(4)
} else {
    Duration::from_secs(1)
};

fn address(refused: &Refused) -> SocketAddr {
    refused
        .address()
        .parse()
        .unwrap_or_else(|e| panic!("{}: {e}", refused.address()))
}

#[test]
fn a_connect_to_it_is_refused_soon() {
    // More than one, as a system that answered the first by luck (a queue
    // of one, say) would not answer the next.
    let refused = Refused::new();
    for attempt in 0..3 {
        let start = Instant::now();
        // A timeout well past `SOON`: a connect that gets no answer fails
        // as timed out, and one that is slow fails the time below.
        let Err(error) = TcpStream::connect_timeout(&address(&refused), SOON * 3) else {
            panic!("connect {attempt} to {} was accepted", refused.address());
        };
        let took = start.elapsed();
        assert_eq!(
            error.kind(),
            ErrorKind::ConnectionRefused,
            "connect {attempt}: {error}"
        );
        assert!(took < SOON, "connect {attempt} took {took:?}");
    }
}

#[test]
fn its_port_is_its_own_while_it_lives() {
    let refused = Refused::new();
    let again = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))
        .unwrap_or_else(|e| panic!("a socket: {e}"));
    let Err(error) = again.bind(&address(&refused).into()) else {
        panic!("a second socket was bound to {}", refused.address());
    };
    assert_eq!(error.kind(), ErrorKind::AddrInUse, "{error}");
}

#[test]
fn a_port_asked_of_the_system_is_never_one_held() {
    // What the tests beside it do: bind port 0 and read the port given.
    // Each listener is kept, so the system has to give a new port each
    // time.
    let held: Vec<Refused> = (0..8).map(|_| Refused::new()).collect();
    let taken: Vec<u16> = held.iter().map(|r| address(r).port()).collect();
    let mut listeners = Vec::new();
    for _ in 0..200 {
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap_or_else(|e| panic!("a listener: {e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("its address: {e}"))
            .port();
        assert!(!taken.contains(&port), "port {port} is held as refused");
        listeners.push(listener);
    }
}

#[test]
fn two_of_them_hold_two_ports() {
    let (one, two) = (Refused::new(), Refused::new());
    assert_ne!(one.address(), two.address());
}
