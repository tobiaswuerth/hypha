mod common;

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::path::Path;

use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, CONCLUDE, Call, Process, STOP, Setting, Verb, begin, perform, work};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::render::jobs::REMAINING;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Lease, Node};
use hypha_store::{find, read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    Concludes,
    Releases,
    Plans,
    Leaves,
    Waits,
    Absent,
}

struct Worker {
    setting: Setting,
    act: Act,
    clock: Cell<i64>,
    ended: Cell<bool>,
    argv: RefCell<Vec<String>>,
    brief: RefCell<String>,
    said: RefCell<Vec<String>>,
}

impl Worker {
    fn does(&self, name: &str, verb: &Verb, arguments: Arguments) -> Result<u32, String> {
        let call = Call {
            arguments,
            ..named(&self.setting, name, self.now())
        };
        perform(verb, &call).map(|_| 0).map_err(|failure| failure.message)
    }
}

impl Process for Worker {
    type Child = u32;

    fn start(&self, name: &str, command: &[String]) -> Result<u32, String> {
        self.argv.replace(command.to_vec());
        let file = command.last().cloned().unwrap_or_default();
        self.brief
            .replace(std::fs::read_to_string(file).map_err(|error| error.to_string())?);
        let given = Arguments::default();
        match self.act {
            Act::Absent => Err("no such program".to_owned()),
            Act::Leaves => Ok(0),
            Act::Waits => self.does(name, &STOP, given.with("name", name)),
            Act::Releases => self.does(
                name,
                &CONCLUDE,
                given.with("release", true).with("remaining", "the header row"),
            ),
            Act::Concludes => self.does(
                name,
                &CONCLUDE,
                given
                    .with("finding", vec!["Tables parse".to_owned()])
                    .with("refs", vec!["src/tables.rs".to_owned()]),
            ),
            Act::Plans => self.does(
                name,
                &ADD,
                given
                    .with("kind", "task")
                    .with("title", "Profile the importer")
                    .with("parent", "g-0001")
                    .with("criterion", "a profile names the slowest step"),
            ),
        }
    }

    fn poll(&self, _child: &mut u32) -> Result<Option<Option<i32>>, String> {
        let code = i32::from(self.act == Act::Leaves);
        Ok((self.act != Act::Waits).then_some(Some(code)))
    }

    fn end(&self, _child: &mut u32) -> Result<(), String> {
        self.ended.set(true);
        Ok(())
    }

    fn pause(&self) {
        self.clock.set(self.clock.get() + 1);
    }

    fn now(&self) -> i64 {
        self.clock.get()
    }

    fn say(&self, text: &str) {
        self.said.borrow_mut().push(text.to_owned());
    }
}

fn worker(setting: &Setting, act: Act) -> Worker {
    Worker {
        setting: setting.clone(),
        act,
        clock: Cell::new(NOW),
        ended: Cell::new(false),
        argv: RefCell::new(Vec::new()),
        brief: RefCell::new(String::new()),
        said: RefCell::new(Vec::new()),
    }
}

fn command() -> Vec<String> {
    ["agent", "--prompt", "{brief}", "{file}"].map(str::to_owned).to_vec()
}

fn tables(setting: &Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")
}

fn task(setting: &Setting, id: &str) -> Result<Node, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.node(id))?.ok_or("no such task")?)
}

fn checkpoints(setting: &Setting) -> Result<Vec<Checkpoint>, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| ledger.checkpoints("t-0001"))
}

fn planning(setting: &Setting) -> Result<Option<Lease>, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| ledger.lease(PLAN))
}

fn free(setting: &Setting, hand: &Worker) -> Result<(), Box<dyn Error>> {
    let arguments = Arguments::default().with("name", "a");
    let absent = perform(&STOP, &Call::new(setting.clone(), NOW + 60, 3, arguments))
        .err()
        .ok_or("the run outlived its command")?;
    assert_eq!(absent.code, Code::Missing);
    let file = hand.argv.borrow().last().cloned().unwrap_or_default();
    assert!(!Path::new(&file).exists(), "{file} outlived its run");
    Ok(())
}

