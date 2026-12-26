use std::net::IpAddr;

use shuyi_net::director::DirectorConfig;

use super::*;

#[test]
fn an_empty_file_is_the_defaults() {
    let config = ServerConfig::from_ron("()").expect("reads");
    assert_eq!(config, ServerConfig::new());
    assert_eq!(
        config.listen(),
        "127.0.0.1:7777".parse().expect("an address")
    );
    assert_eq!(
        (
            config.max_conns(),
            config.per_ip(),
            config.max_msg_bytes(),
            config.queue_max()
        ),
        (200, 4, 512, 64)
    );
    assert_eq!(config.director(), DirectorConfig::new());
    assert_eq!(config.director().rooms_max(), 10);
    assert_eq!(config.director().rooms_warm(), 1);
    assert_eq!(config.behind_proxy(), None);
}

#[test]
fn every_field_reads() {
    let config = ServerConfig::from_ron(
        r#"(
            listen: "[::]:443",
            max_conns: 50,
            per_ip: 2,
            max_msg_bytes: 256,
            queue_max: 32,
            director: (
                rooms_max: 4,
                rooms_warm: 2,
                idle_close_s: 30,
                msgs_per_second: 20,
                hello_timeout_s: 3,
                retry_after_s: 7,
            ),
            behind_proxy: Some((from: ["10.0.0.2", "::1"], header: XForwardedFor)),
        )"#,
    )
    .expect("reads");
    let director = DirectorConfig::new()
        .with_rooms_max(4)
        .with_rooms_warm(2)
        .with_idle_close_s(30)
        .with_msgs_per_second(20)
        .with_hello_timeout_s(3)
        .with_retry_after_s(7);
    let from: Vec<IpAddr> = vec!["10.0.0.2".parse().expect("v4"), "::1".parse().expect("v6")];
    let expected = ServerConfig::new()
        .with_listen("[::]:443".parse().expect("an address"))
        .with_max_conns(50)
        .with_per_ip(2)
        .with_max_msg_bytes(256)
        .with_queue_max(32)
        .with_director(director)
        .with_behind_proxy(Some(Proxy::new(ProxyHeader::XForwardedFor).with_from(from)));
    assert_eq!(config, expected);
}

#[test]
fn a_proxy_without_from_is_on_this_machine() {
    let config =
        ServerConfig::from_ron("(behind_proxy: Some((header: CfConnectingIp)))").expect("reads");
    let proxy = config.behind_proxy().expect("set");
    assert_eq!(proxy, &Proxy::new(ProxyHeader::CfConnectingIp));
    let local: [IpAddr; 2] = ["127.0.0.1".parse().expect("v4"), "::1".parse().expect("v6")];
    assert_eq!(proxy.from_addrs(), local);
    assert!(proxy.trusts("127.0.0.1".parse().expect("v4")));
    assert!(proxy.trusts("::1".parse().expect("v6")));
    // The IPv6 form of an IPv4 address is that address.
    assert!(proxy.trusts("::ffff:127.0.0.1".parse().expect("mapped")));
    assert!(!proxy.trusts("10.0.0.1".parse().expect("v4")));
}

#[test]
fn an_unknown_field_is_refused() {
    for text in [
        "(rooms: 3)",
        "(director: (rooms: 3))",
        "(behind_proxy: Some((header: CfConnectingIp, trust: true)))",
    ] {
        let error = ServerConfig::from_ron(text).expect_err(text);
        assert!(
            matches!(&error, ServerError::Config(message) if message.contains("rooms") || message.contains("trust")),
            "{text}: {error}"
        );
    }
}

#[test]
fn a_bad_value_is_refused() {
    for text in [
        r#"(listen: "nowhere")"#,
        "(per_ip: -1)",
        "(behind_proxy: Some((header: Forwarded)))",
        r#"(behind_proxy: Some((from: ["a"], header: XForwardedFor)))"#,
        "(behind_proxy: Some(()))",
    ] {
        assert!(ServerConfig::from_ron(text).is_err(), "{text}");
    }
}

#[test]
fn a_zero_limit_counts_as_one() {
    let config = ServerConfig::new()
        .with_max_conns(0)
        .with_per_ip(0)
        .with_max_msg_bytes(0)
        .with_queue_max(0);
    assert_eq!(
        (
            config.max_conns(),
            config.per_ip(),
            config.max_msg_bytes(),
            config.queue_max()
        ),
        (1, 1, 1, 1)
    );
}
