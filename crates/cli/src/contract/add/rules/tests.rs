//! What the games `new` makes don't reach: the other places an engine can
//! come from, and the games `add rules` can't write into.

use super::*;

fn doc(text: &str) -> DocumentMut {
    text.parse().unwrap_or_else(|e| panic!("{e}"))
}

fn from(shuyi: &str) -> String {
    let root = doc(&format!("shuyi = {shuyi}\n"));
    let shuyi = root.get("shuyi").expect("the entry");
    engine_crate(shuyi, "core").map_or_default(|item| item.to_string().trim().to_owned())
}

#[test]
fn the_engines_crates_come_from_where_shuyi_does() {
    assert_eq!(from("\"0.1.0\""), "{ version = \"0.1.0\" }");
    assert_eq!(
        from("{ git = \"https://e/engine\", rev = \"abc\", features = [\"physics\"] }"),
        "{ git = \"https://e/engine\", rev = \"abc\" }"
    );
    assert_eq!(
        from("{ path = \"../engine/crates/shuyi\" }"),
        "{ path = \"../engine/crates/core\" }"
    );
    assert_eq!(from("{ workspace = true }"), "");
}

#[test]
fn a_manifest_it_cant_write_into_is_refused() {
    let refusal = |result: Result<String, Failure>| result.expect_err("refused").1;
    let workspace_of = |text: &str| refusal(workspace(doc(text), ""));
    let start = "[workspace]\nmembers = [\"crates/*\"]\n[workspace.package]\n[workspace.lints]\n";
    assert!(workspace_of(start).contains("has no `shuyi`"));
    assert!(workspace_of("[package]\nname = \"one\"\n").contains("no crates/game"));
    let taken = "[dependencies]\nrules = \"1\"\n";
    assert!(refusal(game_crate(doc(taken), "g-rules")).contains("already has a dependency"));
    let odd = "dependencies = 1\n";
    assert!(refusal(game_crate(doc(odd), "g-rules")).contains("is no table"));
}

#[test]
fn a_game_crate_without_tools_only_gains_the_dependency() {
    let edited = game_crate(doc("[package]\nname = \"g\"\n"), "g-rules").expect("edited");
    assert!(edited.contains("rules = { package = \"g-rules\", path = \"../rules\" }"));
    assert!(!edited.contains("schema"));
}

#[test]
fn the_library_names_the_rules_before_its_first_item() {
    let edited = named("//! Docs.\n#![forbid(unsafe_code)]\n\n/// A module.\npub mod a;\n");
    assert_eq!(
        edited,
        format!("//! Docs.\n#![forbid(unsafe_code)]\n\n{NAMED}\n/// A module.\npub mod a;\n")
    );
    assert_eq!(named("//! Docs.\n"), format!("//! Docs.\n\n{NAMED}"));
    assert_eq!(named(""), NAMED);
}
