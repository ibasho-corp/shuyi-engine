//! The logger `run` installs when the program set none: its lines reach
//! stdout. Run in a child of this test program, where no test set the
//! capturing logger first.

use std::process::Command;
use std::time::Duration;

use shuyi_net::room::testing::Dots;
use shuyi_server::{Server, ServerConfig};

/// Set in the child: it runs the server instead of the check.
const CHILD: &str = "SHUYI_SERVER_STDOUT_CHILD";

/// This test's full name, which the child runs alone.
const NAME: &str = "stdout::the_stdout_logger_writes_the_start_and_the_stop";

#[test]
fn the_stdout_logger_writes_the_start_and_the_stop() {
    if std::env::var_os(CHILD).is_some() {
        let config = ServerConfig::new().with_listen("127.0.0.1:0".parse().expect("an address"));
        let server = Server::bind(config, Dots).expect("binds");
        let stop = server.handle();
        let serving = std::thread::spawn(move || server.run());
        std::thread::sleep(Duration::from_millis(300));
        stop.shutdown();
        serving.join().expect("joined").expect("stops cleanly");
        return;
    }
    let exe = std::env::current_exe().expect("this program");
    let output = Command::new(exe)
        .args([NAME, "--exact", "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .expect("the child runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    // The test harness's own `test … ` may start the first line.
    assert!(stdout.contains("INFO listening on port "), "{stdout}");
    assert!(
        stdout.lines().any(|line| line == "INFO stopped"),
        "{stdout}"
    );
    // Only this crate's lines, and never an address.
    assert!(!stdout.contains("127.0.0.1"), "{stdout}");
}
