use std::cell::{Cell, RefCell};

use hypha_app::{ADD, Arguments, CONCLUDE, Call, Process, STOP, Setting, Verb, perform};

use crate::common::{NOW, named};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Concludes,
    Releases,
    Plans,
    Leaves,
    Waits,
    Absent,
}

pub struct Worker {
    pub setting: Setting,
    pub act: Act,
    pub clock: Cell<i64>,
    pub ended: Cell<bool>,
    pub argv: RefCell<Vec<String>>,
    pub brief: RefCell<String>,
    pub said: RefCell<Vec<String>>,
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

pub fn worker(setting: &Setting, act: Act) -> Worker {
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

pub fn command() -> Vec<String> {
    ["agent", "--prompt", "{brief}", "{file}"].map(str::to_owned).to_vec()
}