#[test]
fn a_worker_gets_the_best_ready_task_as_its_brief_and_its_conclusion_settles_it() -> Result<(), Box<dyn Error>> {
    let setting = project("job-concludes")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, "a", None, &command(), &hand, 7)?,
        "a ended with exit code 0\na concluded t-0001\n"
    );
    assert_eq!(
        hand.said.borrow().as_slice(),
        ["running a: agent --prompt {brief} {file} (hypha stop a ends it)\na works on t-0001 \"Parse tables\"\n"]
    );
    let brief = hand.brief.borrow().clone();
    assert!(brief.starts_with("You are a. Hypha started you"), "{brief}");
    assert!(
        brief.contains("\n\nYOUR TASK\nclaimed t-0001 with fence 1\nt-0001 task claimed"),
        "{brief}"
    );
    assert!(brief.contains("\"Parse tables\""), "{brief}");
    assert!(!brief.contains("SINCE YOUR LAST CALL"), "{brief}");
    let argv = hand.argv.borrow().clone();
    assert_eq!(
        argv.get(..3),
        Some(["agent".to_owned(), "--prompt".to_owned(), brief].as_slice())
    );
    assert_eq!(task(&setting, "t-0001")?.status, Status::Done);
    free(&setting, &hand)
}

#[test]
fn a_run_that_ends_without_a_result_hands_its_task_back_with_a_checkpoint() -> Result<(), Box<dyn Error>> {
    let setting = project("job-leaves")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Leaves);
    assert_eq!(
        work(&setting, "a", None, &command(), &hand, 7)?,
        "a ended with exit code 1\na left t-0001 without a result: it is handed back with a checkpoint\n"
    );
    let left = task(&setting, "t-0001")?;
    assert_eq!((left.status, left.claim), (Status::Open, None));
    let notes: Vec<(String, String, String)> = checkpoints(&setting)?
        .into_iter()
        .map(|note| (note.agent, note.remaining, note.uncertain))
        .collect();
    assert_eq!(
        notes,
        [(
            "a".to_owned(),
            REMAINING.to_owned(),
            "the run ended before it concluded: a ended with exit code 1".to_owned()
        )]
    );
    free(&setting, &hand)
}

#[test]
fn an_agent_that_hands_its_task_back_itself_is_taken_at_its_word() -> Result<(), Box<dyn Error>> {
    let setting = project("job-releases")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Releases);
    assert_eq!(
        work(&setting, "a", None, &command(), &hand, 7)?,
        "a ended with exit code 0\na handed t-0001 back\n"
    );
    let remaining: Vec<String> = checkpoints(&setting)?.into_iter().map(|note| note.remaining).collect();
    assert_eq!(remaining, ["the header row"]);
    free(&setting, &hand)
}

#[test]
fn with_nothing_ready_the_run_plans_and_says_what_it_added() -> Result<(), Box<dyn Error>> {
    let setting = project("job-plans")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    let hand = worker(&setting, Act::Plans);
    assert_eq!(
        work(&setting, "a", None, &command(), &hand, 7)?,
        "a ended with exit code 0\na planned: 1 node added\n"
    );
    assert_eq!(
        hand.said.borrow().as_slice(),
        ["running a: agent --prompt {brief} {file} (hypha stop a ends it)\na plans what comes next\n"]
    );
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("\n\nWHAT TO PLAN\nnothing ready: you plan what comes next, the planning lease is yours"),
        "{brief}"
    );
    assert!(brief.contains("g-0001 \"Cut the import time\""), "{brief}");
    let round = planning(&setting)?.ok_or("the round left no trace")?;
    assert_eq!(round.owner, "a");
    assert!(round.until <= NOW, "the lease is still held until {}", round.until);
    free(&setting, &hand)
}

#[test]
fn a_planner_that_adds_nothing_gives_the_round_to_the_next_agent() -> Result<(), Box<dyn Error>> {
    let setting = project("job-plans-nothing")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    let hand = worker(&setting, Act::Leaves);
    assert_eq!(
        work(&setting, "a", None, &command(), &hand, 7)?,
        "a ended with exit code 1\na added nothing to the plan\n"
    );
    assert_eq!(planning(&setting)?, None);
    free(&setting, &hand)
}

