//! The server's settings: [`ServerConfig`], built in code or read from RON.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde::Deserialize;
use shuyi_net::director::DirectorConfig;

use crate::ServerError;

/// How a server runs: where it listens, its limits, its director's
/// settings, and the proxy in front of it, if any.
///
/// Read from RON with [`from_ron`](Self::from_ron); a field left out
/// keeps its default, and an unknown one is refused. The file's name and
/// place are the game's:
///
/// ```
/// use shuyi_server::{ProxyHeader, ServerConfig};
///
/// let config = ServerConfig::from_ron(
///     r#"(
///         listen: "0.0.0.0:443",
///         max_conns: 200,
///         per_ip: 4,
///         max_msg_bytes: 512,
///         queue_max: 64,
///         director: (rooms_max: 10, rooms_warm: 1, msgs_per_second: 30),
///         behind_proxy: Some((from: ["127.0.0.1"], header: CfConnectingIp)),
///     )"#,
/// )?;
/// assert_eq!(config.listen().port(), 443);
/// assert_eq!(config.director().rooms_max(), 10);
/// let proxy = config.behind_proxy().expect("set above");
/// assert_eq!(proxy.header(), ProxyHeader::CfConnectingIp);
/// # Ok::<(), shuyi_server::ServerError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ServerConfig {
    listen: SocketAddr,
    max_conns: u32,
    per_ip: u32,
    max_msg_bytes: u32,
    queue_max: u32,
    director: DirectorConfig,
    behind_proxy: Option<Proxy>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerConfig {
    /// Listens on `127.0.0.1:7777`, plain; at most 200 sockets, 4 from one
    /// address, 512 bytes a message and 64 frames waiting for a player;
    /// the director's defaults ([`DirectorConfig::new`]: 10 rooms, 1 kept
    /// warm, 30 messages a second); no proxy.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            listen: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 7777),
            max_conns: 200,
            per_ip: 4,
            max_msg_bytes: 512,
            queue_max: 64,
            director: DirectorConfig::new(),
            behind_proxy: None,
        }
    }

    /// The settings `text` holds, in RON, over the defaults.
    pub fn from_ron(text: &str) -> Result<Self, ServerError> {
        ron::from_str::<File>(text)
            .map(Self::from)
            .map_err(|error| ServerError::Config(error.to_string()))
    }

    /// The address and port to listen on; port 0 picks a free one.
    #[must_use]
    pub const fn with_listen(mut self, listen: SocketAddr) -> Self {
        self.listen = listen;
        self
    }

    /// The most sockets open at once, players and requests alike.
    #[must_use]
    pub const fn with_max_conns(mut self, conns: u32) -> Self {
        self.max_conns = conns;
        self
    }

    /// The most sockets open at once from one address.
    #[must_use]
    pub const fn with_per_ip(mut self, conns: u32) -> Self {
        self.per_ip = conns;
        self
    }

    /// The longest message a player may send, in bytes.
    #[must_use]
    pub const fn with_max_msg_bytes(mut self, bytes: u32) -> Self {
        self.max_msg_bytes = bytes;
        self
    }

    /// The most frames waiting to be written to one player.
    #[must_use]
    pub const fn with_queue_max(mut self, frames: u32) -> Self {
        self.queue_max = frames;
        self
    }

    /// The director's settings: its rooms, its time-outs, its messages a
    /// second.
    #[must_use]
    pub const fn with_director(mut self, director: DirectorConfig) -> Self {
        self.director = director;
        self
    }

    /// The proxy in front of the server, whose header names each visitor's
    /// address. Without it, behind a proxy every visitor has the proxy's
    /// one address, so [`per_ip`](Self::per_ip) 4 would let four players
    /// in all.
    #[must_use]
    pub fn with_behind_proxy(mut self, proxy: Option<Proxy>) -> Self {
        self.behind_proxy = proxy;
        self
    }

    /// The address and port to listen on.
    pub const fn listen(&self) -> SocketAddr {
        self.listen
    }

    /// The most sockets open at once: a socket past it is closed at once.
    /// At least 1.
    pub fn max_conns(&self) -> u32 {
        self.max_conns.max(1)
    }

    /// The most sockets open at once from one address: an IPv4 address,
    /// or an IPv6 address's /64, as one home or one phone has. At least 1.
    pub fn per_ip(&self) -> u32 {
        self.per_ip.max(1)
    }

    /// The longest message a player may send, in bytes: a longer one cuts
    /// it. At least 1.
    pub fn max_msg_bytes(&self) -> u32 {
        self.max_msg_bytes.max(1)
    }

    /// The most frames waiting to be written to one player: a player that
    /// stops reading is cut when one more comes, and its seat is the
    /// bot's. At least 1.
    pub fn queue_max(&self) -> u32 {
        self.queue_max.max(1)
    }

    /// The director's settings.
    pub const fn director(&self) -> DirectorConfig {
        self.director
    }

    /// The proxy in front of the server, if any.
    pub fn behind_proxy(&self) -> Option<&Proxy> {
        self.behind_proxy.as_ref()
    }
}

