use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use hypha_app::Trace;
use process_wrap::std::{CommandWrap, KillOnDrop};

use crate::launch::{told, windowless};
use crate::supervise::contain;
use crate::{AGENT, ROLE, now};

const LOOK_MILLISECONDS: u64 = 100;

pub fn proved(argv: &[String], folder: &Path, log: Trace, seconds: u64) -> Result<Option<i32>, String> {
    let program = argv.first().map_or("", String::as_str);
    let errors = log.twin().map_err(told())?;
    let mut started = Command::new(program);
    started
        .args(argv.get(1..).unwrap_or_default())
        .current_dir(folder)
        .env_remove(AGENT)
        .env_remove(ROLE)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log.file))
        .stderr(Stdio::from(errors));
    let mut wrapped = CommandWrap::from(started);
    contain(&mut wrapped);
    windowless(&mut wrapped);
    let mut child = wrapped.wrap(KillOnDrop).spawn().map_err(told())?;
    let until = now().saturating_add(i64::try_from(seconds).unwrap_or(i64::MAX));
    let (held, rest) = (Mutex::new(()), Condvar::new());
    loop {
        if let Some(status) = child.try_wait().map_err(told())? {
            return Ok(status.code());
        }
        if now() >= until {
            child.kill().map_err(told())?;
            return Ok(None);
        }
        let waiting = held.lock().unwrap_or_else(PoisonError::into_inner);
        drop(rest.wait_timeout(waiting, Duration::from_millis(LOOK_MILLISECONDS)));
    }
}
