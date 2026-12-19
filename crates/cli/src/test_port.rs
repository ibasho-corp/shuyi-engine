//! An address that refuses a connection, held for as long as a test needs
//! it.
//!
//! A test used to find "a port nothing listens on" by binding a listener
//! to port 0, reading its port and dropping it. Between the drop and the
//! test's connect, another test running in parallel could bind the same
//! port, and the connect found it (ticket 4237: a link host answered
//! with another token, `SH0004`, where no build, `SH1005`, was meant).
//! `Refused` binds a socket to a port and keeps it, but never listens on
//! it: a connect to it is refused (Linux and macOS answer it with a
//! reset, Windows too after its retries), and no other socket can take
//! its port while it lives. The socket doesn't set `SO_REUSEADDR`, so
//! Linux lets no other socket share its port, even one that sets it.
//!
//! `shuyi-cli`'s tests reach it as `crate::test_port`; the network tests
//! of `shuyi-app` and `shuyi` include this file with `#[path]`, so it
//! declares no module of its own and names nothing of the crate.
//! `test_port_guard` fails a test that still drops a listener to find a
//! free port.

// Ticket 4237.

use std::net::{Ipv4Addr, SocketAddr};

use socket2::{Domain, Protocol, Socket, Type};

/// A port on the loopback that refuses a connection while this lives.
pub struct Refused {
    _socket: Socket,
    address: SocketAddr,
}

impl Refused {
    /// Binds a socket to a free port of `127.0.0.1`, and doesn't listen.
    pub fn new() -> Self {
        let socket = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))
            .unwrap_or_else(|e| panic!("a socket: {e}"));
        let any = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        socket
            .bind(&any.into())
            .unwrap_or_else(|e| panic!("a port of the loopback: {e}"));
        let address = socket
            .local_addr()
            .ok()
            .and_then(|a| a.as_socket())
            .unwrap_or_else(|| panic!("the bound socket's address"));
        Self {
            _socket: socket,
            address,
        }
    }

    /// The address, as `host:port`.
    pub fn address(&self) -> String {
        self.address.to_string()
    }
}
