//! `docs/contract.md` and the README against the code (ticket 2017): the
//! example answer is one the contract writes, and every operation has its
//! row in the operations table and its name in the README.

use std::fs;
use std::path::{Path, PathBuf};

use shuyi_cli::contract::run::SceneOutput;
use shuyi_cli::contract::{Answer, Op, VERSION};

/// The repository's root: `crates/cli/../..`.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A file of the repository, with LF line endings.
fn read(path: &str) -> String {
    fs::read_to_string(root().join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

/// The lines of `text` after the line `heading`, up to the next `## `.
fn section<'a>(text: &'a str, heading: &str) -> Vec<&'a str> {
    text.lines()
        .skip_while(|l| *l != heading)
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .collect()
}

/// The first fenced `json` block under `## The answer`.
fn example_answer(contract: &str) -> String {
    section(contract, "## The answer")
        .into_iter()
        .skip_while(|l| *l != "```json")
        .skip(1)
        .take_while(|l| *l != "```")
        .collect::<Vec<_>>()
        .join("\n")
}

/// The first word inside a line's first backticks.
fn first_name(line: &str) -> Option<&str> {
    line.split('`').nth(1)?.split_whitespace().next()
}

#[test]
fn the_example_answer_is_one_the_contract_writes() {
    let json = example_answer(&read("docs/contract.md"));
    assert!(
        !json.is_empty(),
        "docs/contract.md has no ```json block under `## The answer`: put the example answer there"
    );
    let answer: Answer<SceneOutput> = serde_json::from_str(&json).unwrap_or_else(|e| {
        panic!(
            "docs/contract.md's example answer is not an `Answer<SceneOutput>` ({e}): change \
             the example to what `shuyi scene --json` writes"
        )
    });
    let written: serde_json::Value = serde_json::to_value(&answer).unwrap();
    let shown: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(
        written == shown,
        "docs/contract.md's example answer leaves out a field the contract writes: show every \
         field, as in {written}"
    );
    assert_eq!(
        answer.op,
        Op::Scene,
        "docs/contract.md's example answer is a `scene` answer: set its `op` to \"scene\""
    );
    assert_eq!(
        answer.contract, VERSION,
        "docs/contract.md's example answer shows contract {}: set it to {VERSION}, \
         contract::VERSION",
        answer.contract
    );
}

