use std::env;
use std::path::Path;
use std::process::{Command, Stdio};

use process_wrap::std::{ChildWrapper, CommandWrap};

use crate::{AGENT, ROLE, RUN_END};

#[cfg(windows)]
const NO_WINDOW: u32 = 0x0800_0000;

pub fn this() -> String {
    env::current_exe().map_or(String::from("hypha"), |path| path.display().to_string())
}

#[cfg(windows)]
pub fn windowless(command: &mut CommandWrap) {
    command.wrap(process_wrap::std::CreationFlags(NO_WINDOW));
}

#[cfg(unix)]
pub fn windowless(_: &mut CommandWrap) {}

#[cfg(windows)]
fn owned(command: &mut CommandWrap) {
    windowless(command);
    command
        .wrap(process_wrap::std::JobObject)
        .wrap(process_wrap::std::KillOnDrop);
}

#[cfg(unix)]
fn owned(_: &mut CommandWrap) {}

pub fn started(argv: &[String], folder: &Path) -> Result<Box<dyn ChildWrapper>, String> {
    let program = argv.first().map_or("", String::as_str);
    let arguments = argv.get(1..).unwrap_or_default();
    let mut command = Command::new(program);
    command
        .args(arguments)
        .current_dir(folder)
        .env_remove(AGENT)
        .env_remove(ROLE)
        .env_remove(RUN_END)
        .stdin(Stdio::null());
    let mut wrapped = CommandWrap::from(command);
    owned(&mut wrapped);
    wrapped.spawn().map_err(told())
}

pub fn told<Error: ToString>() -> impl Fn(Error) -> String {
    |error| error.to_string()
}

fn depth(child: &dyn ChildWrapper) -> usize {
    let mut level = child;
    let mut depth = 0;
    while !std::ptr::addr_eq(level.inner(), level) {
        level = level.inner();
        depth += 1;
    }
    depth
}

pub fn leader(child: &mut dyn ChildWrapper) -> &mut dyn ChildWrapper {
    let mut level = child;
    for _ in 0..depth(level) {
        level = level.inner_mut();
    }
    level
}
