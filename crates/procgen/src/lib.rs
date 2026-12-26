//! Shuyi Engine's generation from a seed, for grid games: roguelikes'
//! floors first, and a farm's or a survival game's terrain.
//!
//! [`noise`] is value and gradient noise with octaves, in integers only:
//! the same seed and settings give the same values on every target, wasm32
//! included, in every version (ADR-0185). A game reads its [`Noise`]
//! settings from a text file, samples a rectangle of them as a
//! [`Grid`](shuyi_core::grid::Grid), and turns the samples into its own
//! terrain with [`Grid::map`](shuyi_core::grid::Grid::map):
//!
//! ```
//! use shuyi_core::Fixed;
//! use shuyi_core::grid::Pos;
//! use shuyi_procgen::noise::Noise;
//!
//! let noise: Noise = ron::from_str("(kind: Gradient, period: 8, octaves: 3)")?;
//! // Samples are `Fixed<16>` in -1..=1.
//! let heights = noise.grid(0x5EED, Pos::new(0, 0), 32, 16);
//! let shore = Fixed::<16>::from_ratio(1, 8);
//! let land = heights.map(|&h| if h > shore { '^' } else if h < -shore { '~' } else { '.' });
//! assert_eq!((land.width(), land.height()), (32, 16));
//! # Ok::<(), ron::error::SpannedError>(())
//! ```
//!
//! Level generators and weighted tables are to come (2119), and the field
//! of view is the core's (`shuyi_core::sight`, 2120).
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
// No floats in a simulation (ADR-0002 §2, ADR-0032); tests may use them.
#![cfg_attr(not(test), deny(clippy::float_arithmetic))]

extern crate alloc;

pub mod noise;

pub use noise::{Noise, NoiseError, NoiseKind};