#[test]
fn with_no_goal_and_no_task_no_command_starts() -> Result<(), Box<dyn Error>> {
    let setting = project("job-idle")?;
    let hand = worker(&setting, Act::Concludes);
    let answer = work(&setting, "a", None, &command(), &hand, 7)?;
    assert!(
        answer.starts_with("nothing for a to do\nnothing ready, and no goal yet: hypha add goal "),
        "{answer}"
    );
    assert_eq!(*hand.argv.borrow(), Vec::<String>::new());
    assert_eq!(*hand.said.borrow(), Vec::<String>::new());
    free(&setting, &hand)
}

#[test]
fn a_named_task_is_worked_instead_of_the_best_one() -> Result<(), Box<dyn Error>> {
    let setting = project("job-named")?;
    tables(&setting)?;
    seed(&setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, "a", Some("t-0002"), &command(), &hand, 7)?,
        "a ended with exit code 0\na concluded t-0002\n"
    );
    assert_eq!(task(&setting, "t-0001")?.status, Status::Open);
    Ok(())
}

#[test]
fn a_claim_that_an_earlier_run_left_is_taken_up_again() -> Result<(), Box<dyn Error>> {
    let setting = project("job-resumes")?;
    seed(&setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")?;
    tables(&setting)?;
    claim(&setting, "t-0001", "a", 0, NOW + 900)?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, "a", None, &command(), &hand, 7)?,
        "a ended with exit code 0\na concluded t-0001\n"
    );
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("\n\nYOUR TASK\nyou hold t-0001 already, with fence 1\n"),
        "{brief}"
    );
    assert_eq!(task(&setting, "t-0002")?.status, Status::Open);
    Ok(())
}

#[test]
fn stop_ends_the_command_and_its_task_goes_back() -> Result<(), Box<dyn Error>> {
    let setting = project("job-stopped")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Waits);
    assert_eq!(
        work(&setting, "a", None, &command(), &hand, 7)?,
        "stopped a: hypha stop ended its command\na left t-0001 without a result: it is handed back with a \
         checkpoint\n"
    );
    assert!(hand.ended.get());
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    free(&setting, &hand)
}

#[test]
fn a_command_that_cannot_start_fails_once_its_task_is_handed_back() -> Result<(), Box<dyn Error>> {
    let setting = project("job-absent")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Absent);
    let failure = work(&setting, "a", None, &command(), &hand, 7)
        .err()
        .ok_or("worked with a command that did not start")?;
    assert_eq!(failure.code, Code::Protocol);
    assert!(
        failure
            .message
            .starts_with("the command did not start or could not be watched: no such program"),
        "{}",
        failure.message
    );
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    let uncertain: Vec<String> = checkpoints(&setting)?.into_iter().map(|note| note.uncertain).collect();
    assert_eq!(
        uncertain,
        [
            "the run ended before it concluded: the command did not start or could not be watched: no such program: \
          check that it is installed and on PATH"
        ]
    );
    free(&setting, &hand)
}

#[test]
fn a_run_is_refused_before_it_claims_when_its_command_or_its_name_cannot_serve() -> Result<(), Box<dyn Error>> {
    let setting = project("job-refused")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Concludes);
    let unbriefed = work(&setting, "a", None, &["agent".to_owned()], &hand, 7)
        .err()
        .ok_or("worked without a brief")?;
    assert_eq!(unbriefed.code, Code::Argument);
    assert!(unbriefed.message.starts_with("the command takes no brief: "));
    let unnamed = work(&setting, "a/b", None, &command(), &hand, 7)
        .err()
        .ok_or("worked under a name that is no file name")?;
    assert_eq!(unnamed.code, Code::Argument);
    begin(&setting, "a", "agent", NOW)?;
    let twice = work(&setting, "a", None, &command(), &hand, 7)
        .err()
        .ok_or("worked twice under one name")?;
    assert_eq!(twice.code, Code::Exists);
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    assert_eq!(*hand.argv.borrow(), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_task_that_cannot_be_claimed_fails_the_run_and_frees_its_name() -> Result<(), Box<dyn Error>> {
    let setting = project("job-unknown")?;
    let hand = worker(&setting, Act::Concludes);
    let failure = work(&setting, "a", Some("t-9999"), &command(), &hand, 7)
        .err()
        .ok_or("worked on a task that does not exist")?;
    assert_eq!(failure.code, Code::Missing);
    free(&setting, &hand)
}
