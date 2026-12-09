mod answers;
mod commands;
mod fillings;
mod leases;
mod leash;
mod lost;
mod marks;
mod occasions;
mod overview;
mod planning;
mod policy;
mod reviews;
mod silent;
mod stuck;
mod tasks;
mod tidying;

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};

use hypha_app::{
    ADD, Arguments, CONCLUDE, Call, DRIVE, FIND, NEXT, ORIENT, Order, Process, SHOW, STOP, Setting, UPDATE, Verb,
    perform,
};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::values::{Checkpoint, Lease, Node};
use hypha_store::{Trace, find, read};

use crate::common::{NOW, claim, named, seed};

pub const LINGERS: u32 = 3;
pub const PID: u32 = 4242;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Concludes,
    Releases,
    Plans,
    Meets,
    Verifies,
    Retracts,
    Leaves,
    Waits,
    Strays,
    Absent,
    Lingers,
    Hangs,
    Looks,
    Adds,
    Yields,
    Mute,
    HandsBack,
    Tidies,
    Clears,
    Splits,
    Summarises,
    Overviews,
    Asks,
}

pub const ADDED: [&str; 4] = [
    "Profile the importer",
    "Count the rows of each table",
    "Measure the parser alone",
    "Name the slowest step",
];

pub struct Worker {
    pub setting: Setting,
    pub act: Act,
    pub clock: Cell<i64>,
    pub ended: Cell<bool>,
    pub argv: RefCell<Vec<String>>,
    pub role: RefCell<String>,
    pub brief: RefCell<String>,
    pub tools: RefCell<String>,
    pub trace: RefCell<PathBuf>,
    pub said: RefCell<Vec<String>>,
    pub refused: RefCell<Vec<String>>,
    pub pids: RefCell<Vec<u32>>,
    pub heard: RefCell<Vec<String>>,
    pub ends: Cell<i64>,
    pub leases: RefCell<Vec<i64>>,
}

impl Worker {
    fn leased(&self) -> Result<(), String> {
        let site = find(&self.setting.directory).map_err(|failure| failure.message)?;
        let held = read(&site, |ledger| ledger.node("t-0001")).map_err(|failure| failure.message)?;
        if let Some(claim) = held.and_then(|task| task.claim) {
            self.leases.borrow_mut().push(claim.lease_until);
        }
        Ok(())
    }

    fn recorded(&self) -> Result<u32, String> {
        let site = find(&self.setting.directory).map_err(|failure| failure.message)?;
        read(&site, |ledger| ledger.run_pid("a", self.now())).map_err(|failure| failure.message)
    }

    fn offered(&self) -> Result<String, String> {
        perform(&NEXT, &named(&self.setting, "b", self.now())).map_err(|failure| failure.message)
    }

    fn looks(&self, name: &str, role: &str) -> Result<u32, String> {
        for later in [0, 250] {
            let call = Call {
                arguments: Arguments::default().with("id", "t-0001"),
                ..named(&self.within(role), name, self.now() + later)
            };
            let heard = perform(&SHOW, &call).map_err(|failure| failure.message)?;
            self.heard.borrow_mut().push(heard);
        }
        Ok(0)
    }

    fn adds(&self, name: &str, role: &str) -> u32 {
        for title in ADDED {
            let given = Arguments::default()
                .with("kind", "task")
                .with("title", title)
                .with("parent", "g-0001")
                .with("from", vec!["g-0001".to_owned()])
                .with("criterion", "a note says what was seen")
                .with("distinct", true);
            if let Err(refused) = self.does(name, role, &ADD, given) {
                self.refused.borrow_mut().push(refused);
            }
        }
        0
    }

    fn does(&self, name: &str, role: &str, verb: &Verb, arguments: Arguments) -> Result<u32, String> {
        self.told(name, role, verb, arguments).map(|_| 0)
    }

