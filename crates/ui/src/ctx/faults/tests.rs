use super::*;

use crate::text::Label;
use crate::toy::ctx;

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

fn unfilled(source: TextSource, placeholder: &str, given: &[&str]) -> TextFault {
    TextFault::Unfilled {
        source,
        placeholder: placeholder.to_owned(),
        given: names(given),
    }
}

fn no_number(text: &str, given: &[&str]) -> TextFault {
    TextFault::PluralWithNoNumber {
        source: TextSource::Text(text.to_owned()),
        placeholder: "n".to_owned(),
        given: names(given),
    }
}

const KEYS: &str = "{n, plural, one {# key} other {# keys}}";

#[test]
fn every_text_call_collects_a_missing_key_once_and_shows_it() {
    let mut c = ctx();
    c.collect_text_faults();
    assert_eq!(c.text("home.a"), "home.a");
    assert_eq!(c.text("home.a"), "home.a");
    assert_eq!(c.text_with("home.b", &[("n", &1)]), "home.b");
    assert_eq!(
        c.label(&Label::Key {
            key: "home.c".into(),
            args: Vec::new(),
        }),
        "home.c"
    );
    assert_eq!(c.text_styled_with_spans("home.d", &[]).plain(), "home.d");
    let keys: Vec<TextFault> = ["home.a", "home.b", "home.c", "home.d"]
        .map(|key| TextFault::MissingKey { key: key.into() })
        .to_vec();
    assert_eq!(c.take_text_faults(), keys);
    // Taken, and it collects on.
    assert_eq!(c.take_text_faults(), Vec::new());
    let _ = c.text("home.a");
    assert_eq!(c.take_text_faults().len(), 1);
}

#[test]
fn a_placeholder_nothing_fills_is_collected_with_the_names_passed() {
    let mut c = ctx();
    c.collect_text_faults();
    let drawn = c.text_with("home.greeting", &[("count", &2)]);
    assert_eq!(drawn, "Hello, {name}");
    assert_eq!(
        c.take_text_faults(),
        [unfilled(
            TextSource::Key("home.greeting".into()),
            "name",
            &["count"]
        )]
    );
    // What the arguments, `device`, `target` or a key's name fill is none.
    let filled = c.text_with("home.greeting", &[("name", &"Ann")]);
    assert_eq!(filled, "Hello, Ann");
    let _ = c.fill_text("{device} {target} {Confirm}", "en", &[]);
    assert_eq!(c.take_text_faults(), Vec::new());
    let _ = c.fill_text("{Nope}!", "en", &[]);
    assert_eq!(
        c.take_text_faults(),
        [unfilled(TextSource::Text("{Nope}!".into()), "Nope", &[])]
    );
}

#[test]
fn a_plural_with_no_number_is_collected() {
    let mut c = ctx();
    c.collect_text_faults();
    assert_eq!(c.fill_text(KEYS, "en", &[("n", &"1")]), "1 keys");
    assert_eq!(c.take_text_faults(), [no_number(KEYS, &["n"])]);
    // No value: the fault is the plural's alone, not an unfilled `#` too.
    assert_eq!(c.fill_text(KEYS, "en", &[("m", &1)]), "{n} keys");
    assert_eq!(c.take_text_faults(), [no_number(KEYS, &["m"])]);
}

#[test]
fn a_plural_given_a_number_is_no_fault() {
    let mut c = ctx();
    c.collect_text_faults();
    assert_eq!(c.fill_text(KEYS, "en", &[("n", &1)]), "1 key");
    // A number past an `i64` is lent as text by design.
    let big = u64::MAX;
    let drawn = c.fill_text(KEYS, "en", &[("n", &big)]);
    assert_eq!(drawn, format!("{big} keys"));
    assert_eq!(c.take_text_faults(), Vec::new());
}

#[test]
fn nothing_is_collected_until_asked_and_the_text_is_the_same() {
    let mut off = ctx();
    let mut on = ctx();
    on.collect_text_faults();
    let args: &[(&str, &dyn ToArg)] = &[("n", &"1")];
    for text in [KEYS, "{who} {Confirm}", "plain"] {
        assert_eq!(
            off.fill_text(text, "en", args),
            on.fill_text(text, "en", args)
        );
    }
    assert_eq!(off.take_text_faults(), Vec::new());
    assert!(!on.take_text_faults().is_empty());
}

#[test]
fn the_missing_key_message_is_written_once() {
    // Guard: every text call goes through `check_key`.
    fn sources(dir: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("a folder") {
            let path = entry.expect("an entry").path();
            let name = path
                .file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned();
            if path.is_dir() && name != "tests" {
                sources(&path, found);
            } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
                found.push(std::fs::read_to_string(&path).expect("a source"));
            }
        }
    }
    let mut found = Vec::new();
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    sources(&src, &mut found);
    let message = "text key not in the source text";
    let times: usize = found.iter().map(|text| text.matches(message).count()).sum();
    assert_eq!(times, 1);
}
