use super::*;

const A: PeerId = PeerId(1);
const B: PeerId = PeerId(2);

fn all(counts: Counts) -> [u64; 6] {
    [
        counts.bytes_out(),
        counts.bytes_in(),
        counts.messages_out(),
        counts.messages_in(),
        counts.dropped(),
        counts.duplicated(),
    ]
}

#[test]
fn stats_start_at_nothing() {
    let stats = NetStats::new();
    assert_eq!(stats, NetStats::default());
    assert_eq!(all(stats.total()), [0; 6]);
    assert_eq!(stats.peers().count(), 0);
    assert_eq!(stats.peer(A), None);
    assert_eq!(PeerStats::new(), PeerStats::default());
    assert_eq!(Counts::new(), Counts::default());
}

#[test]
fn each_record_adds_to_its_peer_and_channel_alone_and_to_the_totals() {
    let mut stats = NetStats::new();
    stats.record_sent(A, Channel::Reliable, 3);
    stats.record_sent(A, Channel::Unreliable, 4);
    stats.record_received(B, Channel::Reliable, 5);
    stats.record_received(B, Channel::Reliable, 6);
    stats.record_dropped(A, Channel::Unreliable);
    stats.record_dropped(B, Channel::Unreliable);
    stats.record_duplicated(B, Channel::Reliable);

    let a = stats.peer(A).copied().expect("a");
    let b = stats.peer(B).copied().expect("b");
    assert_eq!(all(a.channel(Channel::Reliable)), [3, 0, 1, 0, 0, 0]);
    assert_eq!(all(a.channel(Channel::Unreliable)), [4, 0, 1, 0, 1, 0]);
    assert_eq!(all(b.channel(Channel::Reliable)), [0, 11, 0, 2, 0, 1]);
    assert_eq!(all(b.channel(Channel::Unreliable)), [0, 0, 0, 0, 1, 0]);
    assert_eq!(all(a.total()), [7, 0, 2, 0, 1, 0]);
    assert_eq!(all(stats.total()), [7, 11, 2, 2, 2, 1]);
    assert_eq!(stats.total(), a.total().plus(b.total()));
    assert_eq!(
        [
            stats.bytes_out(),
            stats.bytes_in(),
            stats.messages_out(),
            stats.messages_in(),
            stats.dropped(),
            stats.duplicated(),
        ],
        all(stats.total())
    );
    assert_eq!((a.round_trip(), b.round_trip()), (None, None));
}

#[test]
fn a_round_trip_keeps_the_last_and_counts_nothing() {
    let mut stats = NetStats::new();
    stats.record_round_trip(A, RoundTrip::Millis(40));
    stats.record_round_trip(A, RoundTrip::Millis(35));
    let a = stats.peer(A).expect("a");
    assert_eq!(a.round_trip(), Some(RoundTrip::Millis(35)));
    assert_eq!(all(a.total()), [0; 6]);
    assert_eq!(all(stats.total()), [0; 6]);
    assert_eq!(RoundTrip::Steps(1).to_string(), "1 steps");
}

#[test]
fn counts_add_without_overflowing() {
    let big = Counts {
        bytes_out: u64::MAX,
        messages_out: 1,
        ..Counts::new()
    };
    let sum = big.plus(big);
    assert_eq!(sum.bytes_out(), u64::MAX);
    assert_eq!(sum.messages_out(), 2);
}

#[test]
fn rates_wait_a_whole_second_then_read_that_window() {
    let mut stats = NetStats::new();
    let mut rates = NetRates::new();
    rates.sample(1_000, &stats);
    stats.record_sent(A, Channel::Reliable, 500);
    stats.record_received(A, Channel::Unreliable, 250);
    rates.sample(1_999, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable), Rate::default());
    rates.sample(2_000, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable).bytes_out(), 500);
    assert_eq!(rates.rate(A, Channel::Unreliable).bytes_in(), 250);
    assert_eq!(rates.rate(A, Channel::Unreliable).bytes_out(), 0);
    assert_eq!(rates.rate(B, Channel::Reliable), Rate::default());

    // A quiet second reads 0; a peer new in the window counts from 0.
    stats.record_sent(B, Channel::Unreliable, 30);
    rates.sample(4_000, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable).bytes_out(), 0);
    assert_eq!(rates.rate(B, Channel::Unreliable).bytes_out(), 15);
}

#[test]
fn a_clock_that_goes_back_begins_a_window_and_keeps_the_rates() {
    let mut stats = NetStats::new();
    let mut rates = NetRates::new();
    rates.sample(5_000, &stats);
    stats.record_sent(A, Channel::Reliable, 100);
    rates.sample(6_000, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable).bytes_out(), 100);
    stats.record_sent(A, Channel::Reliable, 900);
    rates.sample(10, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable).bytes_out(), 100);
    stats.record_sent(A, Channel::Reliable, 200);
    rates.sample(1_010, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable).bytes_out(), 200);
}

#[test]
fn a_clock_behind_the_last_sample_but_past_the_window_start_begins_a_window() {
    let mut stats = NetStats::new();
    let mut rates = NetRates::new();
    rates.sample(1_000, &stats);
    stats.record_sent(A, Channel::Reliable, 90);
    rates.sample(1_900, &stats);
    stats.record_sent(A, Channel::Reliable, 10);
    rates.sample(1_500, &stats);
    stats.record_sent(A, Channel::Reliable, 100);
    rates.sample(2_500, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable).bytes_out(), 100);
}

#[test]
fn a_forgotten_peer_leaves_its_traffic_in_the_totals() {
    let mut stats = NetStats::new();
    stats.record_sent(A, Channel::Reliable, 5);
    stats.record_round_trip(A, RoundTrip::Millis(9));
    stats.forget(A);
    stats.forget(B);
    assert_eq!(stats.peer(A), None);
    assert_eq!(stats.bytes_out(), 5);
}

#[test]
fn two_samples_at_the_same_time_keep_the_window() {
    let mut stats = NetStats::new();
    let mut rates = NetRates::new();
    rates.sample(1_000, &stats);
    stats.record_sent(A, Channel::Reliable, 50);
    rates.sample(1_500, &stats);
    stats.record_sent(A, Channel::Reliable, 50);
    // The same frame's clock twice: no clock gone back.
    rates.sample(1_500, &stats);
    rates.sample(2_000, &stats);
    assert_eq!(rates.rate(A, Channel::Reliable).bytes_out(), 100);
}
