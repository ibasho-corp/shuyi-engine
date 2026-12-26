use super::*;
use crate::stats::{Counts, PeerStats};

/// A network with two endpoints linked and told so.
fn linked() -> (MemoryNetwork, MemoryEndpoint, MemoryEndpoint) {
    let mut net = MemoryNetwork::new();
    let mut a = net.endpoint();
    let mut b = net.endpoint();
    net.connect(a.id(), b.id());
    net.step();
    a.poll();
    b.poll();
    (net, a, b)
}

#[test]
fn endpoints_are_numbered_from_zero() {
    let mut net = MemoryNetwork::new();
    let ids: Vec<PeerId> = (0..3).map(|_| net.endpoint().id()).collect();
    assert_eq!(ids, [PeerId(0), PeerId(1), PeerId(2)]);
}

#[test]
fn connect_gives_each_end_connected_at_the_next_step() {
    let mut net = MemoryNetwork::new();
    let mut a = net.endpoint();
    let mut b = net.endpoint();
    net.connect(a.id(), b.id());
    assert_eq!(a.poll(), []);
    net.step();
    assert_eq!(a.poll(), [NetEvent::Connected(b.id())]);
    assert_eq!(b.poll(), [NetEvent::Connected(a.id())]);
    // Linked once: again does nothing.
    net.connect(b.id(), a.id());
    net.step();
    assert_eq!(a.poll(), []);
}

#[test]
fn connected_comes_before_a_message_sent_at_once() {
    let mut net = MemoryNetwork::new();
    let a = net.endpoint();
    let mut b = net.endpoint();
    net.connect(a.id(), b.id());
    b.send(a.id(), Channel::Unreliable, b"hi").unwrap();
    net.step();
    let mut a = a;
    assert_eq!(
        a.poll(),
        [
            NetEvent::Connected(b.id()),
            NetEvent::Message {
                peer: b.id(),
                channel: Channel::Unreliable,
                bytes: b"hi".to_vec()
            }
        ]
    );
}

#[test]
#[should_panic(expected = "not an endpoint of this network")]
fn connect_to_an_unknown_endpoint_panics() {
    let mut net = MemoryNetwork::new();
    let a = net.endpoint();
    net.connect(a.id(), PeerId(7));
}

#[test]
#[should_panic(expected = "not linked to itself")]
fn connect_to_itself_panics() {
    let mut net = MemoryNetwork::new();
    let a = net.endpoint();
    net.connect(a.id(), a.id());
}

#[test]
fn a_send_to_an_unknown_peer_is_unknown_peer() {
    let mut net = MemoryNetwork::new();
    let mut a = net.endpoint();
    let b = net.endpoint();
    // `b` exists but isn't linked; `PeerId(9)` doesn't exist.
    for peer in [b.id(), PeerId(9)] {
        assert_eq!(
            a.send(peer, Channel::Reliable, b"x"),
            Err(SendError::UnknownPeer(peer))
        );
    }
    assert_eq!(a.stats(), NetStats::new());
}

#[test]
fn a_send_after_a_disconnect_is_closed_from_either_end() {
    let (mut net, mut a, mut b) = linked();
    a.disconnect(b.id());
    assert_eq!(
        a.send(b.id(), Channel::Reliable, b"x"),
        Err(SendError::Closed(b.id()))
    );
    assert_eq!(
        b.send(a.id(), Channel::Unreliable, b"x"),
        Err(SendError::Closed(a.id()))
    );
    net.step();
    // Closed twice, or a peer not linked: nothing more.
    a.disconnect(b.id());
    a.disconnect(PeerId(9));
    net.step();
    assert_eq!(
        a.poll(),
        [NetEvent::Disconnected {
            peer: b.id(),
            reason: DisconnectReason::Closed
        }]
    );
    assert_eq!(
        b.poll(),
        [NetEvent::Disconnected {
            peer: a.id(),
            reason: DisconnectReason::Closed
        }]
    );
}

