mod fleet;
mod launch;
mod listing;
mod proving;
mod supervise;

use std::env;
use std::hash::{BuildHasher, RandomState};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fleet::pulse;
use hypha_app::{
    CLI_LEASE_SECONDS, Call, Failure, MCP_LEASE_SECONDS, Order, SERVE, Setting, WORK, enlist, outside, perform,
    snapshot, work,
};
use hypha_cli::{Exit, Hosting, Invocation, Message, answer, parse};
use hypha_mcp::serve;
use hypha_web::open;
use launch::this;
use listing::listed;
use supervise::Os;

const AGENT: &str = "HYPHA_AGENT";
const ROLE: &str = "HYPHA_ROLE";
const HOME: &str = "HYPHA_HOME";
#[cfg(windows)]
const USER: &str = "USERPROFILE";
#[cfg(not(windows))]
const USER: &str = "HOME";
const PROJECTS: &str = "projects";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args_os()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let message = match parse(&arguments) {
        Invocation::Say(message) => message,
        Invocation::Mcp => answer(serve(setting(MCP_LEASE_SECONDS), now, entropy).map(|()| "")),
        Invocation::Host(hosting) => answer(hosted(&hosting)),
        Invocation::Work(name, task, command) => {
            let order = Order {
                name,
                task,
                command,
                hypha: this(),
                entropy: entropy(),
            };
            let human = setting(CLI_LEASE_SECONDS);
            answer(outside(&human, WORK).and_then(|()| work(&human, &order, &Os::default())))
        }
        Invocation::Run(verb, given) => {
            let call = Call::new(setting(CLI_LEASE_SECONDS), now(), entropy(), given);
            answer(perform(verb, &call))
        }
    };
    say(&message)
}

fn hosted(hosting: &Hosting) -> Result<String, Failure> {
    let human = setting(CLI_LEASE_SECONDS);
    outside(&human, SERVE)?;
    let registry = registry();
    if let Ok(seen) = snapshot(&human.directory, now()) {
        enlist(&registry, &seen.project)?;
    }
    let web = open(human.directory, registry.clone(), hosting.port, now, entropy, listed)?;
    announce(&format!(
        "hypha serve: open {} in your browser; stop it there or with Ctrl+C\n",
        web.address()
    ));
    web.pulsed(pulse(hosting, registry))
}

fn home() -> PathBuf {
    let given = env::var_os(HOME).map(PathBuf::from);
    let usual = env::var_os(USER).map(|home| PathBuf::from(home).join(".config").join("hypha"));
    given.or(usual).unwrap_or_default()
}

fn registry() -> PathBuf {
    home().join(PROJECTS)
}

fn announce(text: &str) {
    let mut out = io::stdout();
    let told = out.write_all(text.as_bytes()).and_then(|()| out.flush());
    drop(told);
}

fn setting(lease: i64) -> Setting {
    let named = |variable: &str| env::var(variable).ok().filter(|value| !value.is_empty());
    Setting {
        directory: env::current_dir().unwrap_or_default(),
        agent: named(AGENT),
        role: named(ROLE),
        lease,
        home: home(),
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