#[test]
fn every_operation_has_its_row_in_the_operations_table() {
    let contract = read("docs/contract.md");
    let rows: Vec<&str> = section(&contract, "## The operations")
        .into_iter()
        .filter(|l| l.starts_with("| `"))
        .filter_map(first_name)
        .collect();
    for &op in Op::ALL {
        assert!(
            rows.contains(&op.name()),
            "docs/contract.md's table under `## The operations` has no row for `{}`: add one",
            op.name()
        );
    }
    for &row in &rows {
        assert!(
            row == "schema" || Op::named(row).is_some(),
            "docs/contract.md's table under `## The operations` has a row for `{row}`, which is \
             no operation: remove it, or add the operation to `Op`"
        );
    }
    let problems = operations_index_problems(&contract);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The most words a `Does` cell of *The operations* holds.
const DOES_WORDS: usize = 30;

/// What is wrong with *The operations* as an index of `## Each operation`:
/// a row whose `Op` cell isn't a bare name, whose `Does` cell passes
/// [`DOES_WORDS`] or doesn't end with a link to the op's section, and an op
/// (of [`Op::ALL`], or a row) with no `` ### `<op>` `` heading there, or one
/// out of the table's order.
fn operations_index_problems(contract: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let rows: Vec<Vec<&str>> = section(contract, "## The operations")
        .into_iter()
        .filter(|l| l.starts_with("| `"))
        .map(|l| l.trim_matches('|').split(" | ").map(str::trim).collect())
        .collect();
    let headings: Vec<&str> = section(contract, "## Each operation")
        .into_iter()
        .filter_map(|l| l.strip_prefix("### `")?.strip_suffix('`'))
        .collect();
    let mut names = Vec::new();
    for row in &rows {
        let [op, does, ..] = row.as_slice() else {
            problems.push(format!(
                "a row of `## The operations` has too few cells: {row:?}"
            ));
            continue;
        };
        let name = op.trim_matches('`');
        names.push(name);
        if op.len() != name.len() + 2 || name.contains(' ') {
            problems.push(format!(
                "the row of `{name}` names more than the op in its `Op` cell ({op}): write the \
                 bare name, and its usage in its section"
            ));
        }
        let words = does.split_whitespace().count();
        if words > DOES_WORDS {
            problems.push(format!(
                "the row of `{name}` says {words} words in its `Does` cell, more than \
                 {DOES_WORDS}: keep one sentence there, and move the rest to its section"
            ));
        }
        // `… ([more](#bake)).`: the link, then at most a `)` and a `.`.
        let anchor = format!("(#{name})");
        let end = does.strip_suffix('.').unwrap_or(does);
        let end = end
            .strip_suffix(')')
            .filter(|e| e.ends_with(')'))
            .unwrap_or(end);
        if !end.ends_with(&format!("]{anchor}")) {
            problems.push(format!(
                "the row of `{name}`'s `Does` cell doesn't end with a link to its section \
                 (`[…]{anchor}`): end it with one"
            ));
        }
    }
    let mut ops: Vec<&str> = Op::ALL.iter().map(|op| op.name()).collect();
    for &name in &names {
        if !ops.contains(&name) {
            ops.push(name);
        }
    }
    for op in ops {
        if !headings.contains(&op) {
            problems.push(format!(
                "docs/contract.md has no `### `{op}`` under `## Each operation`: add it"
            ));
        }
    }
    let in_table: Vec<&str> = headings
        .iter()
        .copied()
        .filter(|h| names.contains(h))
        .collect();
    if in_table != names {
        problems.push(format!(
            "`## Each operation` has its sections in the order {in_table:?}, and the table its \
             rows in {names:?}: put them in the table's order"
        ));
    }
    problems
}

#[test]
fn the_operations_index_finds_a_long_row_a_missing_section_and_a_bad_order() {
    let good = "## The operations\n\n| Op | Does | Needs |\n| -- | ---- | ----- |\n\
                | `bake` | Bakes a pack ([more](#bake)). | the game |\n\
                | `check` | Checks ([more](#check)). | the game |\n\n\
                ## Each operation\n\n### `bake`\n\n### `check`\n\n## The answer\n";
    let problems = operations_index_problems(good);
    assert!(
        problems
            .iter()
            .all(|p| !p.contains("`bake`") && !p.contains("`check`")),
        "{problems:?}"
    );
    let long = good.replace("Bakes a pack", &"word ".repeat(30));
    assert!(
        operations_index_problems(&long)
            .iter()
            .any(|p| p.contains("31 words"))
    );
    let unlinked = good.replace("([more](#bake))", "");
    assert!(
        operations_index_problems(&unlinked)
            .iter()
            .any(|p| p.contains("doesn't end"))
    );
    let missing = good.replace("### `check`\n", "");
    assert!(
        operations_index_problems(&missing)
            .iter()
            .any(|p| p.contains("no `### `check``"))
    );
    let swapped = good
        .replace("### `bake`", "### `tmp`")
        .replace("### `check`", "### `bake`")
        .replace("### `tmp`", "### `check`");
    assert!(
        operations_index_problems(&swapped)
            .iter()
            .any(|p| p.contains("order"))
    );
    let usage = good.replace("| `bake` |", "| `bake [--out]` |");
    assert!(
        operations_index_problems(&usage)
            .iter()
            .any(|p| p.contains("bare name"))
    );
}

#[test]
fn the_readme_names_every_operation() {
    let readme = read("README.md");
    let row = readme
        .lines()
        .find(|l| l.starts_with("| `shuyi-cli`"))
        .expect("README.md has no `shuyi-cli` row in its crates table");
    for &op in Op::ALL {
        assert!(
            row.contains(&format!("`{}`", op.name())),
            "README.md's `shuyi-cli` row doesn't name the operation `{}`: add it to the list",
            op.name()
        );
    }
}