#[test]
fn a_message_over_the_limit_is_too_large() {
    let (mut net, mut a, b) = linked();
    assert_eq!(net.max_message(), 65_536);
    let big = vec![0; 65_537];
    assert_eq!(
        a.send(b.id(), Channel::Reliable, &big),
        Err(SendError::TooLarge {
            len: 65_537,
            max: 65_536
        })
    );
    assert_eq!(a.send(b.id(), Channel::Unreliable, &big[1..]), Ok(()));
    net.set_max_message(4);
    assert_eq!(
        a.send(b.id(), Channel::Unreliable, b"hello"),
        Err(SendError::TooLarge { len: 5, max: 4 })
    );
    assert_eq!(a.stats().messages_out(), 1);
}

#[test]
fn stats_count_bytes_and_messages_both_ways() {
    let (mut net, mut a, mut b) = linked();
    a.send(b.id(), Channel::Reliable, b"abc").unwrap();
    a.send(b.id(), Channel::Unreliable, b"de").unwrap();
    b.send(a.id(), Channel::Reliable, b"fghij").unwrap();
    net.step();
    assert_eq!(a.poll().len(), 1);
    assert_eq!(b.poll().len(), 2);
    let (sa, sb) = (a.stats(), b.stats());
    assert_eq!((sa.messages_out(), sa.bytes_out()), (2, 5));
    assert_eq!((sa.messages_in(), sa.bytes_in()), (1, 5));
    assert_eq!((sb.messages_out(), sb.bytes_out()), (1, 5));
    assert_eq!((sb.messages_in(), sb.bytes_in()), (2, 5));
    assert_eq!((sa.dropped(), sa.duplicated()), (0, 0));
}

#[test]
fn nothing_happens_between_steps() {
    let (mut net, mut a, mut b) = linked();
    a.send(b.id(), Channel::Reliable, b"x").unwrap();
    assert_eq!(b.poll(), []);
    net.step();
    assert_eq!(b.poll().len(), 1);
    // A step with nothing sent delivers nothing.
    net.step();
    assert_eq!(b.poll(), []);
}

#[test]
fn messages_arrive_in_the_order_sent_on_both_channels() {
    let (mut net, mut a, mut b) = linked();
    let channels = [Channel::Unreliable, Channel::Reliable, Channel::Unreliable];
    for (n, channel) in (0u8..).zip(channels) {
        a.send(b.id(), channel, &[n]).unwrap();
    }
    net.step();
    let got: Vec<NetEvent> = (0u8..)
        .zip(channels)
        .map(|(n, channel)| NetEvent::Message {
            peer: a.id(),
            channel,
            bytes: vec![n],
        })
        .collect();
    assert_eq!(b.poll(), got);
}

#[test]
fn a_clone_of_an_endpoint_shares_its_inbox() {
    let (mut net, mut a, b) = linked();
    let mut twin = b.clone();
    a.send(b.id(), Channel::Reliable, b"x").unwrap();
    net.step();
    assert_eq!(twin.poll().len(), 1);
    assert_eq!(twin.stats(), b.stats());
    assert_eq!(MemoryNetwork::default().steps(), 0);
}

#[test]
fn steps_count_the_steps_run() {
    let mut net = MemoryNetwork::new();
    assert_eq!(net.steps(), 0);
    net.step();
    net.step();
    assert_eq!(net.steps(), 2);
}

#[test]
fn new_is_with_faults_none() {
    assert_eq!(MemoryNetwork::new().faults(), Faults::none());
    assert_eq!(Faults::default(), Faults::none());
    assert_eq!(Faults::none().delays(), (1, 1));
}

