pub const WORKER: &str = "w";
pub const WORK: &str = "work";
pub const AFTER: &str = "--";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub workers: usize,
    pub runs: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub live: Vec<String>,
    pub ready: usize,
    pub plannable: bool,
    pub spent: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tick {
    Start(Vec<String>),
    Rest,
    Paused,
}

#[must_use]
pub fn slots(workers: usize) -> Vec<String> {
    (1..=workers).map(|number| format!("{WORKER}{number}")).collect()
}

#[must_use]
pub fn schedule(picture: &Picture, limits: &Limits) -> Tick {
    let demand = picture.ready + usize::from(picture.plannable);
    let left = limits.runs.saturating_sub(picture.spent);
    if demand > 0 && left == 0 {
        return Tick::Paused;
    }
    let free: Vec<String> = slots(limits.workers)
        .into_iter()
        .filter(|name| !picture.live.contains(name))
        .take(demand.min(left))
        .collect();
    if free.is_empty() {
        return Tick::Rest;
    }
    Tick::Start(free)
}

#[must_use]
pub fn worker(hypha: &str, name: &str, command: &[String]) -> Vec<String> {
    let head = [hypha, WORK, name, AFTER].map(str::to_owned);
    head.into_iter().chain(command.iter().cloned()).collect()
}

#[must_use]
pub fn started(names: &[String]) -> String {
    format!("hypha serve: started {}\n", names.join(", "))
}

#[must_use]
pub fn paused(limits: &Limits) -> String {
    format!(
        "hypha serve: paused after {} runs, with work left: stop it and start hypha serve again to go on, with --runs \
         for more\n",
        limits.runs
    )
}

#[must_use]
pub fn failed(message: &str) -> String {
    format!("hypha serve: {message}\n")
}

#[must_use]
pub fn unstarted(name: &str, error: &str) -> String {
    format!("hypha serve: {name} did not start: {error}\n")
}
