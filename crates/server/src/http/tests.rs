use std::fmt::Write as _;
use std::net::IpAddr;

use super::*;
use crate::config::{Proxy, ProxyHeader};

/// The head of a `GET` of `path` with `headers`.
fn get(path: &str, headers: &[(&str, &str)]) -> Head {
    let mut text = format!("GET {path} HTTP/1.1\r\nHost: example\r\n");
    for (name, value) in headers {
        let _ = write!(text, "{name}: {value}\r\n");
    }
    text.push_str("\r\n");
    let (head, len) = parse(text.as_bytes()).expect("parses").expect("whole");
    assert_eq!(len, text.len());
    head
}

const UPGRADE: [(&str, &str); 4] = [
    ("Upgrade", "websocket"),
    ("Connection", "keep-alive, Upgrade"),
    ("Sec-WebSocket-Version", "13"),
    ("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ=="),
];

fn ip(text: &str) -> IpAddr {
    text.parse().expect("an address")
}

#[test]
fn the_router_sends_each_path_its_way() {
    assert_eq!(
        route(&get("/play", &UPGRADE)),
        Route::Play {
            key: "dGhlIHNhbXBsZSBub25jZQ==".to_owned()
        }
    );
    assert_eq!(route(&get("/healthz", &[])), Route::Health);
    assert_eq!(route(&get("/healthz?probe=1", &[])), Route::Health);
    assert_eq!(route(&get("/stats", &[])), Route::Stats);
    assert_eq!(route(&get("/", &[])), Route::NotFound);
    assert_eq!(route(&get("/play/", &UPGRADE)), Route::NotFound);
    assert_eq!(route(&get("/play", &[])), Route::NoUpgrade);
    let mut post = get("/healthz", &[]);
    post.method = "POST".to_owned();
    assert_eq!(route(&post), Route::NotFound);
}

#[test]
fn an_upgrade_needs_every_header() {
    for left_out in 0..UPGRADE.len() {
        let headers: Vec<_> = UPGRADE
            .iter()
            .enumerate()
            .filter(|(n, _)| *n != left_out)
            .map(|(_, h)| *h)
            .collect();
        assert_eq!(
            route(&get("/play", &headers)),
            Route::NoUpgrade,
            "{left_out}"
        );
    }
    let mut old = UPGRADE;
    old[2].1 = "8";
    assert_eq!(route(&get("/play", &old)), Route::NoUpgrade);
    // Another protocol, or a connection kept alive without an upgrade.
    let mut other = UPGRADE;
    other[0].1 = "h2c";
    assert_eq!(route(&get("/play", &other)), Route::NoUpgrade);
    let mut kept = UPGRADE;
    kept[1].1 = "keep-alive, upgraded";
    assert_eq!(route(&get("/play", &kept)), Route::NoUpgrade);
    // Header names and tokens are read without case.
    let shouted = [
        ("UPGRADE", "WebSocket"),
        ("CONNECTION", "UPGRADE"),
        ("SEC-WEBSOCKET-VERSION", "13"),
        ("SEC-WEBSOCKET-KEY", "AAECAwQFBgcICQoLDA0ODw=="),
    ];
    assert_eq!(
        route(&get("/play", &shouted)),
        Route::Play {
            key: "AAECAwQFBgcICQoLDA0ODw==".to_owned()
        }
    );
}

#[test]
fn a_key_is_base64_for_16_bytes() {
    let with_key = |key: &str| {
        let mut headers = UPGRADE;
        headers[3].1 = key;
        route(&get("/play", &headers))
    };
    // Bytes 0 to 15, and a key of every other character the alphabet has.
    for key in ["AAECAwQFBgcICQoLDA0ODw==", "+/+/zz99AAaaBBbbCCcc+w=="] {
        assert_eq!(
            with_key(key),
            Route::Play {
                key: key.to_owned()
            },
            "{key}"
        );
    }
    for key in [
        // Three bytes, seventeen, and fifteen.
        "a2V5",
        "AAECAwQFBgcICQoLDA0ODxA=",
        "AAECAwQFBgcICQoLDA0O",
        // Twenty-four characters, but not base64 for 16 bytes.
        "AAECAwQFBgcICQoLDA0ODwAA",
        "AAECAwQFBgcICQoLDA0OD===",
        "AAECAwQFBgcICQoLDA0OD!==",
        "AAECAwQFBgcICQoLDA0O w==",
    ] {
        assert_eq!(with_key(key), Route::NoUpgrade, "{key}");
    }
}

#[test]
fn a_head_parses_once_whole() {
    let text = b"GET /stats HTTP/1.1\r\nHost: example\r\n\r\nafter";
    assert_eq!(parse(&text[..20]), Ok(None));
    let (head, len) = parse(text).expect("parses").expect("whole");
    assert_eq!(&text[len..], b"after");
    assert_eq!(head.method, "GET");
    assert_eq!(head.headers, [("host".to_owned(), "example".to_owned())]);
    assert_eq!(parse(b"\x00\x01 nonsense\r\n\r\n"), Err(BAD_REQUEST));
}