/// A proxy in front of the server, such as a Cloudflare Tunnel's
/// `cloudflared`: its own addresses, and the header it writes each
/// visitor's address in.
///
/// A request from one of [`from`](Self::from_addrs) counts as the address
/// its header names; a request from any other peer, or with no such
/// header, or one whose address doesn't parse, counts as the socket's
/// address, and its headers are ignored: a client writes any header it
/// likes.
///
/// ```
/// use shuyi_server::{Proxy, ProxyHeader};
///
/// let proxy = Proxy::new(ProxyHeader::XForwardedFor);
/// assert_eq!(proxy.from_addrs().len(), 2); // 127.0.0.1 and ::1
/// let proxy = proxy.with_from(vec!["10.0.0.2".parse().unwrap()]);
/// assert_eq!(proxy.from_addrs(), ["10.0.0.2".parse::<std::net::IpAddr>().unwrap()]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Proxy {
    from: Vec<IpAddr>,
    header: ProxyHeader,
}

impl Proxy {
    /// A proxy on this machine (`127.0.0.1` or `::1`, as a tunnel's
    /// `cloudflared` is) that writes `header`.
    pub fn new(header: ProxyHeader) -> Self {
        Self {
            from: local(),
            header,
        }
    }

    /// The proxy's own addresses: only a request from one of them is
    /// read for its header. RON calls them `from`.
    #[must_use]
    pub fn with_from(mut self, from: Vec<IpAddr>) -> Self {
        self.from = from;
        self
    }

    /// The proxy's own addresses.
    pub fn from_addrs(&self) -> &[IpAddr] {
        &self.from
    }

    /// The header it writes each visitor's address in.
    pub const fn header(&self) -> ProxyHeader {
        self.header
    }

    /// Whether a socket from `peer` is the proxy's.
    pub(crate) fn trusts(&self, peer: IpAddr) -> bool {
        let peer = peer.to_canonical();
        self.from.iter().any(|addr| addr.to_canonical() == peer)
    }
}

/// The header a [`Proxy`] writes each visitor's address in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[non_exhaustive]
pub enum ProxyHeader {
    /// `CF-Connecting-IP`, Cloudflare's: one address. A request with two
    /// such headers counts as the socket's address.
    CfConnectingIp,
    /// `X-Forwarded-For`: a list each proxy appends to. Only its
    /// right-most address counts, the one the proxy wrote: the ones before
    /// it are whatever the client wrote.
    XForwardedFor,
}

/// The proxy's addresses on this machine.
fn local() -> Vec<IpAddr> {
    vec![
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
    ]
}

/// The settings as RON writes them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct File {
    listen: SocketAddr,
    max_conns: u32,
    per_ip: u32,
    max_msg_bytes: u32,
    queue_max: u32,
    director: DirectorFile,
    behind_proxy: Option<ProxyFile>,
}

impl Default for File {
    fn default() -> Self {
        let config = ServerConfig::new();
        Self {
            listen: config.listen,
            max_conns: config.max_conns,
            per_ip: config.per_ip,
            max_msg_bytes: config.max_msg_bytes,
            queue_max: config.queue_max,
            director: DirectorFile::default(),
            behind_proxy: None,
        }
    }
}

impl From<File> for ServerConfig {
    fn from(file: File) -> Self {
        let director = file.director;
        Self {
            listen: file.listen,
            max_conns: file.max_conns,
            per_ip: file.per_ip,
            max_msg_bytes: file.max_msg_bytes,
            queue_max: file.queue_max,
            director: DirectorConfig::new()
                .with_rooms_max(director.rooms_max)
                .with_rooms_warm(director.rooms_warm)
                .with_idle_close_s(director.idle_close_s)
                .with_msgs_per_second(director.msgs_per_second)
                .with_hello_timeout_s(director.hello_timeout_s)
                .with_retry_after_s(director.retry_after_s),
            behind_proxy: file.behind_proxy.map(|proxy| Proxy {
                from: proxy.from,
                header: proxy.header,
            }),
        }
    }
}

/// The director's settings as RON writes them ([`DirectorConfig`]'s).
#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct DirectorFile {
    rooms_max: u16,
    rooms_warm: u16,
    idle_close_s: u16,
    msgs_per_second: u16,
    hello_timeout_s: u16,
    retry_after_s: u16,
}

impl Default for DirectorFile {
    fn default() -> Self {
        let config = DirectorConfig::new();
        Self {
            rooms_max: config.rooms_max(),
            rooms_warm: config.rooms_warm(),
            idle_close_s: config.idle_close_s(),
            msgs_per_second: config.msgs_per_second(),
            hello_timeout_s: config.hello_timeout_s(),
            retry_after_s: config.retry_after_s(),
        }
    }
}

/// A proxy as RON writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProxyFile {
    #[serde(default = "local")]
    from: Vec<IpAddr>,
    header: ProxyHeader,
}

#[cfg(test)]
mod tests;
