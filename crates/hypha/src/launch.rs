use std::env;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use crate::{AGENT, ROLE};

pub fn this() -> String {
    env::current_exe().map_or(String::from("hypha"), |path| path.display().to_string())
}

pub fn started(argv: &[String], folder: &Path) -> Result<Child, String> {
    let program = argv.first().map_or("", String::as_str);
    let arguments = argv.get(1..).unwrap_or_default();
    Command::new(program)
        .args(arguments)
        .current_dir(folder)
        .env_remove(AGENT)
        .env_remove(ROLE)
        .stdin(Stdio::null())
        .spawn()
        .map_err(told())
}

pub fn told<Error: ToString>() -> impl Fn(Error) -> String {
    |error| error.to_string()
}
