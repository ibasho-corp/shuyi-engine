use serde_json::Value;

use super::*;

#[test]
fn what_is_and_has_and_holds_compare() {
    let answer: Value = serde_json::from_str(
        r#"{"ok": true, "result": {"name": "title", "frames": 2, "quit": false,
            "scene": null, "files": ["AGENTS.md", "shuyi.ron"], "text": "a long line"}}"#,
    )
    .unwrap();
    let is = |p: &str, v: &str| holds(&answer, &Expect::Is(p.to_owned(), v.to_owned()));
    assert_eq!(is("/result/name", "title"), Ok(()));
    assert_eq!(is("/result/frames", "2"), Ok(()));
    assert_eq!(is("/result/quit", "false"), Ok(()));
    assert_eq!(is("/result/scene", "null"), Ok(()));
    assert_eq!(
        is("/result/name", "\"title\""),
        Err("/result/name is \"title\", not \"title\"".to_owned())
    );
    assert_eq!(
        is("/result/nope", "1"),
        Err("no value at /result/nope".to_owned())
    );
    let has = |p: &str| holds(&answer, &Expect::Has(p.to_owned()));
    assert_eq!(has("/result/files"), Ok(()));
    assert_eq!(
        has("/result/scene"),
        Err("/result/scene is null".to_owned())
    );
    let exists = |p: &str| holds(&answer, &Expect::Exists(p.to_owned()));
    assert_eq!(exists("/result/scene"), Ok(()));
    assert_eq!(
        exists("/result/nope"),
        Err("no value at /result/nope".to_owned())
    );
    let held = |p: &str, v: &str| holds(&answer, &Expect::Holds(p.to_owned(), v.to_owned()));
    assert_eq!(held("/result/files", "shuyi.ron"), Ok(()));
    assert_eq!(held("/result/text", "long"), Ok(()));
    assert_eq!(
        held("/result/text", "short"),
        Err(r#"/result/text doesn't hold short: it is "a long line""#.to_owned())
    );
    assert_eq!(
        held("/result/files", "README.md"),
        Err(r#"/result/files doesn't hold README.md: it is ["AGENTS.md","shuyi.ron"]"#.to_owned())
    );
    assert_eq!(
        held("/result/frames", "2"),
        Err("/result/frames is no array or string to hold 2: it is 2".to_owned())
    );
}

#[test]
fn an_expectation_reads_from_ron_and_is_written_back_as_it_reads() {
    let read: Vec<Expect> = ron::from_str(
        r#"[Is("/over", "true"), Has("/scene"), Exists("/x"), Holds("/frame", "Game over")]"#,
    )
    .unwrap();
    let written: Vec<String> = read.iter().map(ToString::to_string).collect();
    assert_eq!(
        written,
        [
            r#"Is("/over", "true")"#,
            r#"Has("/scene")"#,
            r#"Exists("/x")"#,
            r#"Holds("/frame", "Game over")"#,
        ]
    );
    let words: Vec<String> = read.iter().map(Expect::words).collect();
    assert_eq!(
        words,
        [
            "/over is true",
            "/scene has a value",
            "/x exists",
            "/frame holds Game over",
        ]
    );
    assert_eq!(read[3].pointer(), "/frame");
}