#[test]
fn stats_count_what_the_faults_did_at_chances_of_a_thousand() {
    let (mut net, mut a, mut b) = linked();
    net.set_faults(Faults::none().with_loss(1_000));
    a.send(b.id(), Channel::Unreliable, b"lost").unwrap();
    // Faults hit Unreliable messages only.
    a.send(b.id(), Channel::Reliable, b"sure").unwrap();
    net.set_faults(Faults::none().with_duplicate(1_000));
    a.send(b.id(), Channel::Unreliable, b"twice").unwrap();
    net.step();
    let twice = NetEvent::Message {
        peer: a.id(),
        channel: Channel::Unreliable,
        bytes: b"twice".to_vec(),
    };
    let sure = NetEvent::Message {
        peer: a.id(),
        channel: Channel::Reliable,
        bytes: b"sure".to_vec(),
    };
    assert_eq!(b.poll(), [sure, twice.clone(), twice]);
    let stats = a.stats();
    assert_eq!(
        (stats.messages_out(), stats.dropped(), stats.duplicated()),
        (3, 1, 1)
    );
    assert_eq!(b.stats().messages_in(), 3);
}

#[test]
fn a_reorder_of_a_thousand_holds_a_message_behind_its_step() {
    let (mut net, mut a, mut b) = linked();
    net.set_faults(Faults::none().with_reorder(1_000));
    a.send(b.id(), Channel::Unreliable, b"held").unwrap();
    a.send(b.id(), Channel::Reliable, b"first").unwrap();
    net.step();
    let bytes: Vec<Vec<u8>> = b
        .poll()
        .into_iter()
        .map(|event| match event {
            NetEvent::Message { bytes, .. } => bytes,
            other => panic!("only messages: {other:?}"),
        })
        .collect();
    assert_eq!(bytes, [b"first".to_vec(), b"held".to_vec()]);
}

#[test]
fn chances_over_a_thousand_count_as_a_thousand() {
    let faults = Faults::none()
        .with_loss(5_000)
        .with_duplicate(1_001)
        .with_reorder(1_000);
    assert_eq!(
        (faults.loss(), faults.duplicate(), faults.reorder()),
        (1_000, 1_000, 1_000)
    );
    assert_eq!(Faults::none().with_loss(999).loss(), 999);
}

#[test]
fn a_delay_of_zero_counts_as_one() {
    let zero = Faults::none().with_delay_min(0).with_delay_max(0);
    assert_eq!((zero.delay_min(), zero.delay_max()), (0, 0), "kept as set");
    assert_eq!(zero.delays(), (1, 1));
    let (mut net, mut a, mut b) = linked();
    net.set_faults(zero);
    a.send(b.id(), Channel::Reliable, b"x").unwrap();
    a.send(b.id(), Channel::Unreliable, b"y").unwrap();
    assert_eq!(b.poll(), [], "nothing happens between steps");
    net.step();
    assert_eq!(b.poll().len(), 2);
}

#[test]
fn a_delay_max_below_the_min_counts_as_the_min() {
    let faults = Faults::none().with_delay_min(4).with_delay_max(2);
    assert_eq!(
        (faults.delay_min(), faults.delay_max()),
        (4, 2),
        "kept as set"
    );
    assert_eq!(faults.delays(), (4, 4));
    assert_eq!(Faults::none().with_delay_max(3).delays(), (1, 3));
    let (mut net, mut a, mut b) = linked();
    net.set_faults(faults);
    a.send(b.id(), Channel::Unreliable, b"x").unwrap();
    for _ in 0..3 {
        net.step();
        assert_eq!(b.poll(), []);
    }
    net.step();
    assert_eq!(b.poll().len(), 1, "at four steps, not two");
}

#[test]
fn set_faults_with_the_same_seed_keeps_drawing_and_a_new_seed_starts_afresh() {
    let faults = Faults::none().with_seed(3).with_delay_max(9);
    let mut net = MemoryNetwork::with_faults(faults);
    assert_eq!(net.shared.borrow().rng, SimRng::new(3));
    net.shared.borrow_mut().rng.next_u32();
    let drawn = net.shared.borrow().rng.clone();
    assert_ne!(drawn, SimRng::new(3));
    net.set_faults(faults.with_loss(10));
    assert_eq!(net.shared.borrow().rng, drawn, "the same seed keeps going");
    assert_eq!(net.faults(), faults.with_loss(10));
    net.set_faults(faults.with_seed(4));
    assert_eq!(net.shared.borrow().rng, SimRng::new(4), "a new seed afresh");
}

