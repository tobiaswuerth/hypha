use hypha_domain::answers::Failure;
use hypha_domain::fields::refs;
use hypha_domain::kinds::Kind;
use hypha_domain::obstacles::{blockable, obstacle};
use hypha_domain::planning::{GIVEN_BACK, bare};
use hypha_domain::policy::policy;
use hypha_domain::relations::{Item, Relation};
use hypha_domain::render::work::{Conclusion, conclusion};
use hypha_domain::states::TaskState;
use hypha_domain::statuses::{Status, moved};
use hypha_domain::values::{Node, Operation};
use hypha_domain::work::{
    Ending, citable, complete, ending, finding_title, grounded, no_result_title, resumable, unnamed, whole,
};
use hypha_store::Ledger;

use crate::Call;
use crate::graph::{create, derived, inward, known, log, outward};
use crate::links::connect;
use crate::obstacles::obstruct;
use crate::plan::progress;
use crate::renew::{hand_back, planning};
use crate::states::states;
use crate::table::{Context, Opening, Parameter, Tail, Verb};
use crate::work::{DECISIONS, DONE, FENCE, REMAINING, TASK, UNCERTAIN, held, note, salvage, task_of};

const FINDINGS: &str = "findings";

const PARAMETERS: [Parameter; 13] = [
    TASK,
    Parameter::list(
        "finding",
        "a finding to record, as its title of at most 120 characters; one per result, also \"tried X: it did not work\"",
    ),
    Parameter::list(
        FINDINGS,
        "findings, decisions or summaries you added already, like f-31cq, that are this task's result",
    ),
    Parameter::list(
        "refs",
        "pointers to the evidence of the new findings, like src/a.rs#L10-20",
    ),
    Parameter::text(
        "nothing",
        "why there is no finding; it becomes the finding \"No result: <why>\"",
    ),
    Parameter::flag("drop", "end the task as dropped instead of done"),
    Parameter::flag(
        "release",
        "hand the task back open, for another agent to go on; needs a checkpoint since the claim",
    ),
    Parameter::text(
        "blocked",
        "with --release: what must hold before the task can go on, in one line; it becomes a goal the task waits on",
    ),
    DONE,
    REMAINING,
    DECISIONS,
    UNCERTAIN,
    FENCE,
];

pub const CONCLUDE: Verb = Verb {
    name: "conclude",
    summary: "Finish my claimed task with its findings or hand it back, or give back my planning turn",
    agents: true,
    tail: Tail::Appended,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: Some(salvage),
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let given = &call.arguments;
    unnamed(call.named, call.session)?;
    if given.text(TASK.name).is_none() && planning(ledger, &call.actor, call.now)?.is_some() {
        bare(given.names().next().is_some())?;
        hand_back(ledger, &call.actor, call.now)?;
        return Ok(GIVEN_BACK.to_owned());
    }
    let ending = ending(given.flag("drop"), given.flag("release"))?;
    blockable(ending, given.text("blocked").is_some())?;
    let task = task_of(ledger, call)?;
    let obstacle = given.text("blocked").map(|must| obstacle(&task, must)).transpose()?;
    held(ledger, call, &task)?;
    let results = given.list("finding").len() + given.list(FINDINGS).len();
    grounded(&task, ending, results, given.text("nothing").is_some())?;
    let mut cited = Vec::new();
    for id in given.list(FINDINGS) {
        let finding = known(ledger, id)?;
        citable(&finding)?;
        cited.push(finding);
    }
    let mut parts = inward(ledger, &task.id, Relation::PartOf)?;
    parts.retain(|part| part.kind == Kind::Task);
    if ending != Ending::Released {
        whole(&task, &parts)?;
    }
    let checkpoint = note(ledger, call, &task.id, false)?;
    if ending == Ending::Released {
        resumable(
            &task,
            &ledger.checkpoints(&task.id)?,
            &ledger.history(&task.id)?,
            &parts,
        )?;
    }
    let findings = record(ledger, call, &task, cited)?;
    ledger.set_status(&task.id, ending.status(), call.now)?;
    let detail = moved(Status::Claimed, ending.status());
    log(ledger, call, &task.id, ending.operation(), detail)?;
    let waits = match obstacle {
        Some(draft) => obstruct(ledger, call, &task, &draft)?,
        None => String::new(),
    };
    let mut unproven = Vec::new();
    for finding in &findings {
        let sources: Vec<Kind> = derived(ledger, &finding.id)?.iter().map(|source| source.kind).collect();
        if finding.lacks_evidence(&sources) {
            unproven.push(finding.id.clone());
        }
    }
    let mut answer = Conclusion {
        ending,
        task: known(ledger, &task.id)?,
        checkpoint,
        findings,
        unproven,
        ready: Vec::new(),
        tests: Vec::new(),
        goals: Vec::new(),
        now: call.now,
    };
    if ending != Ending::Released {
        effects(ledger, call, &mut answer)?;
    }
    Ok(conclusion(&answer) + &waits)
}

fn record(ledger: &mut Ledger<'_>, call: &Call, task: &Node, cited: Vec<Node>) -> Result<Vec<Node>, Failure> {
    let given = &call.arguments;
    let evidence = refs(given.list("refs"))?;
    let mut titles = Vec::new();
    for text in given.list("finding") {
        titles.push(finding_title(text)?);
    }
    if let Some(reason) = given.text("nothing") {
        titles.push(no_result_title(reason)?);
    }
    let derives = Item::new(Relation::DerivedFrom, &task.id);
    let mut findings = Vec::new();
    for (ordinal, text) in titles.iter().enumerate() {
        let draft = Node {
            area: task.area.clone(),
            refs: evidence.clone(),
            ..Node::new("", Kind::Finding, text)
        };
        let finding = create(ledger, call, &draft, Operation::Add, ordinal)?;
        connect(ledger, call, &finding, &derives)?;
        findings.push(finding);
    }
    for finding in cited {
        let sources = derived(ledger, &finding.id)?;
        if !sources.iter().any(|source| source.id == task.id) {
            connect(ledger, call, &finding, &derives)?;
        }
        findings.push(finding);
    }
    Ok(findings)
}

fn effects(ledger: &Ledger<'_>, call: &Call, answer: &mut Conclusion) -> Result<(), Failure> {
    let id = answer.task.id.clone();
    let mut held = outward(ledger, &id, Relation::Blocks)?;
    held.extend(
        outward(ledger, &id, Relation::PartOf)?
            .into_iter()
            .filter(|whole| whole.kind == Kind::Task),
    );
    let states = states(ledger, call.now, &policy(&ledger.settings()?))?;
    for target in held {
        if states.get(&target.id) == Some(&TaskState::Ready) {
            answer.ready.push(target);
        }
    }
    if answer.ending == Ending::Done {
        let mut tests = outward(ledger, &id, Relation::Tests)?;
        tests.retain(|hypothesis| hypothesis.status == Status::Open);
        answer.tests = tests;
    }
    for goal in outward(ledger, &id, Relation::PartOf)? {
        if goal.kind == Kind::Goal && goal.status == Status::Open && complete(&progress(ledger, goal.clone())?) {
            answer.goals.push(goal);
        }
    }
    Ok(())
}
