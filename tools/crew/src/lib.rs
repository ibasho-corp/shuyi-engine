//! The engine's pin of Shuyi Crew (`Cargo.toml` beside this): a package with
//! no code, whose lock `cargo xtask crew` builds the program from.

// The dependency is there for its program: named here, as nothing calls the
// library, rather than leave cargo to call it unused.
use shuyi_crew as _;