#[test]
fn an_unreliable_send_draws_five_and_a_reliable_one_draws_one() {
    let faults = Faults::none().with_seed(11);
    let mut net = MemoryNetwork::with_faults(faults);
    let mut a = net.endpoint();
    let b = net.endpoint();
    net.connect(a.id(), b.id());
    let mut want = SimRng::new(11);
    assert_eq!(net.shared.borrow().rng, want, "connect draws nothing");
    a.send(b.id(), Channel::Unreliable, b"x").unwrap();
    for _ in 0..5 {
        want.next_u32();
    }
    assert_eq!(net.shared.borrow().rng, want);
    a.send(b.id(), Channel::Reliable, b"x").unwrap();
    want.next_u32();
    assert_eq!(net.shared.borrow().rng, want);
    a.disconnect(b.id());
    want.next_u32();
    assert_eq!(net.shared.borrow().rng, want, "a disconnect draws one");
}

#[test]
fn a_chance_of_zero_never_comes_up() {
    // 5,000 sends draw 15,000 chances: a draw of 0 comes up about 15
    // times, and counts for nothing at a chance of 0.
    let (mut net, mut a, b) = linked();
    net.set_faults(Faults::none().with_seed(5).with_delay_max(4));
    for _ in 0..5_000 {
        a.send(b.id(), Channel::Unreliable, b"x").unwrap();
    }
    assert_eq!((a.stats().dropped(), a.stats().duplicated()), (0, 0));
}

#[test]
fn a_step_delivers_in_the_order_things_happened_across_links() {
    let (mut net, mut a, mut b) = linked();
    let c = net.endpoint();
    b.send(a.id(), Channel::Reliable, b"first").unwrap();
    net.connect(a.id(), c.id());
    net.step();
    assert_eq!(
        a.poll(),
        [
            NetEvent::Message {
                peer: b.id(),
                channel: Channel::Reliable,
                bytes: b"first".to_vec(),
            },
            NetEvent::Connected(c.id()),
        ]
    );
    assert_eq!(b.poll(), []);
}

#[test]
fn stall_and_cut_are_off_by_default_and_their_chances_clamp() {
    let none = Faults::none();
    assert_eq!((none.stall(), none.stall_steps(), none.cut()), (0, 0, 0));
    assert!(!none.stalls());
    let over = Faults::none().with_stall(1_500, 40).with_cut(2_000);
    assert_eq!(
        (over.stall(), over.stall_steps(), over.cut()),
        (1_000, 40, 1_000)
    );
    assert!(over.stalls());
    let kept = Faults::none().with_stall(999, 7).with_cut(999);
    assert_eq!(
        (kept.stall(), kept.stall_steps(), kept.cut()),
        (999, 7, 999)
    );
    // A stall of no steps, or of no chance, is off.
    assert!(!Faults::none().with_stall(500, 0).stalls());
    assert!(!Faults::none().with_stall(0, 9).stalls());
}

#[test]
fn stalls_and_cuts_draw_only_when_on() {
    let off = Faults::none().with_seed(11).with_stall(500, 0).with_cut(0);
    let (mut net, mut a, b) = linked();
    net.set_faults(off);
    let mut want = SimRng::new(11);
    a.send(b.id(), Channel::Reliable, b"x").unwrap();
    want.next_u32();
    net.step();
    assert_eq!(
        net.shared.borrow().rng,
        want,
        "a send draws its delay alone"
    );
    net.set_faults(off.with_stall(1, 5));
    a.send(b.id(), Channel::Reliable, b"x").unwrap();
    want.next_u32();
    want.next_u32();
    assert_eq!(
        net.shared.borrow().rng,
        want,
        "a stall's draw, then the delay"
    );
    net.set_faults(off.with_cut(1));
    net.step();
    want.next_u32();
    assert_eq!(net.shared.borrow().rng, want, "one cut's draw for the link");
}