    fn told(&self, name: &str, role: &str, verb: &Verb, arguments: Arguments) -> Result<String, String> {
        let call = Call {
            arguments,
            ..named(&self.within(role), name, self.now())
        };
        perform(verb, &call).map_err(|failure| failure.message)
    }

    fn within(&self, role: &str) -> Setting {
        Setting {
            role: Some(role.to_owned()),
            run_end: Some(self.ends.get()),
            ..self.setting.clone()
        }
    }

    fn strays(&self, name: &str, role: &str) {
        for verb in [&ORIENT, &STOP] {
            let given = Arguments::default().with("name", name);
            let call = Call {
                arguments: given,
                ..named(&self.within(role), name, self.now())
            };
            if let Err(failure) = perform(verb, &call) {
                self.refused.borrow_mut().push(failure.message);
            }
        }
    }
}

impl Process for Worker {
    type Child = u32;

    fn start(&self, name: &str, role: &str, ends: i64, command: &[String], trace: Trace) -> Result<u32, String> {
        self.ends.set(ends);
        self.leased()?;
        self.argv.replace(command.to_vec());
        self.role.replace(role.to_owned());
        self.trace.replace(trace.path.clone());
        (&trace.file)
            .write_all(format!("{name} started as {role}\n").as_bytes())
            .map_err(|error| error.to_string())?;
        if let Some(file) = command.iter().rev().find(|word| has_extension(word, "md")) {
            self.brief
                .replace(std::fs::read_to_string(file).map_err(|error| error.to_string())?);
        }
        if let Some(file) = command.iter().find(|word| has_extension(word, "json")) {
            self.tools
                .replace(std::fs::read_to_string(file).map_err(|error| error.to_string())?);
        }
        let given = Arguments::default();
        if !matches!(self.act, Act::Absent | Act::Mute) {
            self.does(name, role, &FIND, Arguments::default())?;
        }
        match self.act {
            Act::Absent => Err("no such program".to_owned()),
            Act::Leaves | Act::Lingers | Act::Hangs | Act::Mute => Ok(0),
            Act::Looks => self.looks(name, role),
            Act::Adds => Ok(self.adds(name, role)),
            Act::Yields => {
                self.does(
                    name,
                    role,
                    &CONCLUDE,
                    given.with("release", true).with("remaining", "all"),
                )?;
                claim(&self.setting, "t-0001", "z", 9, NOW + 3_600).map_err(|error| error.to_string())?;
                Ok(0)
            }
            Act::Waits => {
                let call = Call::new(self.setting.clone(), self.now(), 3, given.with("name", name));
                perform(&STOP, &call).map(|_| 0).map_err(|failure| failure.message)
            }
            Act::Strays => {
                self.strays(name, role);
                Ok(0)
            }
            Act::Releases | Act::HandsBack => self.does(
                name,
                role,
                &CONCLUDE,
                given.with("release", true).with("remaining", "the header row"),
            ),
            Act::Concludes => self.does(
                name,
                role,
                &CONCLUDE,
                given
                    .with("finding", vec!["Tables parse".to_owned()])
                    .with("refs", vec!["src/tables.rs".to_owned()]),
            ),
            Act::Tidies => self.tidies(name, role),
            Act::Summarises | Act::Overviews => self.summarises(name, role),
            Act::Clears => self.clears(name, role),
            Act::Splits => self.does(
                name,
                role,
                &ADD,
                given
                    .with("kind", "task")
                    .with("title", "Read the header row")
                    .with("parent", "t-0001")
                    .with("criterion", "a note says what the header holds"),
            ),
            Act::Plans => self.does(
                name,
                role,
                &ADD,
                given
                    .with("kind", "task")
                    .with("title", "Profile the importer")
                    .with("parent", "g-0001")
                    .with("from", vec!["g-0001".to_owned()])
                    .with("criterion", "a profile names the slowest step"),
            ),
            Act::Meets => self.does(name, role, &UPDATE, given.with("id", "g-0001").with("status", "met")),
            Act::Asks => self.does(name, role, &ADD, answers::asking()),
            Act::Verifies => self.does(
                name,
                role,
                &UPDATE,
                given.with("id", "f-0001").with("status", "verified"),
            ),
            Act::Retracts => self.does(
                name,
                role,
                &UPDATE,
                given
                    .with("id", "f-0001")
                    .with("status", "retracted")
                    .with("reason", "the file shows nothing of the kind"),
            ),
        }
    }

