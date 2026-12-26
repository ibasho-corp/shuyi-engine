//! Every public type of shuyi-core that serde reads or writes describes
//! its shape too, under the `schema` feature (ticket 2175): a game hands
//! its state to the tools' `scene` answer through
//! `Scene::with_data<T: Serialize + JsonSchema>`, so one type of its state
//! without a schema keeps the whole state out.
//!
//! The check reads the crate's source, so it fails on a new type the day
//! it is added, not the day a game first puts it in its state.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The public serde types that have no schema, each with why.
const ALLOWED: &[(&str, &str)] = &[(
    "SaveHeader",
    "reads only a save's version, and has no `Serialize`: no state handed to      `Scene::with_data` (which serializes) can hold one",
)];

/// What one source file says of its public types.
#[derive(Default)]
struct Found {
    /// `pub struct` and `pub enum` items whose derives name `Serialize` or
    /// `Deserialize`.
    serde_derived: Vec<String>,
    /// `pub struct` and `pub enum` items that derive `JsonSchema`.
    schema_derived: BTreeSet<String>,
    /// Types with a hand-written `Serialize` or `Deserialize` impl.
    serde_impls: BTreeSet<String>,
    /// Types with a hand-written `JsonSchema` impl.
    schema_impls: BTreeSet<String>,
    /// Every `pub struct` and `pub enum` name.
    public: BTreeSet<String>,
}

/// The identifier at the start of `text`.
fn ident(text: &str) -> String {
    text.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// The type an `impl … <trait> for <Type>` line names, if it implements
/// `trait` (by its last path segment). The impl's generic parameters are
/// skipped first, so a bound (`impl<T: JsonSchema> Serialize for …`) is
/// never read as the trait.
fn implemented_for(line: &str, trait_name: &str) -> Option<String> {
    let mut rest = line.trim_start().strip_prefix("impl")?;
    if rest.starts_with('<') {
        let mut depth = 0_u32;
        let mut previous = ' ';
        let end = rest.char_indices().find_map(|(i, c)| {
            match c {
                '<' => depth += 1,
                // A bound's `->` (`F: Fn() -> u8`) closes nothing.
                '>' if previous != '-' => depth -= 1,
                _ => {}
            }
            previous = c;
            (depth == 0).then_some(i)
        })?;
        rest = &rest[end + 1..];
    } else if !rest.starts_with(' ') {
        return None;
    }
    let (path, ty) = rest.split_once(" for ")?;
    // The trait's path without its own generics (`serde::Deserialize<'de>`).
    let path = path.trim().split('<').next().unwrap_or("");
    let last = path.rsplit("::").next().unwrap_or("");
    (last == trait_name).then(|| ident(ty.trim_start()))
}

/// Reads one file's public types, their derives and the impls it holds.
fn scan(source: &str) -> Found {
    let mut found = Found::default();
    // The attributes above the current item, joined.
    let mut attributes = String::new();
    // How deep inside an attribute's brackets the reading is.
    let mut depth = 0_i32;
    for line in source.lines() {
        let trimmed = line.trim();
        for serde_trait in ["Serialize", "Deserialize"] {
            if let Some(ty) = implemented_for(trimmed, serde_trait) {
                found.serde_impls.insert(ty);
            }
        }
        if let Some(ty) = implemented_for(trimmed, "JsonSchema") {
            found.schema_impls.insert(ty);
        }
        if depth > 0 || trimmed.starts_with("#[") {
            attributes.push_str(trimmed);
            attributes.push(' ');
            depth += i32::try_from(trimmed.matches('[').count()).unwrap_or(0);
            depth -= i32::try_from(trimmed.matches(']').count()).unwrap_or(0);
            continue;
        }
        if trimmed.starts_with("///") || trimmed.starts_with("//") {
            continue;
        }
        let item = trimmed
            .strip_prefix("pub struct ")
            .or_else(|| trimmed.strip_prefix("pub enum "));
        if let Some(rest) = item {
            let name = ident(rest);
            let words: Vec<&str> = attributes
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .collect();
            if words
                .iter()
                .any(|w| *w == "Serialize" || *w == "Deserialize")
            {
                found.serde_derived.push(name.clone());
            }
            if words.contains(&"JsonSchema") {
                found.schema_derived.insert(name.clone());
            }
            found.public.insert(name);
        }
        attributes.clear();
    }
    found
}

/// Every `.rs` file under `dir`, outside the tests.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .map(|entry| {
            entry
                .unwrap_or_else(|e| panic!("in {}: {e}", dir.display()))
                .path()
        })
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "tests" {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") && name != "tests.rs" {
            out.push(path);
        }
    }
}

