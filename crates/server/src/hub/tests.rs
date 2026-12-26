use std::time::{Duration, Instant};

use shuyi_net::room::wire::Frame;
use shuyi_net::{Channel, DisconnectReason, NetEvent, PeerId, SendError, Transport};
use tokio::sync::{mpsc, oneshot};

use super::*;

/// A step of 1/15 of a second, and `n` of them.
fn steps(n: u64) -> Duration {
    Duration::from_secs(n) / 15
}

#[test]
fn the_clock_runs_the_steps_due() {
    let mut clock = Clock::default();
    assert_eq!(clock.due(Duration::ZERO, 15), 0);
    assert_eq!(clock.due(steps(1), 15), 1);
    // On time to the nanosecond's rounding, not a step late.
    assert_eq!(
        clock.due(steps(2).saturating_sub(Duration::from_nanos(1)), 15),
        1
    );
    assert_eq!(clock.due(steps(2), 15), 0);
    // Woken three steps later: all three run.
    assert_eq!(clock.due(steps(5), 15), 3);
    assert_eq!(clock.skipped, 0);
    // Woken ten steps later: three run, seven are skipped and never run.
    assert_eq!(clock.due(steps(15), 15), 3);
    assert_eq!(clock.skipped, 7);
    assert_eq!(clock.due(steps(15), 15), 0);
    assert_eq!(clock.due(steps(16), 15), 1);
    assert_eq!(clock.skipped, 7);
}

#[test]
fn the_clock_counts_a_long_run_in_whole_steps() {
    let mut clock = Clock::default();
    let mut run = 0;
    for second in 1..=3600_u64 {
        run += clock.due(Duration::from_secs(second), 60);
    }
    assert_eq!(run + clock.skipped, 3600 * 60);
    assert_eq!(clock.skipped, 3600 * (60 - 3));
}

#[test]
fn a_count_line_is_due_each_minute() {
    let mut clock = Clock::default();
    assert!(!clock.count_due(Duration::ZERO));
    assert!(!clock.count_due(Duration::from_secs(59)));
    assert!(clock.count_due(Duration::from_secs(60)));
    assert!(!clock.count_due(Duration::from_secs(61)));
    assert!(!clock.count_due(Duration::from_secs(119)));
    assert!(clock.count_due(Duration::from_secs(120)));
    // A wake five minutes late writes one line, not the four it missed.
    assert!(clock.count_due(Duration::from_secs(420)));
    assert!(!clock.count_due(Duration::from_secs(421)));
    assert!(clock.count_due(Duration::from_secs(480)));
}

/// A link's both ends, as a connection task holds them, its queue of
/// `frames` frames and a close.
fn link(
    links: &mut Links,
    inbound: &mpsc::Sender<Inbound>,
    peer: u32,
    frames: u32,
) -> (mpsc::Receiver<Out>, oneshot::Receiver<()>) {
    let (out, out_rx) = queue(frames);
    let (kill, kill_rx) = oneshot::channel();
    inbound
        .try_send(Inbound::Connected {
            peer: PeerId(peer),
            out,
            kill,
        })
        .expect("room");
    assert_eq!(links.poll(), [NetEvent::Connected(PeerId(peer))]);
    (out_rx, kill_rx)
}

/// Whether the task holding `kill` was cut.
fn cut(kill: &mut oneshot::Receiver<()>) -> bool {
    matches!(kill.try_recv(), Err(oneshot::error::TryRecvError::Closed))
}

fn gone(peer: u32, reason: DisconnectReason) -> NetEvent {
    NetEvent::Disconnected {
        peer: PeerId(peer),
        reason,
    }
}

#[test]
fn a_full_queue_cuts_its_player() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let (_out, mut kill) = link(&mut links, &inbound, 1, 2);
    assert_eq!(links.send(PeerId(1), Channel::Reliable, b"a"), Ok(()));
    assert_eq!(links.send(PeerId(1), Channel::Reliable, b"b"), Ok(()));
    assert!(!cut(&mut kill));
    assert_eq!(
        links.send(PeerId(1), Channel::Reliable, b"c"),
        Err(SendError::Closed(PeerId(1)))
    );
    assert_eq!(links.cuts, 1);
    // Its task is told at once, and the director at the next poll.
    assert!(cut(&mut kill));
    assert_eq!(links.poll(), [gone(1, DisconnectReason::TimedOut)]);
    assert_eq!(links.stats().messages_out(), 2);
    // What it sent after is not heard.
    inbound
        .try_send(Inbound::Message {
            peer: PeerId(1),
            bytes: vec![1],
        })
        .expect("room");
    assert_eq!(links.poll(), []);
}

