//! The debug view's `net` channel over two peers (ticket 2643): each end
//! of a tic-tac-toe match over the in-memory network shows its peer's
//! round trip in steps, its loss, and its bytes a second on each channel,
//! a second taken from the clock the test hands in as a screen would.

use shuyi_core::{ContentHash, Made, TurnRules};
use shuyi_net::lockstep::debug::{NET, net_gizmos, net_lines};
use shuyi_net::lockstep::testing::TicTacToe;
use shuyi_net::lockstep::{LockstepSession, Seat, Setup};
use shuyi_net::{
    Channel, Counts, Faults, MemoryEndpoint, MemoryNetwork, NetRates, NetStats, PeerId, PeerStats,
    RoundTrip, Transport,
};
use shuyi_ui::debug::gizmo::{Gizmo, Gizmos};
use shuyi_ui::frame::Rect;

/// The screen's milliseconds a step of the network takes here.
const STEP_MS: u64 = 100;

/// Steps in a window of [`NetRates`]: a second.
const WINDOW_STEPS: u64 = NetRates::WINDOW_MS / STEP_MS;

/// Every delivery takes this many steps, each way.
const DELAY: u32 = 2;

struct End {
    link: MemoryEndpoint,
    session: LockstepSession<TicTacToe>,
    rates: NetRates,
    /// The stats at the start of the rates' window.
    window_start: NetStats,
}

fn end(net: &mut MemoryNetwork, seat: u8) -> End {
    let setup = Setup::new(Made::new("tic-tac-toe 1", ContentHash(0x77)), 5).with_seat(Seat(seat));
    let session = LockstepSession::new(TicTacToe::new(), setup, TicTacToe::whose_turn)
        .unwrap_or_else(|e| panic!("{e}"));
    End {
        link: net.endpoint(),
        session,
        rates: NetRates::new(),
        window_start: NetStats::new(),
    }
}

/// The reliable bytes each way to `peer` since `start`, a second, over a
/// window of [`WINDOW_STEPS`] steps.
fn per_second(now: &NetStats, start: &NetStats, peer: PeerId) -> (u64, u64) {
    let reliable = |stats: &NetStats| {
        stats
            .peer(peer)
            .map_or_else(Counts::new, |p| p.channel(Channel::Reliable))
    };
    let (now, start) = (reliable(now), reliable(start));
    let window_s = WINDOW_STEPS * STEP_MS / 1_000;
    (
        (now.bytes_out() - start.bytes_out()) / window_s,
        (now.bytes_in() - start.bytes_in()) / window_s,
    )
}

#[test]
fn each_end_shows_its_peers_round_trip_loss_and_bytes_a_second() {
    let faults = Faults::none()
        .with_seed(3)
        .with_delay_min(DELAY)
        .with_delay_max(DELAY);
    let mut net = MemoryNetwork::with_faults(faults);
    let mut ends = [end(&mut net, 0), end(&mut net, 1)];
    net.connect(ends[0].link.id(), ends[1].link.id());
    let ids = [ends[0].link.id(), ends[1].link.id()];

    // Two whole windows: the hellos, then a square every few steps.
    let mut expected = [(0, 0); 2];
    for step in 0..=2 * WINDOW_STEPS {
        net.step();
        let plays = step > WINDOW_STEPS && step % 3 == 0;
        for (k, end) in ends.iter_mut().enumerate() {
            end.session.update(&mut end.link);
            if plays && end.session.ready() && end.session.my_turn() {
                let square = end.session.rules().legal_commands()[0];
                end.session
                    .command(&mut end.link, square)
                    .unwrap_or_else(|e| panic!("{e:?}"));
            }
            let stats = end.link.stats();
            end.rates.sample(step * STEP_MS, &stats);
            if step % WINDOW_STEPS == 0 {
                if step > 0 {
                    expected[k] = per_second(&stats, &end.window_start, ids[1 - k]);
                }
                end.window_start = stats;
            }
        }
    }

    for (k, end) in ends.iter().enumerate() {
        let peer = ids[1 - k];
        let stats = end.link.stats();
        assert_eq!(end.session.peers().len(), 1, "seat {k} has its peer");
        assert_eq!(
            stats.peer(peer).and_then(PeerStats::round_trip),
            Some(RoundTrip::Steps(2 * u64::from(DELAY)))
        );
        let (out, inbound) = expected[k];
        assert!(out > 0 && inbound > 0, "traffic in the last window");
        let lines = net_lines(end.session.exchange(), &stats, &end.rates);
        assert_eq!(
            lines[6..],
            [
                format!("{peer} round trip 4 steps, lost 0"),
                format!("{peer} reliable out {out}, in {inbound} bytes a second"),
                format!("{peer} unreliable out 0, in 0 bytes a second"),
            ]
        );
        assert_eq!(lines[1], "peers 1 of 1");

        let mut out = Gizmos::with_on(["net"]).within(Rect::new(0, 0, 320, 240));
        net_gizmos(end.session.exchange(), &stats, &end.rates, 8, &mut out);
        let labels: Vec<&str> = out
            .drawn()
            .iter()
            .map(|drawn| match &drawn.gizmo {
                Gizmo::Label { text, .. } => text.as_str(),
                other => panic!("not a label: {other:?}"),
            })
            .collect();
        assert_eq!(labels, lines);
        assert!(out.drawn().iter().all(|d| d.channel == NET));
    }
}