#[test]
fn a_head_too_long_is_refused() {
    let mut long = b"GET /stats HTTP/1.1\r\nX-Pad: ".to_vec();
    long.resize(HEAD_MAX, b'a');
    assert_eq!(parse(&long), Err(TOO_LARGE));
    let mut many = "GET /stats HTTP/1.1\r\n".to_owned();
    for n in 0..=HEADERS_MAX {
        let _ = write!(many, "X-{n}: 1\r\n");
    }
    many.push_str("\r\n");
    assert_eq!(parse(many.as_bytes()), Err(TOO_LARGE));
}

#[test]
fn without_a_proxy_the_socket_counts() {
    let forged = get(
        "/play",
        &[
            ("X-Forwarded-For", "203.0.113.7"),
            ("CF-Connecting-IP", "203.0.113.8"),
        ],
    );
    assert_eq!(
        counted(ip("198.51.100.1"), &forged, None),
        ip("198.51.100.1")
    );
    // A proxy elsewhere: the socket's headers are anyone's.
    let elsewhere = Proxy::new(ProxyHeader::XForwardedFor).with_from(vec![ip("10.0.0.1")]);
    assert_eq!(
        counted(ip("127.0.0.1"), &forged, Some(&elsewhere)),
        ip("127.0.0.1")
    );
    let cloudflare = Proxy::new(ProxyHeader::CfConnectingIp).with_from(vec![ip("10.0.0.1")]);
    assert_eq!(
        counted(ip("198.51.100.1"), &forged, Some(&cloudflare)),
        ip("198.51.100.1")
    );
}

#[test]
fn x_forwarded_for_counts_its_right_most_address() {
    let proxy = Proxy::new(ProxyHeader::XForwardedFor);
    let peer = ip("127.0.0.1");
    let cases = [
        // The client wrote the ones on the left; the proxy appended the last.
        (vec!["1.2.3.4, 5.6.7.8, 203.0.113.7"], "203.0.113.7"),
        (vec!["203.0.113.7"], "203.0.113.7"),
        (vec!["  203.0.113.7  "], "203.0.113.7"),
        // Several headers make one list, in order.
        (vec!["1.2.3.4", "9.9.9.9, 203.0.113.9"], "203.0.113.9"),
        // A port, and IPv6 with and without one.
        (vec!["203.0.113.7:5000"], "203.0.113.7"),
        (vec!["2001:db8::7"], "2001:db8::7"),
        (vec!["[2001:db8::7]:443"], "2001:db8::7"),
        (vec!["::ffff:203.0.113.7"], "203.0.113.7"),
        // What doesn't parse counts as the socket.
        (vec!["1.2.3.4, unknown"], "127.0.0.1"),
        (vec!["1.2.3.4,"], "127.0.0.1"),
        (vec![""], "127.0.0.1"),
        (vec![], "127.0.0.1"),
    ];
    for (values, expected) in cases {
        let headers: Vec<_> = values.iter().map(|v| ("X-Forwarded-For", *v)).collect();
        assert_eq!(
            counted(peer, &get("/play", &headers), Some(&proxy)),
            ip(expected),
            "{values:?}"
        );
    }
    // The other header is not read.
    let other = get("/play", &[("CF-Connecting-IP", "203.0.113.7")]);
    assert_eq!(counted(peer, &other, Some(&proxy)), peer);
}

#[test]
fn cf_connecting_ip_counts_its_one_address() {
    let proxy = Proxy::new(ProxyHeader::CfConnectingIp);
    let peer = ip("::1");
    let one = get("/play", &[("CF-Connecting-IP", "203.0.113.7")]);
    assert_eq!(counted(peer, &one, Some(&proxy)), ip("203.0.113.7"));
    let v6 = get("/play", &[("cf-connecting-ip", "2001:db8::1")]);
    assert_eq!(counted(peer, &v6, Some(&proxy)), ip("2001:db8::1"));
    for headers in [
        vec![
            ("CF-Connecting-IP", "203.0.113.7"),
            ("CF-Connecting-IP", "203.0.113.8"),
        ],
        vec![("CF-Connecting-IP", "203.0.113.7, 203.0.113.8")],
        vec![("CF-Connecting-IP", "nobody")],
        vec![("X-Forwarded-For", "203.0.113.7")],
        vec![],
    ] {
        assert_eq!(
            counted(peer, &get("/play", &headers), Some(&proxy)),
            peer,
            "{headers:?}"
        );
    }
    // The proxy's IPv4 address in IPv6's form is still the proxy.
    let mapped = ip("::ffff:127.0.0.1");
    assert_eq!(counted(mapped, &one, Some(&proxy)), ip("203.0.113.7"));
}

#[test]
fn the_answers_are_whole() {
    let text = String::from_utf8(super::text("200 OK", "ok")).expect("UTF-8");
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n"), "{text}");
    assert!(text.contains("Content-Length: 2\r\n"), "{text}");
    assert!(text.contains("Connection: close\r\n"), "{text}");
    assert!(text.ends_with("\r\n\r\nok"), "{text}");
    // RFC 6455's own example.
    let switching = String::from_utf8(switching("dGhlIHNhbXBsZSBub25jZQ==")).expect("UTF-8");
    assert!(switching.starts_with("HTTP/1.1 101 Switching Protocols\r\n"));
    assert!(switching.contains("Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n"));
    assert!(switching.ends_with("\r\n\r\n"));
}
