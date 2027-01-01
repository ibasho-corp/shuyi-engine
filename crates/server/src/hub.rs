//! The director's task: the connection tasks seen as one
//! [`Transport`] ([`Links`]), and the loop that steps the director at the
//! game's rate.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use shuyi_net::director::{Director, DirectorStats};
use shuyi_net::room::wire::Frame;
use shuyi_net::room::{Outbox, RoomGame};
use shuyi_net::{
    Channel, DisconnectReason, NetEvent, NetStats, PeerId, RoundTrip, SendError, Transport,
};
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{MissedTickBehavior, interval};

/// The most steps one wake of the loop runs; the rest are skipped.
const STEPS_A_WAKE: u64 = 3;

/// Between two count lines in the log, in seconds.
const COUNT_EVERY_S: u64 = 60;

/// The longest a link closed by the director keeps its socket: one whose
/// frames before the close can't be written (it stopped reading) is cut
/// then.
pub(crate) const CLOSE_GRACE: Duration = Duration::from_secs(5);

/// What the director's task sends a connection task.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Out {
    /// A frame's bytes, to send as a binary message.
    Frame(Vec<u8>),
    /// Close the link after the frames before this.
    Close,
}

/// A player's queue of `frames` frames and one close: the close always
/// has its place, behind a full queue too.
pub(crate) fn queue(frames: u32) -> (mpsc::Sender<Out>, mpsc::Receiver<Out>) {
    let frames = usize::try_from(frames.max(1)).unwrap_or(usize::MAX);
    mpsc::channel(frames.saturating_add(1))
}

/// What a connection task tells the director's task.
#[derive(Debug)]
pub(crate) enum Inbound {
    /// A player linked: its queue, and the sender whose drop ends its task
    /// at once.
    Connected {
        peer: PeerId,
        out: mpsc::Sender<Out>,
        kill: oneshot::Sender<()>,
    },
    /// A binary message from a player.
    Message { peer: PeerId, bytes: Vec<u8> },
    /// A pong answered the player's last ping, this many milliseconds
    /// after it.
    RoundTrip { peer: PeerId, millis: u64 },
    /// A player's link ended on its own.
    Gone {
        peer: PeerId,
        reason: DisconnectReason,
    },
}

/// A linked player.
#[derive(Debug)]
struct Link {
    out: mpsc::Sender<Out>,
    kill: oneshot::Sender<()>,
}

/// The connection tasks as a [`Transport`]: what the director sees, so it
/// never knows about sockets. A send that finds a player's queue full
/// cuts it, as a player that stopped reading.
#[derive(Debug)]
pub(crate) struct Links {
    inbound: mpsc::Receiver<Inbound>,
    open: BTreeMap<PeerId, Link>,
    /// Links closing: each one's kill signal and when it is cut.
    closing: Vec<(Instant, oneshot::Sender<()>)>,
    /// Events made here: cuts and closes, told at the next poll.
    events: Vec<NetEvent>,
    /// The totals since the start, and each linked player's own counts:
    /// a player's are forgotten when its link ends.
    stats: NetStats,
    /// Players cut for a full queue.
    pub(crate) cuts: u64,
}

impl Links {
    pub(crate) fn new(inbound: mpsc::Receiver<Inbound>) -> Self {
        Self {
            inbound,
            open: BTreeMap::new(),
            closing: Vec::new(),
            events: Vec::new(),
            stats: NetStats::new(),
            cuts: 0,
        }
    }

    /// Cuts each closing link still open at `now`, past its grace.
    pub(crate) fn reap(&mut self, now: Instant) {
        self.closing
            .retain(|(cut_at, kill)| now < *cut_at && !kill.is_closed());
    }

    /// Sends every player `Closing` and closes its link: those linked since
    /// the last poll too.
    pub(crate) fn close_all(&mut self) {
        let _ = self.poll();
        let closing = Frame::Closing.encode();
        let peers: Vec<PeerId> = self.open.keys().copied().collect();
        for peer in peers {
            let _ = self.send(peer, Channel::Reliable, &closing);
            self.disconnect(peer);
        }
    }
}

impl Transport for Links {
    fn send(&mut self, peer: PeerId, channel: Channel, bytes: &[u8]) -> Result<(), SendError> {
        let Some(link) = self.open.get(&peer) else {
            return Err(SendError::Closed(peer));
        };
        // The last place is the close's.
        let sent = if link.out.capacity() > 1 {
            link.out.try_send(Out::Frame(bytes.to_vec()))
        } else {
            Err(TrySendError::Full(Out::Close))
        };
        match sent {
            Ok(()) => {
                self.stats.record_sent(peer, channel, bytes.len());
                Ok(())
            }
            Err(TrySendError::Full(_)) => {
                // Dropping the link's kill sender ends its task at once.
                self.open.remove(&peer);
                self.stats.forget(peer);
                self.cuts += 1;
                self.events.push(NetEvent::Disconnected {
                    peer,
                    reason: DisconnectReason::TimedOut,
                });
                Err(SendError::Closed(peer))
            }
            Err(TrySendError::Closed(_)) => {
                // Its task ended; its `Gone` is on the way, and finds no link.
                self.open.remove(&peer);
                self.stats.forget(peer);
                self.events.push(NetEvent::Disconnected {
                    peer,
                    reason: DisconnectReason::Closed,
                });
                Err(SendError::Closed(peer))
            }
        }
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        self.reap(Instant::now());
        let mut events = core::mem::take(&mut self.events);
        while let Ok(inbound) = self.inbound.try_recv() {
            match inbound {
                Inbound::Connected { peer, out, kill } => {
                    self.open.insert(peer, Link { out, kill });
                    events.push(NetEvent::Connected(peer));
                }
                Inbound::Message { peer, bytes } => {
                    if self.open.contains_key(&peer) {
                        self.stats
                            .record_received(peer, Channel::Reliable, bytes.len());
                        events.push(NetEvent::Message {
                            peer,
                            channel: Channel::Reliable,
                            bytes,
                        });
                    }
                }
                Inbound::RoundTrip { peer, millis } => {
                    if self.open.contains_key(&peer) {
                        self.stats
                            .record_round_trip(peer, RoundTrip::Millis(millis));
                    }
                }
                Inbound::Gone { peer, reason } => {
                    if self.open.remove(&peer).is_some() {
                        self.stats.forget(peer);
                        events.push(NetEvent::Disconnected { peer, reason });
                    }
                }
            }
        }
        events
    }

