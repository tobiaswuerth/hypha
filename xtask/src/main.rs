use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use xtask::gate::{run, spawn};

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut written = true;
    let passed = run(&arguments, &root, &mut spawn, &mut |line| {
        written &= writeln!(io::stdout(), "{line}").is_ok();
    });
    if passed && written {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
