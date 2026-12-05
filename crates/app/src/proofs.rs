use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::words;
use hypha_domain::kinds::Kind;
use hypha_domain::proofs::{PROVER, Proof, command, due, outcome};
use hypha_domain::render::proofs::{failed, held_back, met, not_a_goal, only_human};
use hypha_domain::rules::moved_for;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Node, Operation};
use hypha_store::{Ledger, find, open_proof_log, read, read_proof_log, write};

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

pub fn proven<S: Starter>(setting: &Setting, now: i64, seconds: u64, starter: &mut S) -> Result<Vec<String>, Failure> {
    let site = find(&setting.directory)?;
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
            .filter(|proof| open.contains(&proof.goal) && due(proof, newest, now))
            .collect();
        Ok((waiting, newest))
    })?;
    let mut said = Vec::new();
    for proof in waiting {
        let log = open_proof_log(&site, &proof.goal)?;
        let argv = words(&proof.command);
        let (passed, told) = match starter.prove(&argv, &setting.directory, log, seconds) {
            Ok(code) => outcome(code, &read_proof_log(&site, &proof.goal)?),
            Err(error) => (false, format!("did not start: {error}")),
        };
        let ran = Proof {
            seq: newest,
            at: now,
            passed,
            said: told,
            ..proof
        };
        if write(&site, |ledger| settled(ledger, &ran, now))? {
            said.push(if passed {
                met(&ran.goal)
            } else {
                failed(&ran.goal, &ran.said)
            });
        }
    }
    Ok(said)
}

fn settled(ledger: &mut Ledger<'_>, ran: &Proof, now: i64) -> Result<bool, Failure> {
    let open = ledger.node(&ran.goal)?.is_some_and(|goal| goal.status == Status::Open);
    if !ledger.record_proof(ran)? {
        return Ok(false);
    }
    if ran.passed && open {
        ledger.set_status(&ran.goal, Status::Met, now)?;
        let change = Change {
            seq: 0,
            at: now,
            actor: PROVER.to_owned(),
            entity: ran.goal.clone(),
            operation: Operation::Status,
            detail: moved_for(Status::Open, Status::Met, Some("its check passed")),
        };
        ledger.append(&change)?;
    }
    Ok(true)
}
