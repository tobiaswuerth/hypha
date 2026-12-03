use std::process::{Child, Command, Stdio};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use hypha_app::{BEAT_MILLISECONDS, Process, Trace};

use crate::launch::told;
use crate::{AGENT, ROLE, announce, now};

#[derive(Debug, Default)]
pub struct Os {
    beat: Mutex<()>,
    rest: Condvar,
}

impl Process for Os {
    type Child = Child;

    fn start(&self, name: &str, role: &str, command: &[String], trace: Trace) -> Result<Child, String> {
        let program = command.first().map_or("", String::as_str);
        let arguments = command.get(1..).unwrap_or_default();
        let errors = trace.twin().map_err(told())?;
        Command::new(program)
            .args(arguments)
            .env(AGENT, name)
            .env(ROLE, role)
            .stdin(Stdio::null())
            .stdout(Stdio::from(trace.file))
            .stderr(Stdio::from(errors))
            .spawn()
            .map_err(told())
    }

    fn poll(&self, child: &mut Child) -> Result<Option<Option<i32>>, String> {
        let status = child.try_wait().map_err(told())?;
        Ok(status.map(|ended| ended.code()))
    }

    fn end(&self, child: &mut Child) -> Result<(), String> {
        child.kill().map_err(told())?;
        child.wait().map_err(told())?;
        Ok(())
    }

    fn pause(&self) {
        let held = self.beat.lock().unwrap_or_else(PoisonError::into_inner);
        let rested = self.rest.wait_timeout(held, Duration::from_millis(BEAT_MILLISECONDS));
        drop(rested);
    }

    fn now(&self) -> i64 {
        now()
    }

    fn say(&self, text: &str) {
        announce(text);
    }
}
