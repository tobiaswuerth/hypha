use crate::ago::since;
use crate::values::Run;

pub const RUN_SECONDS: i64 = 30;

#[must_use]
pub fn running(name: &str, command: &str) -> String {
    format!("running {name}: {command} (hypha stop {name} ends it)\n")
}

#[must_use]
pub fn busy(run: &Run, now: i64) -> String {
    format!(
        "{name} runs already: {}, started {}: hypha stop {name} ends it, or pick another name",
        run.command,
        since(run.started_at, now),
        name = run.name
    )
}

#[must_use]
pub fn asked(name: &str) -> String {
    format!("asked {name}'s run to stop: hypha run ends its command within seconds\n")
}

#[must_use]
pub fn absent(name: &str) -> String {
    format!("no run of {name}: hypha run {name} -- <command> starts one")
}

#[must_use]
pub fn ended(name: &str, code: Option<i32>) -> String {
    let how = code.map_or_else(|| "by a signal".to_owned(), |code| format!("with exit code {code}"));
    format!("{name} ended {how}\n")
}

#[must_use]
pub fn stopped(name: &str) -> String {
    format!("stopped {name}: hypha stop ended its command\n")
}