#[test]
fn a_close_has_its_place_behind_a_full_queue() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let (mut out, mut kill) = link(&mut links, &inbound, 1, 1);
    links
        .send(PeerId(1), Channel::Reliable, b"closing")
        .expect("sent");
    links.disconnect(PeerId(1));
    assert_eq!(out.try_recv(), Ok(Out::Frame(b"closing".to_vec())));
    assert_eq!(out.try_recv(), Ok(Out::Close));
    // Its task has its grace to write them.
    assert!(!cut(&mut kill));
    assert_eq!(links.poll(), [gone(1, DisconnectReason::Closed)]);
    // A queue of one frame takes no second.
    let (_out, mut kill) = link(&mut links, &inbound, 2, 1);
    links
        .send(PeerId(2), Channel::Reliable, b"a")
        .expect("sent");
    assert!(links.send(PeerId(2), Channel::Reliable, b"b").is_err());
    assert!(cut(&mut kill));
}

#[test]
fn a_closing_link_is_cut_past_its_grace() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let (_out, mut kill) = link(&mut links, &inbound, 1, 4);
    links.disconnect(PeerId(1));
    assert_eq!(links.poll(), [gone(1, DisconnectReason::Closed)]);
    let (cut_at, _) = links.closing[0];
    let just_before = cut_at
        .checked_sub(Duration::from_millis(1))
        .expect("an instant");
    links.reap(just_before);
    assert!(!cut(&mut kill));
    links.reap(cut_at);
    assert!(cut(&mut kill));
    assert!(links.closing.is_empty());
    // One whose task ended on its own is forgotten at once.
    let (_out, kill) = link(&mut links, &inbound, 2, 4);
    links.disconnect(PeerId(2));
    drop(kill);
    links.reap(Instant::now());
    assert!(links.closing.is_empty());
}

#[test]
fn closing_all_takes_the_links_not_yet_polled() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let (mut first, _kill) = link(&mut links, &inbound, 1, 4);
    let (out, mut late) = queue(4);
    let (kill, _late_kill) = oneshot::channel();
    inbound
        .try_send(Inbound::Connected {
            peer: PeerId(2),
            out,
            kill,
        })
        .expect("room");
    links.close_all();
    let closing = Frame::Closing.encode();
    for queue in [&mut first, &mut late] {
        assert_eq!(queue.try_recv(), Ok(Out::Frame(closing.clone())));
        assert_eq!(queue.try_recv(), Ok(Out::Close));
    }
    assert_eq!(links.closing.len(), 2);
}

#[test]
fn a_players_messages_and_end_reach_the_director() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let _ends = link(&mut links, &inbound, 7, 4);
    for inbound_msg in [
        Inbound::Message {
            peer: PeerId(7),
            bytes: vec![0x81],
        },
        Inbound::Gone {
            peer: PeerId(7),
            reason: DisconnectReason::TimedOut,
        },
        // Its end is told once.
        Inbound::Gone {
            peer: PeerId(7),
            reason: DisconnectReason::Closed,
        },
    ] {
        inbound.try_send(inbound_msg).expect("room");
    }
    assert_eq!(
        links.poll(),
        [
            NetEvent::Message {
                peer: PeerId(7),
                channel: Channel::Reliable,
                bytes: vec![0x81]
            },
            gone(7, DisconnectReason::TimedOut),
        ]
    );
    assert_eq!(links.stats().bytes_in(), 1);
    assert_eq!(
        links.send(PeerId(7), Channel::Reliable, b"late"),
        Err(SendError::Closed(PeerId(7)))
    );
}

#[test]
fn a_players_traffic_and_round_trip_are_counted_by_peer() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let _seven = link(&mut links, &inbound, 7, 4);
    let _eight = link(&mut links, &inbound, 8, 4);
    for inbound_msg in [
        Inbound::Message {
            peer: PeerId(8),
            bytes: vec![1, 2, 3],
        },
        Inbound::RoundTrip {
            peer: PeerId(7),
            millis: 42,
        },
        // A peer not linked: nothing counted.
        Inbound::RoundTrip {
            peer: PeerId(9),
            millis: 1,
        },
    ] {
        inbound.try_send(inbound_msg).expect("room");
    }
    assert_eq!(links.poll().len(), 1);
    links
        .send(PeerId(7), Channel::Unreliable, b"step")
        .expect("room");
    let stats = links.stats();
    let seven = stats.peer(PeerId(7)).expect("seven");
    assert_eq!(seven.round_trip(), Some(shuyi_net::RoundTrip::Millis(42)));
    assert_eq!(seven.channel(Channel::Unreliable).bytes_out(), 4);
    let eight = stats.peer(PeerId(8)).expect("eight");
    assert_eq!(
        (
            eight.channel(Channel::Reliable).bytes_in(),
            eight.round_trip()
        ),
        (3, None)
    );
    assert_eq!(stats.peer(PeerId(9)), None);

    // A player gone is forgotten; what it carried stays in the totals.
    inbound
        .try_send(Inbound::Gone {
            peer: PeerId(8),
            reason: DisconnectReason::Closed,
        })
        .expect("room");
    links.poll();
    links.disconnect(PeerId(7));
    let stats = links.stats();
    assert_eq!((stats.peer(PeerId(7)), stats.peer(PeerId(8))), (None, None));
    assert_eq!((stats.bytes_in(), stats.bytes_out()), (3, 4));
}
