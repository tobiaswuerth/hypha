use crate::answers::{Code, Failure};

pub const PROVER: &str = "hypha";
pub const MOST_COMMAND_CHARS: usize = 500;
pub const MOST_SAID_CHARS: usize = 600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    pub goal: String,
    pub command: String,
    pub seq: i64,
    pub at: i64,
    pub passed: bool,
    pub said: String,
}

impl Proof {
    #[must_use]
    pub fn new(goal: &str, command: &str) -> Self {
        Self {
            goal: goal.to_owned(),
            command: command.to_owned(),
            seq: 0,
            at: 0,
            passed: false,
            said: String::new(),
        }
    }
}

#[must_use]
pub fn started(proof: &Proof) -> bool {
    proof.at > 0 && !proof.passed && proof.said.is_empty()
}

#[must_use]
pub fn failed_since(proofs: &[Proof], moment: i64) -> bool {
    proofs
        .iter()
        .any(|proof| proof.at > 0 && proof.at >= moment && !proof.passed && !started(proof))
}

#[must_use]
pub fn due(proof: &Proof, newest: i64, now: i64, every: i64) -> bool {
    proof.at == 0 || ((newest > proof.seq || started(proof)) && now.saturating_sub(proof.at) >= every)
}

pub fn command(text: &str) -> Result<String, Failure> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.contains(['\n', '\r']) || trimmed.chars().count() > MOST_COMMAND_CHARS {
        let message = format!(
            "--check takes one line of at most {MOST_COMMAND_CHARS} characters: the command whose exit code 0 shows \
             that the goal is reached, like --check \"cargo test\""
        );
        return Err(Failure::new(Code::Argument, message));
    }
    Ok(trimmed.to_owned())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Halt {
    Code(i32),
    Signal,
    Late,
}

#[must_use]
pub fn outcome(halt: Halt, output: &str) -> (bool, String) {
    let head = match halt {
        Halt::Code(code) => format!("exit {code}"),
        Halt::Signal => "ended by a signal".to_owned(),
        Halt::Late => "ran out of time".to_owned(),
    };
    let flat = output.split_whitespace().collect::<Vec<&str>>().join(" ");
    let count = flat.chars().count();
    let tail: String = flat.chars().skip(count.saturating_sub(MOST_SAID_CHARS)).collect();
    let said = match (tail.is_empty(), count > MOST_SAID_CHARS) {
        (true, _) => head,
        (false, true) => format!("{head}: …{tail}"),
        (false, false) => format!("{head}: {tail}"),
    };
    (halt == Halt::Code(0), said)
}