    fn id(&self, _child: &u32) -> u32 {
        PID
    }

    fn poll(&self, child: &mut u32) -> Result<Option<Option<i32>>, String> {
        *child += 1;
        self.leased()?;
        let recorded = self.recorded()?;
        self.pids.borrow_mut().push(recorded);
        let code = i32::from(self.act == Act::Leaves);
        if self.act == Act::HandsBack && *child == 1 {
            let offered = self.offered()?;
            self.heard.borrow_mut().push(offered);
        }
        let lingering = matches!(self.act, Act::Lingers | Act::HandsBack) && *child < LINGERS;
        let waiting = matches!(self.act, Act::Waits | Act::Hangs) || lingering;
        Ok((!waiting).then_some(Some(code)))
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

pub fn worker(setting: &Setting, act: Act) -> Worker {
    Worker {
        setting: setting.clone(),
        act,
        clock: Cell::new(NOW),
        ended: Cell::new(false),
        argv: RefCell::new(Vec::new()),
        role: RefCell::new(String::new()),
        brief: RefCell::new(String::new()),
        tools: RefCell::new(String::new()),
        trace: RefCell::new(PathBuf::new()),
        said: RefCell::new(Vec::new()),
        refused: RefCell::new(Vec::new()),
        pids: RefCell::new(Vec::new()),
        heard: RefCell::new(Vec::new()),
        ends: Cell::new(0),
        leases: RefCell::new(Vec::new()),
    }
}

pub fn command() -> Vec<String> {
    ["agent", "--prompt", "{brief}", "{file}"].map(str::to_owned).to_vec()
}

pub fn order(name: &str) -> Order {
    Order {
        name: name.to_owned(),
        task: None,
        command: command(),
        hypha: "/bin/hypha".to_owned(),
        entropy: 5,
    }
}

fn tables(setting: &Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")
}

fn task(setting: &Setting, id: &str) -> Result<Node, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.node(id))?.ok_or("no such node")?)
}

fn checkpoints(setting: &Setting) -> Result<Vec<Checkpoint>, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| ledger.checkpoints("t-0001"))
}

fn lease(setting: &Setting) -> Result<Option<Lease>, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| ledger.lease(PLAN))
}

fn kept(setting: &Setting, node: &str) -> Result<Vec<[String; 4]>, Failure> {
    let site = find(&setting.directory)?;
    let jobs = read(&site, |ledger| ledger.jobs_of(node))?;
    Ok(jobs
        .into_iter()
        .map(|job| [job.name, job.profile, job.ending, job.result])
        .collect())
}

fn free(setting: &Setting, hand: &Worker) -> Result<(), Box<dyn Error>> {
    let arguments = Arguments::default().with("name", "a");
    let absent = perform(&STOP, &Call::new(setting.clone(), NOW + 60, 3, arguments))
        .err()
        .ok_or("the run outlived its command")?;
    assert_eq!(absent.code, Code::Missing);
    for file in hand
        .argv
        .borrow()
        .iter()
        .filter(|word| has_extension(word, "md") || has_extension(word, "json"))
    {
        assert!(!Path::new(file).exists(), "{file} outlived its run");
    }
    Ok(())
}

fn driven(setting: &Setting, arguments: Arguments) -> Result<String, Failure> {
    perform(&DRIVE, &Call::new(setting.clone(), NOW, 3, arguments))
}

fn has_extension(word: &str, extension: &str) -> bool {
    Path::new(word)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}
