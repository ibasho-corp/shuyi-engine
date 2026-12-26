//! A game's engine pin, read from its `Cargo.lock`: the `[[package]]`
//! entries of the engine's crates (`shuyi` and `shuyi-<crate>` for each of
//! [`ENGINE_CRATES`]) and their `source`.

use serde::Deserialize;

use crate::contract::new::ENGINE_CRATES;

/// Where a game's lock has the engine from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pin {
    /// A commit of the engine's repository (a `git+…#<sha>` source): every
    /// `shuyi new` game today.
    Rev(String),
    /// A release from a registry (`registry+…`, `sparse+…`): its version.
    Release(String),
    /// A checkout on this machine (no `source`): no commit is known.
    Path,
}

impl Pin {
    /// How the error that names two pins writes it.
    fn said(&self) -> String {
        match self {
            Pin::Rev(sha) => format!("commit {}", super::short(sha)),
            Pin::Release(version) => format!("release {version}"),
            Pin::Path => "a path".to_owned(),
        }
    }
}

/// A `[[package]]` of a `Cargo.lock`, as far as this reads it.
#[derive(Debug, Deserialize)]
struct Package {
    name: String,
    version: String,
    #[serde(default)]
    source: Option<String>,
}

/// A `Cargo.lock`, as far as this reads it.
#[derive(Debug, Deserialize)]
struct Lock {
    #[serde(default)]
    package: Vec<Package>,
}

/// The package names of the engine's crates: `shuyi`, `shuyi-core`, …
pub fn engine_packages() -> Vec<String> {
    ENGINE_CRATES
        .iter()
        .map(|folder| {
            if *folder == "shuyi" {
                (*folder).to_owned()
            } else {
                format!("shuyi-{folder}")
            }
        })
        .collect()
}

/// The pin of one package's `source` and `version`.
fn pin_of(source: Option<&str>, version: &str) -> Result<Pin, String> {
    let Some(source) = source else {
        return Ok(Pin::Path);
    };
    if source.starts_with("git+") {
        let sha = source
            .rsplit_once('#')
            .map(|(_, sha)| sha)
            .filter(|sha| super::is_sha(sha))
            .ok_or_else(|| format!("a git source with no commit: {source}"))?;
        return Ok(Pin::Rev(sha.to_ascii_lowercase()));
    }
    if source.starts_with("registry+") || source.starts_with("sparse+") {
        return Ok(Pin::Release(version.to_owned()));
    }
    Err(format!("a source this doesn't read: {source}"))
}

/// The engine's one pin in the lock `text`, or why there is none: the lock
/// doesn't read, names no engine crate, or has them at two pins.
pub fn pin(text: &str) -> Result<Pin, String> {
    let lock: Lock = toml_edit::de::from_str(text).map_err(|e| format!("Cargo.lock: {e}"))?;
    let names = engine_packages();
    let mut pins: Vec<(String, Pin)> = Vec::new();
    for package in lock.package.iter().filter(|p| names.contains(&p.name)) {
        let pin = pin_of(package.source.as_deref(), &package.version)
            .map_err(|e| format!("Cargo.lock's {}: {e}", package.name))?;
        if !pins.iter().any(|(_, p)| *p == pin) {
            pins.push((package.name.clone(), pin));
        }
    }
    match pins.len() {
        0 => Err(format!(
            "Cargo.lock names no engine crate ({})",
            names.join(", ")
        )),
        1 => Ok(pins.remove(0).1),
        _ => {
            let said: Vec<String> = pins
                .iter()
                .map(|(name, pin)| format!("{name} at {}", pin.said()))
                .collect();
            Err(format!(
                "Cargo.lock has the engine's crates at two pins: {}",
                said.join(", ")
            ))
        }
    }
}