#[test]
fn a_stall_holds_one_way_of_a_link_reliable_included_then_delivers_in_order() {
    let (mut net, mut a, mut b) = linked();
    net.set_faults(Faults::none().with_stall(1_000, 5));
    a.send(b.id(), Channel::Reliable, b"1").unwrap();
    // The way is stalled: no more draws, and nothing changes its stall.
    net.set_faults(Faults::none());
    a.send(b.id(), Channel::Unreliable, b"2").unwrap();
    b.send(a.id(), Channel::Reliable, b"back").unwrap();
    net.step();
    let back = NetEvent::Message {
        peer: b.id(),
        channel: Channel::Reliable,
        bytes: b"back".to_vec(),
    };
    assert_eq!(a.poll(), [back], "the other way runs on");
    for n in 2..=5 {
        a.send(b.id(), Channel::Reliable, &[b'0' + n + 1]).unwrap();
        net.step();
        assert_eq!(b.poll(), [], "step {n} of the stall");
    }
    net.step();
    let got: Vec<Vec<u8>> = b
        .poll()
        .into_iter()
        .map(|event| match event {
            NetEvent::Message { bytes, .. } => bytes,
            other => panic!("only messages: {other:?}"),
        })
        .collect();
    assert_eq!(
        got,
        [b"1", b"2", b"3", b"4", b"5", b"6"].map(|b| b.to_vec())
    );
    // Over: the next send comes at the next step.
    a.send(b.id(), Channel::Reliable, b"7").unwrap();
    net.step();
    assert_eq!(b.poll().len(), 1);
}

#[test]
fn a_send_at_a_stalls_last_step_may_stall_the_way_again() {
    let (mut net, mut a, mut b) = linked();
    net.set_faults(Faults::none().with_stall(1_000, 2));
    a.send(b.id(), Channel::Reliable, b"1").unwrap();
    net.step();
    net.step();
    // The stall held this step, its last: the way isn't stalled from the
    // next, so this send draws a new stall, which holds both.
    a.send(b.id(), Channel::Reliable, b"2").unwrap();
    net.set_faults(Faults::none());
    net.step();
    net.step();
    assert_eq!(b.poll(), [], "held by the second stall");
    net.step();
    assert_eq!(b.poll().len(), 2);
}

#[test]
fn a_cut_tells_both_ends_at_the_next_step_and_throws_away_what_was_on_its_way() {
    let mut net = MemoryNetwork::new();
    let mut a = net.endpoint();
    let mut b = net.endpoint();
    let mut c = net.endpoint();
    net.connect(a.id(), b.id());
    net.step();
    a.poll();
    b.poll();
    net.set_faults(Faults::none().with_delay_min(3).with_delay_max(3));
    a.send(b.id(), Channel::Reliable, b"lost").unwrap();
    b.send(a.id(), Channel::Unreliable, b"lost too").unwrap();
    net.set_faults(Faults::none().with_cut(1_000));
    net.step();
    // The cut came at the end of that step.
    net.connect(a.id(), c.id());
    net.set_faults(Faults::none());
    assert_eq!(
        a.send(b.id(), Channel::Reliable, b"x"),
        Err(SendError::Closed(b.id()))
    );
    assert_eq!(
        b.send(a.id(), Channel::Reliable, b"x"),
        Err(SendError::Closed(a.id()))
    );
    net.step();
    let cut = |peer| NetEvent::Disconnected {
        peer,
        reason: DisconnectReason::Error(CUT.to_string()),
    };
    assert_eq!(a.poll(), [cut(b.id()), NetEvent::Connected(c.id())]);
    assert_eq!(b.poll(), [cut(a.id())]);
    assert_eq!(c.poll(), [NetEvent::Connected(a.id())]);
    for _ in 0..4 {
        net.step();
        assert_eq!(
            (a.poll(), b.poll()),
            (vec![], vec![]),
            "nothing more arrives"
        );
    }
}

