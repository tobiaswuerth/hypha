use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use xtask::gate::{Machine, capture, run, spawn};

const HOMES: [&str; 2] = ["USERPROFILE", "HOME"];

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let machine = Machine {
        home: HOMES.iter().find_map(|name| env::var(name).ok()).unwrap_or_default(),
        variables: env::vars_os()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.to_string_lossy().into_owned(),
                )
            })
            .collect(),
    };
    let mut written = true;
    let passed = run(&arguments, &root, &machine, &mut spawn, &mut capture, &mut |line| {
        written &= writeln!(io::stdout(), "{line}").is_ok();
    });
    if passed && written {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
