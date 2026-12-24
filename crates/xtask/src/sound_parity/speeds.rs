//! What `budget.ron` holds of the decoders and the mixer, and the cells of their
//! speed: read from a platform's rows alone, so the light build of xtask judges them
//! on the machine that measured them (ticket 4222). The stages' correctness, which
//! needs `shuyi-sound`, is in `decoders` and `mixer`.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::{MIN_SHARES, cell, median, ratios};

/// How a platform's decoders are held, by file kind (`budget.ron`).
#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) struct DecoderLimit {
    /// The most of the sound's own length that decoding it may take.
    pub(crate) max_share: f64,
}

/// How a platform's mix is held (`budget.ron`).
#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) struct MixerLimit {
    /// The most of the sound's own length that mixing it may take.
    pub(crate) max_share: f64,
    /// The injected slowdown must show at least this much.
    pub(crate) min_slowdown: f64,
}

/// What a stream may hold decoded (`budget.ron`).
#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) struct MixerMemory {
    /// The most frames decoded and not yet mixed, however long the stream.
    pub(crate) max_held_frames: u64,
}

/// The budget's limits by platform, as `Budget` holds them.
pub(crate) type MixerLimits = BTreeMap<String, MixerLimit>;

/// `<platform>/decoders.jsonl` against its limits: the share of the sound's length
/// that decoding each kind of file takes.
pub(crate) fn decoder_cells(
    platform: &str,
    rows: &[Value],
    limits: &BTreeMap<String, DecoderLimit>,
) -> Vec<Value> {
    let mut cells = Vec::new();
    for (file, limit) in limits {
        let every = |name: &str| -> Vec<f64> {
            rows.iter()
                .filter(|row| row["file"] == file.as_str())
                .filter_map(|row| row[name].as_f64())
                .collect()
        };
        let (decode, audio) = (every("ms"), every("audio_ms"));
        let check = format!("decoder-share:{file}");
        if decode.is_empty() {
            cells.push(cell(platform, &check, true, "failed", "no samples"));
            continue;
        }
        let share = median(&decode) / median(&audio).max(1.0);
        let status = if share <= limit.max_share {
            "passed"
        } else {
            "failed"
        };
        let detail = format!(
            "{share:.4} of the sound's length, limit {}",
            limit.max_share
        );
        cells.push(cell(platform, &check, true, status, &detail));
    }
    cells
}

/// `<platform>/mixer.jsonl`'s renders against its limit: the share of the sound's
/// length a mix takes, and the injected slowdown seen.
pub(crate) fn mixer_cells(platform: &str, rows: &[Value], limit: MixerLimit) -> Vec<Value> {
    let side =
        |name: &str| -> Vec<f64> { rows.iter().filter_map(|row| row[name].as_f64()).collect() };
    let (render, burn, audio) = (side("render"), side("burn"), side("audio_ms"));
    if render.is_empty() {
        return vec![cell(platform, "mixer-share", true, "failed", "no samples")];
    }
    let share = median(&render) / median(&audio).max(1.0);
    let status = if share <= limit.max_share {
        "passed"
    } else {
        "failed"
    };
    let detail = format!(
        "{share:.4} of the sound's length, {:.2} ms, limit {}",
        median(&render),
        limit.max_share
    );
    let burned = ratios(&render, &burn);
    let caught = burned.pairs >= MIN_SHARES && burned.median >= limit.min_slowdown;
    let burned_detail = format!("with the slowdown: median ratio {:.3}", burned.median);
    vec![
        cell(platform, "mixer-share", true, status, &detail),
        cell(
            platform,
            "mixer-slowdown",
            true,
            if caught { "passed" } else { "failed" },
            &burned_detail,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(render: f64, burn: f64, count: usize) -> Vec<Value> {
        (0..count)
            .map(|_| serde_json::json!({"render": render, "burn": burn, "audio_ms": 10_000.0}))
            .collect()
    }

    fn statuses(cells: &[Value]) -> Vec<&str> {
        cells
            .iter()
            .map(|cell| cell["status"].as_str().unwrap_or(""))
            .collect()
    }

    #[test]
    fn speed_is_judged_by_the_sounds_length_and_the_slowdown_must_show() {
        let limit = MixerLimit {
            max_share: 0.1,
            min_slowdown: 1.5,
        };
        let judged = |render, burn, count| mixer_cells("p", &rows(render, burn, count), limit);
        assert_eq!(statuses(&judged(100.0, 200.0, 9)), ["passed", "passed"]);
        assert_eq!(statuses(&judged(2000.0, 4000.0, 9)), ["failed", "passed"]);
        assert_eq!(statuses(&judged(100.0, 110.0, 9)), ["passed", "failed"]);
        assert_eq!(
            statuses(&judged(100.0, 200.0, 2)),
            ["passed", "failed"],
            "too few pairs to say"
        );
        assert_eq!(statuses(&judged(100.0, 200.0, 0)), ["failed"]);
    }
}
