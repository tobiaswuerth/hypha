use std::env;
use std::path::Path;
use std::process::{Child, Command};

use hypha_web::Launcher;

const TERMINAL: &str = "HYPHA_TERMINAL";
const COMMAND: &str = "HYPHA_COMMAND";

#[cfg(windows)]
const OPENER: [&str; 9] = [
    "cmd",
    "/c",
    "start",
    "hypha {name}",
    "{hypha}",
    "run",
    "{name}",
    "--",
    "{command}",
];

#[cfg(target_os = "macos")]
const OPENER: [&str; 3] = [
    "osascript",
    "-e",
    "tell application \"Terminal\" to do script \"cd '{folder}' && '{hypha}' run {name} -- {command}\"",
];

#[cfg(all(unix, not(target_os = "macos")))]
const OPENER: [&str; 7] = [
    "x-terminal-emulator",
    "-e",
    "{hypha}",
    "run",
    "{name}",
    "--",
    "{command}",
];

pub fn launcher() -> Launcher {
    Launcher {
        terminal: words(TERMINAL, &OPENER),
        command: words(COMMAND, &[]),
        hypha: this(),
        spawn,
    }
}

fn words(variable: &str, standard: &[&str]) -> Vec<String> {
    let given = env::var(variable).ok().filter(|text| !text.trim().is_empty());
    given.map_or_else(
        || standard.iter().copied().map(str::to_owned).collect(),
        |text| text.split_whitespace().map(str::to_owned).collect(),
    )
}

pub fn this() -> String {
    env::current_exe().map_or(String::from("hypha"), |path| path.display().to_string())
}

pub fn started(argv: &[String], folder: &Path) -> Result<Child, String> {
    let program = argv.first().map_or("", String::as_str);
    let arguments = argv.get(1..).unwrap_or_default();
    Command::new(program)
        .args(arguments)
        .current_dir(folder)
        .spawn()
        .map_err(|error| error.to_string())
}

fn spawn(argv: &[String], folder: &Path) -> Result<(), String> {
    started(argv, folder).map(drop)
}
