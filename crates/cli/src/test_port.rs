//! An address that refuses a connection, held for as long as a test needs
//! it.
//!
//! A test used to find "a port nothing listens on" by binding a listener
//! to port 0, reading its port and dropping it. Between the drop and the
//! test's connect, another test running in parallel could bind the same
//! port, and the connect found it (a link host answered with another
//! token, `SH0004`, where no build, `SH1005`, was meant).
//! `Refused` binds a socket to a port and keeps it, and no socket listens
//! on that port: a connect to it is refused, and no test that asks the
//! system for a free port is given it while this lives.
//!
//! The socket is also connected, to a listener `Refused` keeps beside it.
//! A socket only bound isn't enough: macOS finds it for the
//! connect's first packet, sees it closed, and drops the packet with no
//! answer (XNU's `tcp_input`: `tp->t_state == TCPS_CLOSED` goes to `drop`,
//! where no socket at all goes to `dropwithreset`), so the connect ends
//! at the caller's timeout, not refused. A connected socket is found only
//! by packets from its own peer; any other connect to its port finds no
//! socket, and every system answers that with a reset:
//!
//! - Linux and macOS refuse the connect at once;
//! - Windows refuses it too, after it has tried the connect again a few
//!   times (about two seconds on the loopback).
//!
//! What holds the port, on each:
//!
//! - Linux gives a port to a second socket only when both sockets set
//!   `SO_REUSEADDR`, and this one doesn't set it;
//! - Windows gives a bound port to no second socket that doesn't set
//!   `SO_REUSEADDR`, and the standard library's listener doesn't there;
//! - macOS never picks a port in use for a bind to port 0 (XNU's
//!   `in_pcbbind`: "For implicit bind (lport == 0), we always use an
//!   unused port, so REUSEADDR|REUSEPORT don't apply"). A bind that
//!   *names* the port and sets `SO_REUSEADDR`, as the standard library's
//!   listener does on Unix, does get it there, since a connected socket
//!   doesn't count against one; no test names a port it didn't bind
//!   itself.
//!
//! `shuyi-cli`'s tests reach it as `crate::test_port`; the network tests
//! of `shuyi-app` and `shuyi` include this file with `#[path]`, so it
//! declares no module of its own and names nothing of the crate.
//! `test_port_guard` fails a test that still drops a listener to find a
//! free port.

// Tickets 4237 and 4245.

use std::net::{Ipv4Addr, SocketAddr};

use socket2::{Domain, Protocol, Socket, Type};

/// A port on the loopback that refuses a connection while this lives.
pub struct Refused {
    /// Bound to the port, and connected to `_peer`.
    _socket: Socket,
    /// The listener `_socket` is connected to. It never accepts: the
    /// link waits in its queue, and stays up while both live.
    _peer: Socket,
    address: SocketAddr,
}

impl Refused {
    /// Binds a socket to a free port of `127.0.0.1` and connects it to a
    /// listener of its own, so nothing listens on the port.
    pub fn new() -> Self {
        let peer = bound();
        peer.listen(1)
            .unwrap_or_else(|e| panic!("the peer listens: {e}"));
        let socket = bound();
        socket
            .connect(&address_of(&peer).into())
            .unwrap_or_else(|e| panic!("a connect to the peer: {e}"));
        let address = address_of(&socket);
        Self {
            _socket: socket,
            _peer: peer,
            address,
        }
    }

    /// The address, as `host:port`.
    pub fn address(&self) -> String {
        self.address.to_string()
    }
}

/// A TCP socket bound to a free port of `127.0.0.1`, without
/// `SO_REUSEADDR`.
fn bound() -> Socket {
    let socket = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))
        .unwrap_or_else(|e| panic!("a socket: {e}"));
    let any = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    socket
        .bind(&any.into())
        .unwrap_or_else(|e| panic!("a port of the loopback: {e}"));
    socket
}

/// The address `socket` is bound to.
fn address_of(socket: &Socket) -> SocketAddr {
    socket
        .local_addr()
        .ok()
        .and_then(|a| a.as_socket())
        .unwrap_or_else(|| panic!("the bound socket's address"))
}
