use shuyi_core::ContentHash;

use super::*;

/// A server's shared state, with the sender of its stop.
fn shared() -> (Shared, watch::Sender<bool>) {
    let (inbound, _) = mpsc::channel(1);
    let (stop, stopping) = watch::channel(false);
    let (_, snapshot) = watch::channel(Snapshot::default());
    let made = Made::new("dots", ContentHash(0));
    let shared = Shared::new(ServerConfig::new(), made, inbound, stopping, snapshot);
    (shared, stop)
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn healthz_says_shutting_down_while_the_server_stops() {
    let (shared, stop) = shared();
    let ok = text(shared.health());
    assert!(ok.starts_with("HTTP/1.1 200 OK\r\n"), "{ok}");
    assert!(ok.ends_with("\r\n\r\nok"), "{ok}");
    stop.send_replace(true);
    assert!(shared.stopping());
    let stopping = text(shared.health());
    assert!(stopping.starts_with("HTTP/1.1 503 "), "{stopping}");
    assert!(stopping.ends_with("\r\n\r\nshutting-down"), "{stopping}");
}

#[test]
fn a_link_is_counted_while_its_guard_lives() {
    let (shared, _stop) = shared();
    let first = shared.playing();
    let second = shared.playing();
    assert_eq!(shared.playing.load(Ordering::Relaxed), 2);
    drop(first);
    assert_eq!(shared.playing.load(Ordering::Relaxed), 1);
    drop(second);
    assert_eq!(shared.playing.load(Ordering::Relaxed), 0);
}

#[test]
fn a_players_messages_are_capped_at_max_msg_bytes() {
    let (shared, _stop) = shared();
    assert_eq!(shared.ws_config.max_message_size, Some(512));
    assert_eq!(shared.ws_config.max_frame_size, Some(512));
    assert_eq!(shared.ws_config.read_buffer_size, READ_BUFFER);
}
