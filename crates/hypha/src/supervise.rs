use std::process::{Command, Stdio};
#[cfg(unix)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use hypha_app::{BEAT_MILLISECONDS, Process, Trace};
use process_wrap::std::{ChildWrapper, CommandWrap, KillOnDrop};

use crate::launch::{leader, told};
use crate::{AGENT, ROLE, RUN_END, announce, now};

#[derive(Debug, Default)]
struct Rest {
    beat: Mutex<()>,
    woken: Condvar,
    #[cfg(unix)]
    halted: AtomicBool,
}

#[derive(Debug, Default)]
pub struct Os {
    rest: Arc<Rest>,
}

#[cfg(windows)]
pub fn contain(command: &mut CommandWrap) {
    command.wrap(process_wrap::std::JobObject);
}

#[cfg(unix)]
pub fn contain(command: &mut CommandWrap) {
    command.wrap(process_wrap::std::ProcessGroup::leader());
}

#[cfg(unix)]
impl Rest {
    fn halt(&self) {
        self.halted.store(true, Ordering::SeqCst);
        self.woken.notify_all();
    }
}

#[cfg(unix)]
impl Os {
    fn guard(&self) -> Result<(), String> {
        let rest = Arc::clone(&self.rest);
        ctrlc::set_handler(move || rest.halt()).map_err(told())
    }

    fn halted(&self, child: &mut dyn ChildWrapper) {
        if self.rest.halted.load(Ordering::SeqCst) {
            drop(child.kill());
        }
    }
}

impl Process for Os {
    type Child = Box<dyn ChildWrapper>;

    fn start(
        &self,
        name: &str,
        role: &str,
        ends: i64,
        command: &[String],
        trace: Trace,
    ) -> Result<Self::Child, String> {
        #[cfg(unix)]
        self.guard()?;
        let program = command.first().map_or("", String::as_str);
        let arguments = command.get(1..).unwrap_or_default();
        let errors = trace.twin().map_err(told())?;
        let mut started = Command::new(program);
        started
            .args(arguments)
            .env(AGENT, name)
            .env(ROLE, role)
            .env(RUN_END, ends.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::from(trace.file))
            .stderr(Stdio::from(errors));
        let mut contained = CommandWrap::from(started);
        contain(&mut contained);
        contained.wrap(KillOnDrop).spawn().map_err(told())
    }

    fn id(&self, child: &Self::Child) -> u32 {
        child.id()
    }

    fn poll(&self, child: &mut Self::Child) -> Result<Option<Option<i32>>, String> {
        #[cfg(unix)]
        self.halted(child.as_mut());
        let Some(ended) = leader(child.as_mut()).try_wait().map_err(told())? else {
            return Ok(None);
        };
        drop(child.kill());
        Ok(Some(ended.code()))
    }

    fn end(&self, child: &mut Self::Child) -> Result<(), String> {
        child.kill().map_err(told())
    }

    fn pause(&self) {
        let held = self.rest.beat.lock().unwrap_or_else(PoisonError::into_inner);
        let rested = self
            .rest
            .woken
            .wait_timeout(held, Duration::from_millis(BEAT_MILLISECONDS));
        drop(rested);
    }

    fn now(&self) -> i64 {
        now()
    }

    fn say(&self, text: &str) {
        announce(text);
    }
}
