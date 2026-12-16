//! `cargo xtask sound-parity` in the light build (`cargo xtask-process`,
//! ticket 3963): `give-up` alone, which needs nothing of the engine. Every
//! other stage reads `shuyi-sound`: `main.rs` refuses it before it gets
//! here, as `usage.txt` marks it `| engine`.

mod give_up;

use std::path::Path;
use std::process::ExitCode;

/// `cargo xtask sound-parity give-up [--apply]`, as the full build runs it.
pub(crate) fn command(root: &Path, args: &[String]) -> ExitCode {
    let apply = match args {
        [give_up] if give_up == "give-up" => false,
        [give_up, flag] if give_up == "give-up" && flag == "--apply" => true,
        _ => return crate::usage_error(crate::DONT_FIT),
    };
    crate::report("sound-parity", &give_up::run(root, apply), &[])
}
