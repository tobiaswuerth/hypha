use crate::ago::since;
use crate::values::Run;

pub const RUN_SECONDS: i64 = 30;
pub const LOST_AFTER_SECONDS: i64 = 60;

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
    format!("asked {name}'s run to stop: its command ends within seconds\n")
}

#[must_use]
pub fn absent(name: &str) -> String {
    format!("no run of {name}: hypha status lists the agents that run")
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

#[must_use]
pub fn out_of_time(name: &str, minutes: u32) -> String {
    format!("{name} ran out of its {minutes} min: Hypha ended its command and every process it started\n")
}

#[must_use]
pub fn deadline(started_at: i64, minutes: u32) -> i64 {
    started_at.saturating_add(i64::from(minutes).saturating_mul(60))
}

#[must_use]
pub fn clock(started_at: i64, minutes: u32, now: i64) -> String {
    let total = i64::from(minutes).saturating_mul(60);
    let left = deadline(started_at, minutes).saturating_sub(now).max(0);
    if left.saturating_mul(5) > total {
        let whole = left.saturating_add(59) / 60;
        return format!("TIME LEFT  {whole} of {minutes} min\n");
    }
    format!("TIME LEFT  {left} s of {minutes} min: end now as your brief says, with what you have\n")
}