#[test]
fn connect_links_a_cut_pair_again_and_an_endpoints_close_for_good() {
    let (mut net, mut a, mut b) = linked();
    net.set_faults(Faults::none().with_cut(1_000));
    net.step();
    net.set_faults(Faults::none());
    // Linked again before the cut's notice arrives: the notice, then the
    // link.
    net.connect(a.id(), b.id());
    a.send(b.id(), Channel::Reliable, b"again").unwrap();
    net.step();
    let got = b.poll();
    assert!(matches!(got[0], NetEvent::Disconnected { .. }), "{got:?}");
    assert_eq!(
        got[1..],
        [
            NetEvent::Connected(a.id()),
            NetEvent::Message {
                peer: a.id(),
                channel: Channel::Reliable,
                bytes: b"again".to_vec(),
            },
        ]
    );
    assert_eq!(a.poll().len(), 2);
    // An end's own close stays.
    a.disconnect(b.id());
    net.step();
    net.step();
    net.connect(a.id(), b.id());
    assert_eq!(
        a.send(b.id(), Channel::Reliable, b"x"),
        Err(SendError::Closed(b.id()))
    );
}

#[test]
fn a_cuts_notice_comes_after_what_was_sent_before_it_due_the_same_step() {
    let mut net = MemoryNetwork::new();
    let mut x = net.endpoint();
    let mut a = net.endpoint();
    let b = net.endpoint();
    net.connect(x.id(), a.id());
    net.connect(x.id(), b.id());
    net.step();
    x.poll();
    // `a`'s close reaches `x` two steps on; the cut of `x` and `b`, drawn
    // at the end of the first, at the step after it: the same step.
    net.set_faults(Faults::none().with_delay_min(2).with_delay_max(2));
    a.disconnect(x.id());
    net.set_faults(Faults::none().with_cut(1_000));
    net.step();
    net.set_faults(Faults::none());
    assert_eq!(x.poll(), []);
    net.step();
    assert_eq!(
        x.poll(),
        [
            NetEvent::Disconnected {
                peer: a.id(),
                reason: DisconnectReason::Closed,
            },
            NetEvent::Disconnected {
                peer: b.id(),
                reason: DisconnectReason::Error(CUT.to_string()),
            },
        ]
    );
}

#[test]
fn an_end_never_told_of_a_link_linked_again_hears_nothing_of_its_cut() {
    let (mut net, mut a, mut b) = linked();
    net.set_faults(Faults::none().with_cut(1_000));
    net.step();
    net.set_faults(Faults::none());
    net.step();
    assert_eq!(a.poll().len(), 1);
    assert_eq!(b.poll().len(), 1);
    // Linked again, `b`'s way stalled by `a`'s send, and cut at once: `b`
    // never hears of the new link, so not of its cut either.
    net.connect(a.id(), b.id());
    net.set_faults(Faults::none().with_stall(1_000, 5));
    a.send(b.id(), Channel::Reliable, b"lost").unwrap();
    net.set_faults(Faults::none().with_cut(1_000));
    net.step();
    net.set_faults(Faults::none());
    assert_eq!(a.poll(), [NetEvent::Connected(b.id())]);
    net.step();
    assert!(
        matches!(a.poll()[..], [NetEvent::Disconnected { .. }]),
        "`a` saw the link, and its cut"
    );
    assert_eq!(b.poll(), []);
}

#[test]
fn a_stall_on_a_pair_linked_again_holds_the_new_link_not_the_cuts_notice() {
    let (mut net, mut a, mut b) = linked();
    net.set_faults(Faults::none().with_cut(1_000));
    net.step();
    // Linked again before the notice arrives, and the first send stalls
    // the way the notice takes.
    net.set_faults(Faults::none().with_stall(1_000, 3));
    net.connect(a.id(), b.id());
    a.send(b.id(), Channel::Reliable, b"held").unwrap();
    net.set_faults(Faults::none());
    net.step();
    let got = b.poll();
    assert!(
        matches!(got[..], [NetEvent::Disconnected { .. }]),
        "the notice at the next step: {got:?}"
    );
    for _ in 0..3 {
        net.step();
    }
    assert_eq!(
        b.poll(),
        [
            NetEvent::Connected(a.id()),
            NetEvent::Message {
                peer: a.id(),
                channel: Channel::Reliable,
                bytes: b"held".to_vec(),
            },
        ]
    );
}

