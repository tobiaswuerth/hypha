mod fleet;
mod launch;
mod supervise;

use std::env;
use std::hash::{BuildHasher, RandomState};
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fleet::pulse;
use hypha_app::{CLI_LEASE_SECONDS, Call, MCP_LEASE_SECONDS, Setting, briefed, perform, supervise, work};
use hypha_cli::{Exit, Invocation, Message, answer, parse};
use hypha_mcp::serve;
use hypha_web::open;
use launch::launcher;
use supervise::Os;

const AGENT: &str = "HYPHA_AGENT";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args_os()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let message = match parse(&arguments) {
        Invocation::Say(message) => message,
        Invocation::Mcp => answer(serve(setting(MCP_LEASE_SECONDS), now, entropy).map(|()| "")),
        Invocation::Web(port) => {
            let opened = open(setting(CLI_LEASE_SECONDS).directory, port, now, entropy, launcher());
            answer(opened.and_then(|web| {
                announce(&format!(
                    "hypha web: open {} in your browser; stop it there or with Ctrl+C\n",
                    web.address()
                ));
                web.serve()
            }))
        }
        Invocation::Host(hosting) => {
            let checked = if hosting.command.is_empty() {
                Ok(())
            } else {
                briefed(&hosting.command)
            };
            let opened = checked.and_then(|()| {
                open(
                    setting(CLI_LEASE_SECONDS).directory,
                    hosting.port,
                    now,
                    entropy,
                    launcher(),
                )
            });
            answer(opened.and_then(|web| {
                announce(&format!(
                    "hypha serve: open {} in your browser; stop it there or with Ctrl+C\n",
                    web.address()
                ));
                match pulse(&hosting) {
                    Some(pulse) => web.pulsed(pulse),
                    None => web.serve(),
                }
            }))
        }
        Invocation::Supervise(name, command) => {
            answer(supervise(&setting(CLI_LEASE_SECONDS), &name, &command, &Os::default()))
        }
        Invocation::Work(name, task, command) => {
            let worked = work(
                &setting(CLI_LEASE_SECONDS),
                &name,
                task.as_deref(),
                &command,
                &Os::default(),
                entropy(),
            );
            answer(worked)
        }
        Invocation::Run(verb, given) => {
            let call = Call::new(setting(CLI_LEASE_SECONDS), now(), entropy(), given);
            answer(perform(verb, &call))
        }
    };
    say(&message)
}

fn announce(text: &str) {
    let mut out = io::stdout();
    let told = out.write_all(text.as_bytes()).and_then(|()| out.flush());
    drop(told);
}

fn setting(lease: i64) -> Setting {
    Setting {
        directory: env::current_dir().unwrap_or_default(),
        agent: env::var(AGENT).ok().filter(|name| !name.is_empty()),
        lease,
    }
}

fn since_epoch() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

fn now() -> i64 {
    i64::try_from(since_epoch().as_secs()).unwrap_or(i64::MAX)
}

fn entropy() -> u64 {
    RandomState::new().hash_one(since_epoch().as_nanos())
}

fn say(message: &Message) -> ExitCode {
    let text = message.text.as_bytes();
    let written = match message.exit {
        Exit::Answered => io::stdout().write_all(text),
        Exit::Failed | Exit::Refused => io::stderr().write_all(text),
    };
    let exit = if written.is_ok() { message.exit } else { Exit::Failed };
    ExitCode::from(exit.code())
}
