use std::cell::RefCell;

use super::*;

/// `git` naming `origin`, and `gh` answering a list and `event listen`.
struct Fake {
    list: Result<String, &'static str>,
    listen: (i32, &'static str),
    calls: RefCell<Vec<String>>,
}

impl Fake {
    fn new(list: &str) -> Self {
        Self {
            list: Ok(list.to_owned()),
            listen: (0, ""),
            calls: RefCell::default(),
        }
    }
}

fn ran(code: i32, stdout: &str, stderr: &str) -> Ran {
    Ran {
        ok: code == 0,
        code: Some(code),
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
    }
}

impl Runner for Fake {
    fn run(&self, _: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
        self.calls
            .borrow_mut()
            .push(format!("{program} {}", args.join(" ")));
        Ok(match (program, args) {
            ("git", ["remote", ..]) => ran(0, "https://github.com/o/r.git\n", ""),
            ("gh", ["pr", "list", ..]) => match &self.list {
                Ok(list) => ran(0, list, ""),
                Err(why) => ran(1, "", why),
            },
            ("gh", ["event", "listen", ..]) => ran(self.listen.0, "", self.listen.1),
            _ => ran(1, "", "not faked"),
        })
    }
}

fn pr(number: u64, state: &str, fork: bool) -> String {
    format!(
        r#"{{"url":"https://github.com/o/r/pull/{number}","state":"{state}","isCrossRepository":{fork}}}"#
    )
}

fn list(prs: &[String]) -> String {
    format!("[{}]", prs.join(","))
}

fn state(prs: &[String]) -> Result<&'static str, String> {
    pr_state(Path::new("."), "t1", &Fake::new(&list(prs)))
}

#[test]
fn each_state_is_one_word() {
    assert_eq!(state(&[]), Ok("none"));
    assert_eq!(state(&[pr(1, "OPEN", false)]), Ok("open"));
    assert_eq!(state(&[pr(1, "MERGED", false)]), Ok("merged"));
    assert_eq!(state(&[pr(1, "CLOSED", false)]), Ok("closed"));
}

#[test]
fn a_forks_branch_of_the_same_name_is_never_read() {
    assert_eq!(state(&[pr(2, "OPEN", true)]), Ok("none"));
    assert_eq!(
        state(&[pr(2, "OPEN", true), pr(1, "MERGED", false)]),
        Ok("merged")
    );
}

#[test]
fn the_open_one_is_read_before_a_newer_closed_one() {
    assert_eq!(
        state(&[pr(2, "CLOSED", false), pr(1, "OPEN", false)]),
        Ok("open")
    );
    assert_eq!(
        state(&[pr(2, "CLOSED", false), pr(1, "MERGED", false)]),
        Ok("closed")
    );
}

#[test]
fn a_gh_that_fails_is_an_error_with_why() {
    let mut fake = Fake::new("[]");
    fake.list = Err("not logged in");
    let why = pr_state(Path::new("."), "t1", &fake).unwrap_err();
    assert!(why.contains("not logged in"), "{why}");
}

#[test]
fn an_event_or_the_time_running_out_ends_the_wait() {
    for code in [0, LISTEN_TIMED_OUT] {
        let mut fake = Fake::new(&list(&[pr(7, "OPEN", false)]));
        fake.listen = (code, "");
        assert_eq!(pr_wait(Path::new("."), "t1", &fake), Ok(()));
        let calls = fake.calls.borrow();
        let listen = calls.last().map_or("", String::as_str);
        assert!(
            listen.contains("--resource https://github.com/o/r/pull/7"),
            "{listen}"
        );
        assert!(listen.contains("--timeout 900s"), "{listen}");
        for event in EVENTS {
            assert!(listen.contains(event), "{listen}");
        }
    }
}

#[test]
fn with_no_open_pull_request_nothing_is_listened_for() {
    for prs in [
        vec![],
        vec![pr(1, "MERGED", false)],
        vec![pr(2, "OPEN", true)],
    ] {
        let fake = Fake::new(&list(&prs));
        let why = pr_wait(Path::new("."), "t1", &fake).unwrap_err();
        assert!(why.contains("no open pull request"), "{why}");
        assert!(!fake.calls.borrow().iter().any(|c| c.contains("event")));
    }
}

#[test]
fn a_gh_that_cant_listen_is_an_error() {
    let mut fake = Fake::new(&list(&[pr(7, "OPEN", false)]));
    fake.listen = (1, "unknown command \"event\" for \"gh\"");
    let why = pr_wait(Path::new("."), "t1", &fake).unwrap_err();
    assert!(why.contains("unknown command"), "{why}");
}
