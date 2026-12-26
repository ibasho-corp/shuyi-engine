//! The live link on the web (ADR-0047, ADR-0190): a page can't listen, so a
//! web build with the `link` feature and debug tools dials out instead, to
//! the bridge `shuyi attach --serve` runs on the developer's machine. The
//! page's address says where, in its hash:
//! `#link=127.0.0.1:<port>&token=<token>`, as the bridge prints it.
//!
//! Over the socket ([`crate::web_socket`]) the page says hello with the
//! token ([`Page::Hello`]), then runs the link's `Server` over the bridge's
//! messages, one JSON line a message, read before the frame and answered
//! after it, as the native listener does. When its server closes the
//! client, the page says so ([`Page::Close`]) and waits for the next
//! client's hello; when the bridge says its client went
//! (`Request::Detached`), the page's server forgets it, and the page says
//! it has ([`Page::Detached`]). If the socket fails or closes, it logs why
//! and doesn't dial again: reload the page.
//!
//! Reading the hash ([`read_hash`]) is compiled on every target, so native
//! tests cover it; the rest is the web's.

#[cfg(target_arch = "wasm32")]
pub(crate) use web::start;

/// Where the page's hash says to dial, and the token to say hello with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HashLink {
    /// The bridge's address, `host:port`.
    pub(crate) address: String,
    /// The token the bridge printed.
    pub(crate) token: String,
}

impl HashLink {
    /// The URL to dial.
    pub(crate) fn url(&self) -> String {
        format!("ws://{}/", self.address)
    }
}

/// What the page's hash `hash` (`#` and all, or empty) asks of the link:
/// `None` when it has no `link=` field, else its `link=<host:port>` and
/// `token=<token>` fields, among any others, or why they are no link.
pub(crate) fn read_hash(hash: &str) -> Option<Result<HashLink, String>> {
    let mut address = None;
    let mut token = None;
    for field in hash.strip_prefix('#').unwrap_or(hash).split('&') {
        let (name, value) = field.split_once('=').unwrap_or((field, ""));
        let slot = match name {
            "link" => &mut address,
            "token" => &mut token,
            _ => continue,
        };
        if slot.replace(value).is_some() {
            return Some(Err(format!("has `{name}=` twice")));
        }
    }
    let address = address?;
    Some(check(address, token))
}

