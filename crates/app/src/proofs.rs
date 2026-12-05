use std::path::PathBuf;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::words;
use hypha_domain::kinds::Kind;
use hypha_domain::proofs::{PROVER, Proof, command, due, outcome};
use hypha_domain::render::proofs::{failed, held_back, met, not_a_goal, only_human};
use hypha_domain::rules::moved_for;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Node, Operation};
use hypha_store::{Ledger, Trace, find, open_proof_log, read, read_proof_log, write};

use crate::graph::of_kind;
use crate::schedule::Starter;
use crate::{Call, HUMAN, Setting};

pub fn asked(call: &Call, kind: Kind) -> Result<Option<String>, Failure> {
    let Some(text) = call.arguments.text("check") else {
        return Ok(None);
    };
    if kind != Kind::Goal {
        return Err(Failure::new(Code::Argument, not_a_goal(kind.name())));
    }
    if call.actor != HUMAN {
        return Err(Failure::new(Code::Refused, only_human()));
    }
    command(text).map(Some)
}

pub fn guarded(ledger: &Ledger<'_>, call: &Call, node: &Node, to: Option<Status>) -> Result<(), Failure> {
    if to != Some(Status::Met) || call.actor == HUMAN {
        return Ok(());
    }
    match ledger.proof(&node.id)? {
        Some(proof) => Err(Failure::new(Code::Refused, held_back(&node.id, &proof.command))),
        None => Ok(()),
    }
}

#[derive(Debug)]
pub struct Check {
    pub goal: String,
    pub command: String,
    pub argv: Vec<String>,
    pub folder: PathBuf,
    pub log: Trace,
    pub seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub goal: String,
    pub command: String,
    pub ending: Result<Option<i32>, String>,
}

pub fn proven<S: Starter>(
    setting: &Setting,
    now: i64,
    seconds: u64,
    every: i64,
    starter: &mut S,
) -> Result<Vec<String>, Failure> {
    let site = find(&setting.directory)?;
    let mut said = Vec::new();
    for checked in starter.proved(&setting.directory) {
        let (passed, told) = match &checked.ending {
            Ok(code) => outcome(*code, &read_proof_log(&site, &checked.goal)?),
            Err(reason) => (false, format!("could not be watched: {reason}")),
        };
        said.extend(write(&site, |ledger| {
            ended(ledger, &checked.goal, &checked.command, (passed, &told), now)
        })?);
    }
    let running = starter.proving(&setting.directory);
    let (waiting, newest) = read(&site, |ledger| {
        let newest = ledger.newest()?;
        let open: Vec<String> = ledger
            .nodes(&of_kind(Kind::Goal, Some(Status::Open)))?
            .into_iter()
            .map(|goal| goal.id)
            .collect();
        let waiting: Vec<Proof> = ledger
            .proofs()?
            .into_iter()
            .filter(|proof| {
                open.contains(&proof.goal) && !running.contains(&proof.goal) && due(proof, newest, now, every)
            })
            .collect();
        Ok((waiting, newest))
    })?;
    for proof in waiting {
        write(&site, |ledger| {
            ledger.begin_proof(&proof.goal, &proof.command, newest, now)
        })?;
        let check = Check {
            goal: proof.goal.clone(),
            command: proof.command.clone(),
            argv: words(&proof.command),
            folder: setting.directory.clone(),
            log: open_proof_log(&site, &proof.goal)?,
            seconds,
        };
        if let Err(error) = starter.prove(check) {
            let told = format!("did not start: {error}");
            said.extend(write(&site, |ledger| {
                ended(ledger, &proof.goal, &proof.command, (false, &told), now)
            })?);
        }
    }
    Ok(said)
}

fn ended(
    ledger: &mut Ledger<'_>,
    goal: &str,
    command: &str,
    (passed, told): (bool, &str),
    now: i64,
) -> Result<Option<String>, Failure> {
    if !ledger.end_proof(goal, command, passed, told)? {
        return Ok(None);
    }
    if !passed {
        return Ok(Some(failed(goal, told)));
    }
    if ledger.node(goal)?.is_none_or(|node| node.status != Status::Open) {
        return Ok(None);
    }
    ledger.set_status(goal, Status::Met, now)?;
    let change = Change {
        seq: 0,
        at: now,
        actor: PROVER.to_owned(),
        entity: goal.to_owned(),
        operation: Operation::Status,
        detail: moved_for(Status::Open, Status::Met, Some("its check passed")),
    };
    ledger.append(&change)?;
    Ok(Some(met(goal)))
}
