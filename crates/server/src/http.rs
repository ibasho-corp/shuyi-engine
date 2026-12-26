//! A request's head: read, routed, and answered. Everything here but
//! [`read_head`] is a pure function of bytes.

use std::net::{IpAddr, SocketAddr};

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio_tungstenite::tungstenite::handshake::derive_accept_key;

use crate::config::{Proxy, ProxyHeader};

/// The longest head read, in bytes.
pub(crate) const HEAD_MAX: usize = 4096;

/// The most header lines a head may have.
const HEADERS_MAX: usize = 32;

/// A request's head: its method, its path, and its headers, each name in
/// lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Head {
    pub(crate) method: String,
    pub(crate) path: String,
    pub(crate) headers: Vec<(String, String)>,
}

impl Head {
    /// The values of the headers named `name`, in lowercase, in order.
    fn values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.headers
            .iter()
            .filter(move |(n, _)| n == name)
            .map(|(_, value)| value.as_str())
    }

    /// The first header named `name`.
    fn value<'a>(&'a self, name: &'a str) -> Option<&'a str> {
        self.values(name).next()
    }
}

/// The status of a head that can't be served.
pub(crate) const BAD_REQUEST: &str = "400 Bad Request";
/// The status of a head past [`HEAD_MAX`] or [`HEADERS_MAX`].
pub(crate) const TOO_LARGE: &str = "431 Request Header Fields Too Large";

/// The head at the start of `buf` and its length, `None` while it isn't
/// whole, or the status of a head that can't be.
pub(crate) fn parse(buf: &[u8]) -> Result<Option<(Head, usize)>, &'static str> {
    let mut headers = [httparse::EMPTY_HEADER; HEADERS_MAX];
    let mut request = httparse::Request::new(&mut headers);
    match request.parse(buf) {
        Ok(httparse::Status::Complete(len)) => {
            let head = Head {
                method: request.method.unwrap_or_default().to_owned(),
                path: request.path.unwrap_or_default().to_owned(),
                headers: request
                    .headers
                    .iter()
                    .map(|h| {
                        let value = String::from_utf8_lossy(h.value).into_owned();
                        (h.name.to_ascii_lowercase(), value)
                    })
                    .collect(),
            };
            Ok(Some((head, len)))
        }
        Ok(httparse::Status::Partial) if buf.len() >= HEAD_MAX => Err(TOO_LARGE),
        Ok(httparse::Status::Partial) => Ok(None),
        Err(httparse::Error::TooManyHeaders) => Err(TOO_LARGE),
        Err(_) => Err(BAD_REQUEST),
    }
}

/// Reads a head from `stream`: the head, and the bytes read past it. The
/// caller bounds the time it takes.
pub(crate) async fn read_head<S: AsyncRead + Unpin>(
    stream: &mut S,
) -> Result<(Head, Vec<u8>), &'static str> {
    let mut buf = vec![0; HEAD_MAX];
    let mut filled = 0;
    loop {
        let read = stream
            .read(&mut buf[filled..])
            .await
            .map_err(|_| BAD_REQUEST)?;
        if read == 0 {
            return Err(BAD_REQUEST);
        }
        filled += read;
        if let Some((head, len)) = parse(&buf[..filled])? {
            return Ok((head, buf[len..filled].to_vec()));
        }
    }
}

/// Where a request goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Route {
    /// A player: the WebSocket upgrade, with the client's key.
    Play { key: String },
    /// `/healthz`.
    Health,
    /// `/stats`.
    Stats,
    /// `/play` without a WebSocket upgrade.
    NoUpgrade,
    /// Anything else.
    NotFound,
}

/// Where `head` goes: only `GET` of a known path is served.
pub(crate) fn route(head: &Head) -> Route {
    let path = head.path.split('?').next().unwrap_or_default();
    if head.method != "GET" {
        return Route::NotFound;
    }
    match path {
        "/play" => upgrade(head).map_or(Route::NoUpgrade, |key| Route::Play { key }),
        "/healthz" => Route::Health,
        "/stats" => Route::Stats,
        _ => Route::NotFound,
    }
}

/// The client's key when `head` asks for a WebSocket of version 13.
fn upgrade(head: &Head) -> Option<String> {
    let upgrade = head.values("upgrade").any(|v| has_token(v, "websocket"));
    let connection = head.values("connection").any(|v| has_token(v, "upgrade"));
    let version = head.value("sec-websocket-version").map(str::trim) == Some("13");
    let key = head.value("sec-websocket-key").map(str::trim)?;
    (upgrade && connection && version && key_of_16_bytes(key)).then(|| key.to_owned())
}

/// Whether `key` is base64 for 16 bytes, as RFC 6455 asks of a client's
/// key: 22 characters of the alphabet, then `==`.
fn key_of_16_bytes(key: &str) -> bool {
    let bytes = key.as_bytes();
    bytes.len() == 24
        && bytes[22..] == *b"=="
        && bytes[..22]
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'+' || *b == b'/')
}

/// Whether a comma-separated header value holds `token`, case aside.
fn has_token(value: &str, token: &str) -> bool {
    value
        .split(',')
        .any(|t| t.trim().eq_ignore_ascii_case(token))
}

/// The address a request from `peer` counts as for the limit per address:
/// the address `proxy`'s header names when `peer` is the proxy's, else
/// `peer`'s own.
pub(crate) fn counted(peer: IpAddr, head: &Head, proxy: Option<&Proxy>) -> IpAddr {
    let peer = peer.to_canonical();
    let Some(proxy) = proxy.filter(|proxy| proxy.trusts(peer)) else {
        return peer;
    };
    let named = match proxy.header() {
        ProxyHeader::CfConnectingIp => {
            let mut values = head.values("cf-connecting-ip");
            match (values.next(), values.next()) {
                (Some(value), None) => address(value),
                _ => None,
            }
        }
        ProxyHeader::XForwardedFor => head
            .values("x-forwarded-for")
            .last()
            .and_then(|list| list.rsplit(',').next())
            .and_then(address),
    };
    named.map_or(peer, |addr| addr.to_canonical())
}

/// An address as a header writes it, with or without a port.
fn address(text: &str) -> Option<IpAddr> {
    let text = text.trim();
    text.parse::<IpAddr>()
        .ok()
        .or_else(|| text.parse::<SocketAddr>().ok().map(|addr| addr.ip()))
}

/// A whole answer that closes the connection.
pub(crate) fn response(status: &str, content_type: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

/// A plain-text answer.
pub(crate) fn text(status: &str, body: &str) -> Vec<u8> {
    response(status, "text/plain; charset=utf-8", body)
}

/// The answer to a WebSocket upgrade with the client's `key`.
pub(crate) fn switching(key: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Accept: {}\r\n\r\n",
        derive_accept_key(key.as_bytes())
    )
    .into_bytes()
}

#[cfg(test)]
mod tests;