/// The public serde types of the source files under `dir` that have no
/// schema, as `file: Type`.
fn missing_schemas(dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    sources(dir, &mut files);
    let mut missing = Vec::new();
    for file in files {
        let source =
            fs::read_to_string(&file).unwrap_or_else(|e| panic!("reading {}: {e}", file.display()));
        let found = scan(&source);
        let shown = file.strip_prefix(dir).unwrap_or(&file).display();
        let mut serde_types = found.serde_derived.clone();
        serde_types.extend(
            found
                .serde_impls
                .iter()
                .filter(|ty| found.public.contains(*ty))
                .cloned(),
        );
        let mut seen = BTreeSet::new();
        for ty in serde_types {
            let has_schema = found.schema_derived.contains(&ty) || found.schema_impls.contains(&ty);
            if !has_schema && seen.insert(ty.clone()) {
                missing.push(format!("{shown}: {ty}"));
            }
        }
    }
    missing
}

#[test]
fn every_public_serde_type_of_the_core_has_a_schema() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let allowed: BTreeSet<&str> = ALLOWED.iter().map(|(ty, _)| *ty).collect();
    let all = missing_schemas(&src);
    for ty in &allowed {
        assert!(
            all.iter().any(|entry| entry.ends_with(&format!(": {ty}"))),
            "`{ty}` is in ALLOWED but is no public serde type without a schema now: \
             take it off the list"
        );
    }
    let missing: Vec<String> = all
        .into_iter()
        .filter(|entry| {
            let ty = entry.rsplit(": ").next().unwrap_or("");
            !allowed.contains(ty)
        })
        .collect();
    assert!(
        missing.is_empty(),
        "these public types of shuyi-core have serde but no JSON Schema, so a game \
         whose state holds one can't hand it to `Scene::with_data`. Add \
         `#[cfg_attr(feature = \"schema\", derive(schemars::JsonSchema))]`, or an \
         `impl JsonSchema` under `#[cfg(feature = \"schema\")]` beside a hand-written \
         serde impl, or a line in this test's ALLOWED saying why it can't have one:\n{}",
        missing.join("\n")
    );
}

#[test]
fn the_check_sees_a_derive_a_hand_impl_and_their_absence() {
    let source = r#"
/// Doc.
#[derive(
    Debug, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Shown(u8);

#[derive(Serialize)]
pub enum Bare { A }

pub struct ByHand(u64);
impl<T> Serialize for ByHand {}
impl<'de> serde::Deserialize<'de> for ByHand {}

pub struct Described(u64);
impl Serialize for Described {}
#[cfg(feature = "schema")]
impl<T: JsonSchema> schemars::JsonSchema for Described {}

pub struct Wrapper<T>(T);
impl<T: Serialize + JsonSchema> Serialize for Wrapper<T> {}

pub struct Called<F>(F);
impl<F: Fn() -> u8> Serialize for Called<F> {}

#[derive(Debug)]
pub struct Plain;
impl Serializer for &mut Plain {}
impl<T: JsonSchema> Display for Plain {}
"#;
    let found = scan(source);
    assert_eq!(found.serde_derived, ["Shown", "Bare"]);
    assert_eq!(found.schema_derived.iter().collect::<Vec<_>>(), ["Shown"]);
    assert_eq!(
        found.serde_impls.iter().collect::<Vec<_>>(),
        ["ByHand", "Called", "Described", "Wrapper"]
    );
    assert_eq!(found.schema_impls.iter().collect::<Vec<_>>(), ["Described"]);
}
