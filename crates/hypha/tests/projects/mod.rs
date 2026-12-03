use std::error::Error;
use std::path::{Path, PathBuf};

use hypha_testkit::fresh;

use crate::common::{hypha, said};

pub fn added(folder: &Path, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let (done, told, complained) = said(&hypha(folder, None).arg("add").args(arguments).output()?);
    assert!(done, "{complained}");
    let id = told
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("add named no id")?;
    Ok(id.to_owned())
}

pub fn goal(name: &str) -> Result<(PathBuf, String), Box<dyn Error>> {
    let folder = fresh!(name)?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let goal = added(
        &folder,
        &[
            "goal",
            "Cut the import time",
            "--criterion",
            "a 10k-row import takes under 2 s",
        ],
    )?;
    Ok((folder, goal))
}

pub fn step(folder: &Path, goal: &str) -> Result<String, Box<dyn Error>> {
    added(
        folder,
        &[
            "task",
            "Profile the importer",
            "--parent",
            goal,
            "--criterion",
            "a profile names the slowest step",
        ],
    )
}

pub fn shown(folder: &Path, id: &str) -> Result<String, Box<dyn Error>> {
    let (found, told, complained) = said(&hypha(folder, None).args(["show", id]).output()?);
    assert!(found, "{complained}");
    Ok(told)
}
