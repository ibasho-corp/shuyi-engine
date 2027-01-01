use super::*;
use crate::skills::{FILE, WITHOUT_EXAMPLES};

/// A folder for one test, empty.
fn game(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "shuyi-skills-install-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(SKILLS)).unwrap();
    dir
}

fn skill(name: &str, files: &[(&str, &str)]) -> Skill {
    Skill {
        name: name.to_owned(),
        files: files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
            .collect(),
    }
}

/// Two plain skills with examples and a module's.
fn pack() -> Pack {
    Pack::new(vec![
        skill(
            "shuyi-a",
            &[
                (FILE, "a, see [the example](example.ron)\n"),
                ("example.ron", "()\n"),
            ],
        ),
        skill("shuyi-b", &[(FILE, "b\n"), ("example/files/x.ron", "x\n")]),
        skill("shuyi-net", &[(FILE, "net\n")]),
    ])
}

fn catalog() -> Catalog {
    Catalog::embedded().unwrap()
}

fn put(game: &Path, path: &str, text: &str) {
    let to = game.join(SKILLS).join(path);
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::write(to, text).unwrap();
}

fn read(game: &Path, path: &str) -> Option<String> {
    fs::read_to_string(game.join(SKILLS).join(path)).ok()
}

fn names(game: &Path) -> Vec<String> {
    wanted(&pack(), &catalog(), game)
        .iter()
        .map(|s| s.name.clone())
        .collect()
}

