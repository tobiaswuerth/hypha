use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use hypha_app::Setting;
use hypha_cli::{Invocation, Message, answer, parse};

const AGENT: &str = "HYPHA_AGENT";
const SYNCED: [&str; 3] = ["OneDrive", "OneDriveCommercial", "OneDriveConsumer"];

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args_os()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let message = match parse(&arguments) {
        Invocation::Say(message) => message,
        Invocation::Serve => answer(hypha_mcp::serve(setting()).map(|()| "")),
        Invocation::Run(verb) => answer((verb.run)(&setting())),
    };
    say(&message)
}

fn setting() -> Setting {
    Setting {
        directory: env::current_dir().unwrap_or_default(),
        agent: env::var(AGENT).ok().filter(|name| !name.is_empty()),
        synced: SYNCED.iter().filter_map(|name| env::var(name).ok()).collect(),
    }
}

fn say(message: &Message) -> ExitCode {
    let text = message.text.as_bytes();
    let written = if message.failed {
        io::stderr().write_all(text)
    } else {
        io::stdout().write_all(text)
    };
    if message.failed || written.is_err() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