    fn disconnect(&mut self, peer: PeerId) {
        if let Some(Link { out, kill }) = self.open.remove(&peer) {
            self.stats.forget(peer);
            // After its frames, in the place kept for it; if it can't be
            // written within the grace, the link is cut.
            if out.try_send(Out::Close).is_ok() {
                self.closing.push((Instant::now() + CLOSE_GRACE, kill));
            }
            self.events.push(NetEvent::Disconnected {
                peer,
                reason: DisconnectReason::Closed,
            });
        }
    }

    fn stats(&self) -> NetStats {
        self.stats.clone()
    }
}

/// The steps run since the start and those skipped, and the minutes
/// counted in the log.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Clock {
    /// Steps due so far, run or skipped.
    done: u64,
    /// Steps skipped.
    pub(crate) skipped: u64,
    /// Count lines written.
    counted: u64,
}

impl Clock {
    /// How many steps to run now, `elapsed` after the start, at
    /// `per_second` steps a second: those due since the last call, at most
    /// [`STEPS_A_WAKE`]; the rest are counted as skipped and never run.
    pub(crate) fn due(&mut self, elapsed: Duration, per_second: u32) -> u64 {
        // A step is due at its time, to the nearest nanosecond's rounding:
        // a timer on time is not a step late.
        let half = 500_000_000;
        let steps = (elapsed.as_nanos() * u128::from(per_second) + half) / 1_000_000_000;
        let due = u64::try_from(steps).unwrap_or(u64::MAX);
        let behind = due.saturating_sub(self.done);
        let run = behind.min(STEPS_A_WAKE);
        self.skipped += behind - run;
        self.done = self.done.max(due);
        run
    }

    /// Whether a count line is due, `elapsed` after the start: one each
    /// [`COUNT_EVERY_S`] seconds, none for the minutes a long wake missed.
    pub(crate) fn count_due(&mut self, elapsed: Duration) -> bool {
        let lines = elapsed.as_secs() / COUNT_EVERY_S;
        let due = lines > self.counted;
        self.counted = self.counted.max(lines);
        due
    }
}

/// The director's counts, published after each wake for `/stats`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Snapshot {
    pub(crate) director: DirectorStats,
    pub(crate) skipped: u64,
    pub(crate) cuts: u64,
    pub(crate) bytes_sent: u64,
}

/// Runs one step of the director over `links`: hands it what the links
/// saw, steps it, sends what it wrote and closes whom it let go.
fn step<G: RoomGame + Clone>(director: &mut Director<G>, links: &mut Links, out: &mut Outbox) {
    for event in links.poll() {
        director.on_event(event);
    }
    director.step(out);
    for (peer, frame) in &out.frames {
        // A send that fails cut the player: the director hears at the next
        // step.
        let _ = links.send(*peer, Channel::Reliable, &frame.encode());
    }
    for failed in &out.failed {
        log::error!("{failed}");
    }
    for peer in &out.drop {
        links.disconnect(*peer);
    }
    out.clear();
}

/// Steps `director` at `G::STEPS_PER_SECOND` until `stop` turns true, then
/// sends every player `Closing` and closes it; the links are returned,
/// kept open while their closes go out.
pub(crate) async fn direct<G: RoomGame + Clone>(
    mut director: Director<G>,
    mut links: Links,
    mut stop: watch::Receiver<bool>,
    publish: watch::Sender<Snapshot>,
    connections: impl Fn() -> usize,
) -> Links {
    let period = Duration::from_secs(1) / G::STEPS_PER_SECOND;
    let mut wake = interval(period);
    wake.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let start = wake.tick().await;
    let mut clock = Clock::default();
    let mut out = Outbox::new();
    loop {
        tokio::select! {
            _ = stop.wait_for(|stopping| *stopping) => break,
            now = wake.tick() => {
                let elapsed = now - start;
                for _ in 0..clock.due(elapsed, G::STEPS_PER_SECOND) {
                    step(&mut director, &mut links, &mut out);
                }
                let snapshot = Snapshot {
                    director: director.stats(),
                    skipped: clock.skipped,
                    cuts: links.cuts,
                    bytes_sent: links.stats.bytes_out(),
                };
                publish.send_replace(snapshot);
                if clock.count_due(elapsed) {
                    log::info!(
                        "connections {}, rooms {}, humans {}, bytes sent {}",
                        connections(),
                        snapshot.director.rooms,
                        snapshot.director.humans,
                        snapshot.bytes_sent,
                    );
                }
            }
        }
    }
    links.close_all();
    links
}

#[cfg(test)]
mod tests;