#[test]
fn a_modules_skill_is_wanted_only_when_it_is_on_or_already_there() {
    let dir = game("module");
    assert_eq!(names(&dir), ["shuyi-a", "shuyi-b"]);
    let manifest = |features: &str| {
        format!("[workspace.dependencies]\nshuyi = {{ path = \"x\", features = [{features}] }}\n")
    };
    fs::write(dir.join("Cargo.toml"), manifest("")).unwrap();
    assert_eq!(names(&dir), ["shuyi-a", "shuyi-b"]);
    fs::write(dir.join("Cargo.toml"), manifest("\"net\"")).unwrap();
    assert_eq!(names(&dir), ["shuyi-a", "shuyi-b", "shuyi-net"]);
    fs::write(dir.join("Cargo.toml"), manifest("")).unwrap();
    put(&dir, "shuyi-net/SKILL.md", "old");
    assert_eq!(names(&dir), ["shuyi-a", "shuyi-b", "shuyi-net"]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn write_then_check_passes_and_each_difference_is_named() {
    let dir = game("differences");
    let missing = problems(&dir, &pack(), &catalog());
    assert_eq!(
        missing,
        [
            ".claude/skills/shuyi-a/SKILL.md: missing",
            ".claude/skills/shuyi-a/example.ron: missing",
            ".claude/skills/shuyi-b/SKILL.md: missing",
            ".claude/skills/shuyi-b/example/files/x.ron: missing",
        ]
    );
    put(&dir, "write-ticket/SKILL.md", "mine\r\n");
    let report = write(&dir, &pack(), &catalog()).unwrap();
    assert_eq!(
        report,
        "skills: wrote .claude/skills/shuyi-a/\nskills: wrote .claude/skills/shuyi-b/\n"
    );
    assert_eq!(problems(&dir, &pack(), &catalog()), Vec::<String>::new());

    put(&dir, "shuyi-a/SKILL.md", "edited\n");
    put(&dir, "shuyi-a/notes.md", "added\n");
    fs::remove_file(dir.join(SKILLS).join("shuyi-b/SKILL.md")).unwrap();
    put(&dir, "shuyi-gone/SKILL.md", "gone\n");
    assert_eq!(
        problems(&dir, &pack(), &catalog()),
        [
            ".claude/skills/shuyi-a/SKILL.md: not this shuyi's",
            ".claude/skills/shuyi-a/notes.md: not in this shuyi's pack",
            ".claude/skills/shuyi-b/SKILL.md: missing",
            ".claude/skills/shuyi-gone/: this shuyi's pack has no such skill",
        ]
    );
    let report = write(&dir, &pack(), &catalog()).unwrap();
    assert!(
        report.ends_with("skills: removed .claude/skills/shuyi-gone/\n"),
        "{report}"
    );
    assert_eq!(problems(&dir, &pack(), &catalog()), Vec::<String>::new());
    assert!(!dir.join(SKILLS).join("shuyi-gone").exists());
    assert_eq!(
        read(&dir, "write-ticket/SKILL.md").as_deref(),
        Some("mine\r\n")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn line_endings_are_no_difference_and_are_written_as_lf() {
    let dir = game("endings");
    write(&dir, &pack(), &catalog()).unwrap();
    put(&dir, "shuyi-b/SKILL.md", "b\r\n");
    assert_eq!(problems(&dir, &pack(), &catalog()), Vec::<String>::new());
    let crlf = Pack::new(vec![skill("shuyi-b", &[(FILE, "b\r\n")])]);
    write(&dir, &crlf, &catalog()).unwrap();
    assert_eq!(read(&dir, "shuyi-b/SKILL.md").as_deref(), Some("b\n"));
    fs::remove_dir_all(&dir).unwrap();
}

/// A game made without the examples: each case of the rule.
#[test]
fn a_game_without_examples_stays_without_them() {
    let dir = game("no-examples");
    for skill in &pack().skills {
        if skill.name == "shuyi-a" {
            for (path, bytes) in skill.without_examples().files {
                put(
                    &dir,
                    &format!("shuyi-a/{path}"),
                    std::str::from_utf8(&bytes).unwrap(),
                );
            }
        }
    }
    // `shuyi-b` is new to the game: it comes without its example too.
    write(&dir, &pack(), &catalog()).unwrap();
    assert!(
        read(&dir, "shuyi-a/SKILL.md")
            .unwrap()
            .contains(WITHOUT_EXAMPLES)
    );
    assert!(read(&dir, "shuyi-a/example.ron").is_none());
    assert!(
        read(&dir, "shuyi-b/SKILL.md")
            .unwrap()
            .contains(WITHOUT_EXAMPLES)
    );
    assert!(read(&dir, "shuyi-b/example/files/x.ron").is_none());
    assert_eq!(problems(&dir, &pack(), &catalog()), Vec::<String>::new());

    // A skill copied whole (`shuyi add`) that says nothing of its examples
    // and holds one is compared whole.
    put(&dir, "shuyi-b/SKILL.md", "b\n");
    put(&dir, "shuyi-b/example/files/x.ron", "x\n");
    assert_eq!(problems(&dir, &pack(), &catalog()), Vec::<String>::new());

    // A skill that says so is compared without them, though it holds one.
    put(&dir, "shuyi-a/example.ron", "()\n");
    assert_eq!(
        problems(&dir, &pack(), &catalog()),
        [".claude/skills/shuyi-a/example.ron: not in this shuyi's pack"]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_game_with_examples_gets_a_new_skill_whole() {
    let dir = game("examples");
    write(&dir, &pack(), &catalog()).unwrap();
    fs::remove_dir_all(dir.join(SKILLS).join("shuyi-a")).unwrap();
    write(&dir, &pack(), &catalog()).unwrap();
    assert_eq!(read(&dir, "shuyi-a/example.ron").as_deref(), Some("()\n"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_game_that_keeps_no_skills_is_left_alone() {
    let dir = game("no-skills");
    fs::remove_dir_all(dir.join(".claude")).unwrap();
    assert_eq!(
        write(&dir, &pack(), &catalog()).unwrap(),
        "skills: this game keeps no skills (.claude/skills isn't there): nothing to do\n"
    );
    assert_eq!(problems(&dir, &pack(), &catalog()), Vec::<String>::new());
    assert!(!dir.join(".claude").exists());
    assert_eq!(main(&dir, &[], "shuyi"), 0);
    assert_eq!(main(&dir, &["--check".to_owned()], "shuyi"), 0);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_command_exits_0_1_or_2() {
    let dir = game("exit");
    let check = ["--check".to_owned()];
    assert_eq!(main(&dir, &check, "shuyi"), 1);
    assert_eq!(main(&dir, &[], "shuyi"), 0);
    assert_eq!(main(&dir, &check, "shuyi"), 0);
    assert_eq!(main(&dir, &["--fast".to_owned()], "shuyi"), 2);
    fs::remove_dir_all(&dir).unwrap();
}
