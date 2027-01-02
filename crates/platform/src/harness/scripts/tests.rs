//! The guard of [`Scripts`](super::Scripts): it has every script of the
//! `Harness`.

use crate::alloc_prelude::*;

/// The files that hold the `Harness`'s scripts.
const HARNESS: &str = include_str!("../../harness.rs");
const POINTER: &str = include_str!("../pointer.rs");
const TRAIT: &str = include_str!("../scripts.rs");

/// What returns `&mut Self` and isn't a script: it says how a run is
/// measured rather than playing it, so a wrapper calls it on `harness()`.
const NOT_SCRIPTS: [(&str, &str); 6] = [
    ("keep_logs", "what the run keeps"),
    ("set_clock", "what times the frames"),
    ("set_scopes", "what tags allocations"),
    ("set_memory", "what counts the heap"),
    ("set_heap_snapshots", "what snapshots the heap"),
    ("set_present_hook", "what sees each frame presented"),
];

/// The modules of `harness.rs` with no script of their own.
const OTHER_MODULES: [&str; 4] = ["kept", "readers", "scripts", "text_sizes"];

/// The names of the `pub fn`s of `source` that return `&mut Self`.
fn chaining(source: &str) -> Vec<&str> {
    source
        .split("pub fn ")
        .skip(1)
        .filter_map(|after| {
            let signature = after.split_once('{')?.0;
            let name = signature.split(['(', '<']).next()?;
            signature
                .trim_end()
                .ends_with("-> &mut Self")
                .then_some(name)
        })
        .collect()
}

#[test]
fn every_script_of_the_harness_is_one_of_the_trait() {
    let scripts: Vec<&str> = [HARNESS, POINTER].into_iter().flat_map(chaining).collect();
    assert!(scripts.len() > 30, "{scripts:?}");
    let missing: Vec<&str> = scripts
        .iter()
        .copied()
        .filter(|name| !NOT_SCRIPTS.iter().any(|(other, _)| other == name))
        .filter(|name| !TRAIT.contains(&format!("    fn {name}(&mut self")))
        .collect();
    assert!(
        missing.is_empty(),
        "add to `Scripts`, or to NOT_SCRIPTS with why: {missing:?}"
    );
    for (name, why) in NOT_SCRIPTS {
        assert!(scripts.contains(&name), "`{name}` ({why}) is gone");
    }
}

#[test]
fn every_module_of_the_harness_is_read_or_has_no_script() {
    let modules = HARNESS
        .lines()
        .filter_map(|line| line.strip_prefix("mod ")?.strip_suffix(';'));
    for module in modules {
        assert!(
            module == "pointer" || OTHER_MODULES.contains(&module),
            "read `harness/{module}.rs` here for scripts, or list it"
        );
    }
}

#[test]
fn a_script_is_told_from_the_other_methods() {
    let source = "pub fn a(&mut self) -> &mut Self {} pub fn b(&self) -> u32 {} \
                  pub fn c(\n x: u32,\n) -> &mut Self\n{}";
    assert_eq!(chaining(source), ["a", "c"]);
}