/// The link at `address` with `token`, if both are well formed.
fn check(address: &str, token: Option<&str>) -> Result<HashLink, String> {
    let (host, port) = address
        .rsplit_once(':')
        .ok_or_else(|| format!("has `link={address}`, which is no host:port"))?;
    let host_ok = match host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        Some(ip6) => !ip6.is_empty() && ip6.chars().all(|c| c.is_ascii_hexdigit() || c == ':'),
        None => {
            !host.is_empty()
                && host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        }
    };
    let port_ok = port.parse::<u16>().is_ok_and(|port| port > 0);
    if !host_ok || !port_ok {
        return Err(format!("has `link={address}`, which is no host:port"));
    }
    match token {
        Some(token) if !token.is_empty() && token.chars().all(|c| c.is_ascii_graphic()) => {
            Ok(HashLink {
                address: address.to_owned(),
                token: token.to_owned(),
            })
        }
        Some(_) => Err("has a `token=` that is empty or not printable ASCII".to_owned()),
        None => Err("has `link=` but no `token=`".to_owned()),
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use shuyi_platform::App;
    use shuyi_platform::link::{Handled, Page, Server, VERSION};
    use shuyi_ui::perf::HeapSnapshot;
    use shuyi_ui::{GameData, RawInputEvent};

    use super::read_hash;
    use crate::LinkEnd;
    use crate::web_socket::{self, State, WebSocket};

    /// The page's end of the link: its socket to the bridge, and the
    /// server of the client attached through it.
    #[derive(Debug)]
    pub(crate) struct PageLink {
        socket: WebSocket,
        url: String,
        token: String,
        game: String,
        server: Server,
        said_hello: bool,
    }

    /// The link the page's hash asks for, if the build may open it, for
    /// the game titled `game`: it says where it dials, or why it doesn't.
    pub(crate) fn start(game: &str) -> Option<PageLink> {
        let link = match read_hash(&web_socket::page_hash())? {
            Ok(link) => link,
            Err(e) => {
                log::warn!(target: "platform", "shuyi link: the page's address {e}, so it opens no link");
                return None;
            }
        };
        if !shuyi_ui::DEBUG_TOOLS {
            log::warn!(target: "platform", "shuyi link: the page's address asks for the link, but this build has no \
                 debug tools (a release build without the `debug-tools` feature), so it opens none");
            return None;
        }
        let url = link.url();
        let Some(socket) = WebSocket::open(&url) else {
            log::warn!(target: "platform", "shuyi link: the browser refused {url}, so it opens no link");
            return None;
        };
        log::info!(target: "platform", "shuyi link: dialling {url}");
        Some(PageLink {
            socket,
            url,
            server: Server::new(link.token.clone(), game.to_owned()),
            token: link.token,
            game: game.to_owned(),
            said_hello: false,
        })
    }

    impl PageLink {
        fn send(&self, line: &str) {
            // A socket that closed meanwhile shows at the next frame.
            let _ = self.socket.send(line);
        }
    }

    impl LinkEnd for PageLink {
        fn before_frame<G: GameData>(
            &mut self,
            app: &App<G>,
            input: &mut Vec<RawInputEvent>,
        ) -> bool {
            match self.socket.state() {
                State::Connecting => return true,
                State::Closed => {
                    log::warn!(target: "platform", "shuyi link: the link to {} failed or closed; reload the page to dial \
                         again",
                        self.url
                    );
                    return false;
                }
                State::Open => {}
            }
            if !self.said_hello {
                let hello = Page::Hello {
                    token: self.token.clone(),
                    link: VERSION,
                    game: self.game.clone(),
                };
                self.send(&hello.to_line());
                self.said_hello = true;
                log::info!(target: "platform", "shuyi link: open to {}", self.url);
            }
            while let Some(line) = self.socket.recv() {
                match self.server.handle(&line, app) {
                    Handled::Answer(answer) => self.send(&answer),
                    Handled::Close(last) => {
                        if let Some(last) = last {
                            self.send(&last);
                        }
                        self.send(&Page::Close.to_line());
                        self.server = Server::new(self.token.clone(), self.game.clone());
                    }
                    Handled::Detached => self.send(&Page::Detached.to_line()),
                    _ => {}
                }
            }
            self.server.input(app, input);
            true
        }

        fn after_frame<G: GameData>(&mut self, app: &App<G>) {
            for line in self.server.after_frame(app) {
                self.send(&line);
            }
        }

        fn wants_screenshot(&self) -> bool {
            self.server.wants_screenshot()
        }

        fn screenshot(&mut self, png: &[u8], width: u32, height: u32) {
            let line = self.server.screenshot(png, width, height);
            self.send(&line);
        }

        fn no_screenshot(&mut self, error: String) {
            let _ = self.server.screenshot(&[], 0, 0);
            let answer = shuyi_platform::link::Answer::Error { error };
            self.send(&answer.to_line());
        }

        fn wants_snapshot(&self) -> bool {
            self.server.wants_snapshot()
        }

        fn snapshot<G: GameData>(&mut self, app: &App<G>, snapshot: Option<HeapSnapshot>) {
            let line = self.server.snapshot(app, snapshot);
            self.send(&line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "0123456789abcdef0123456789abcdef";

    fn link(address: &str) -> HashLink {
        HashLink {
            address: address.to_owned(),
            token: TOKEN.to_owned(),
        }
    }

    #[test]
    fn the_hash_names_the_bridge_and_its_token_among_other_fields() {
        let hash = format!("#link=127.0.0.1:7878&token={TOKEN}");
        assert_eq!(read_hash(&hash), Some(Ok(link("127.0.0.1:7878"))));
        assert_eq!(link("127.0.0.1:7878").url(), "ws://127.0.0.1:7878/");
        // Either order, other fields around them, no `#`.
        let hash = format!("level=2&token={TOKEN}&debug&link=localhost:9&x=y");
        assert_eq!(read_hash(&hash), Some(Ok(link("localhost:9"))));
        let hash = format!("#link=[::1]:7878&token={TOKEN}");
        assert_eq!(read_hash(&hash), Some(Ok(link("[::1]:7878"))));
    }

    #[test]
    fn a_hash_without_link_opens_nothing_and_says_nothing() {
        for hash in ["", "#", "#level=2", &format!("#token={TOKEN}"), "#linked=1"] {
            assert_eq!(read_hash(hash), None, "{hash}");
        }
    }

    #[test]
    fn a_bad_link_or_token_is_named() {
        for (hash, says) in [
            ("#link=127.0.0.1:7878".to_owned(), "no `token=`"),
            ("#link=127.0.0.1:7878&token=".to_owned(), "empty"),
            ("#link=127.0.0.1:7878&token=a%20b".to_owned(), ""),
            ("#link=127.0.0.1:7878&token=a b".to_owned(), "printable"),
            (format!("#link=127.0.0.1&token={TOKEN}"), "no host:port"),
            (format!("#link=127.0.0.1:0&token={TOKEN}"), "no host:port"),
            (
                format!("#link=127.0.0.1:70000&token={TOKEN}"),
                "no host:port",
            ),
            (format!("#link=:7878&token={TOKEN}"), "no host:port"),
            (
                format!("#link=evil.com/x:7878&token={TOKEN}"),
                "no host:port",
            ),
            (format!("#link=&token={TOKEN}"), "no host:port"),
            (format!("#link&token={TOKEN}"), "no host:port"),
            (format!("#link=a:1&link=b:2&token={TOKEN}"), "`link=` twice"),
            (format!("#link=a:1&token={TOKEN}&token=x"), "`token=` twice"),
        ] {
            match read_hash(&hash) {
                // `%20` is three printable characters: a token the bridge
                // then refuses, not a bad hash.
                Some(Ok(_)) if says.is_empty() => {}
                Some(Err(e)) if !says.is_empty() => assert!(e.contains(says), "{hash}: {e}"),
                other => panic!("{hash}: {other:?}"),
            }
        }
    }
}