#[test]
fn stats_count_by_peer_and_channel_under_seeded_faults_and_add_up_to_the_totals() {
    let faults = Faults::none()
        .with_seed(11)
        .with_loss(200)
        .with_duplicate(100)
        .with_reorder(100)
        .with_delay_min(1)
        .with_delay_max(3);
    let (_net, hub, mut ones) = fanned(faults);
    let stats = hub.stats();
    let mut summed = Counts::new();
    for (k, one) in ones.iter_mut().enumerate() {
        let to = stats.peer(one.id()).copied().expect("counted");
        let reliable = to.channel(Channel::Reliable);
        let unreliable = to.channel(Channel::Unreliable);
        // 20 reliable and 40 unreliable sends, of k + 1 bytes each.
        assert_eq!(
            (reliable.messages_out(), unreliable.messages_out()),
            (20, 40)
        );
        assert_eq!(unreliable.bytes_out(), 40 * (k as u64 + 1));
        // Faults hit only the unreliable channel.
        assert_eq!((reliable.dropped(), reliable.duplicated()), (0, 0));
        let back = one.stats();
        let from = back.peer(hub.id()).copied().expect("counted");
        assert_eq!(from.channel(Channel::Reliable).messages_in(), 20);
        assert_eq!(
            from.channel(Channel::Unreliable).messages_in() + unreliable.dropped(),
            40 + unreliable.duplicated()
        );
        assert_eq!(back.total(), from.total());
        summed = summed.plus(to.total());
    }
    assert_eq!(summed, stats.total());
    assert!(stats.dropped() > 0 && stats.duplicated() > 0, "{stats:?}");
    // The same seed counts the same.
    assert_eq!(stats, fanned(faults).1.stats());
}

/// A hub that sent each of two ends 20 reliable and 40 unreliable
/// messages of 1 and 2 bytes under `faults`, all delivered.
fn fanned(faults: Faults) -> (MemoryNetwork, MemoryEndpoint, Vec<MemoryEndpoint>) {
    let mut net = MemoryNetwork::with_faults(faults);
    let mut hub = net.endpoint();
    let ones: Vec<MemoryEndpoint> = (0..2).map(|_| net.endpoint()).collect();
    for one in &ones {
        net.connect(hub.id(), one.id());
    }
    for n in 0..60u8 {
        for (k, one) in ones.iter().enumerate() {
            let channel = if n % 3 == 0 {
                Channel::Reliable
            } else {
                Channel::Unreliable
            };
            hub.send(one.id(), channel, &vec![n; k + 1]).unwrap();
        }
        net.step();
    }
    for _ in 0..4 {
        net.step();
    }
    (net, hub, ones)
}

#[test]
fn a_round_trip_is_the_last_delays_each_way_in_steps() {
    let mut net = MemoryNetwork::with_faults(Faults::none().with_delay_min(2).with_delay_max(2));
    let mut a = net.endpoint();
    let mut b = net.endpoint();
    net.connect(a.id(), b.id());
    net.step();
    a.send(b.id(), Channel::Reliable, b"ping").unwrap();
    for _ in 0..2 {
        net.step();
    }
    // One way only: no round trip yet.
    assert_eq!(a.stats().peer(b.id()).and_then(PeerStats::round_trip), None);
    b.send(a.id(), Channel::Unreliable, b"pong").unwrap();
    for _ in 0..2 {
        net.step();
    }
    let trip = Some(RoundTrip::Steps(4));
    assert_eq!(a.stats().peer(b.id()).and_then(PeerStats::round_trip), trip);
    assert_eq!(b.stats().peer(a.id()).and_then(PeerStats::round_trip), trip);
    // A longer delay one way shows at its next delivery.
    net.set_faults(Faults::none().with_delay_min(5).with_delay_max(5));
    a.send(b.id(), Channel::Reliable, b"slow").unwrap();
    for _ in 0..5 {
        net.step();
    }
    let trip = Some(RoundTrip::Steps(7));
    assert_eq!(a.stats().peer(b.id()).and_then(PeerStats::round_trip), trip);
    assert_eq!(b.stats().peer(a.id()).and_then(PeerStats::round_trip), trip);
}
