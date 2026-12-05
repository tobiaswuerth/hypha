use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const AGENT: &str = "HYPHA_AGENT";
const ROLE: &str = "HYPHA_ROLE";
const RUN_END: &str = "HYPHA_RUN_END";
const HOME: &str = "HYPHA_HOME";
const HOME_FOLDER: &str = ".home";

pub fn home(folder: &Path) -> PathBuf {
    folder.join(HOME_FOLDER)
}

pub fn hypha(folder: &Path, agent: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hypha"));
    command
        .current_dir(folder)
        .env_remove(AGENT)
        .env_remove(ROLE)
        .env_remove(RUN_END)
        .env(HOME, home(folder));
    if let Some(name) = agent {
        command.env(AGENT, name);
    }
    command
}

pub fn said(output: &Output) -> (bool, String, String) {
    let texts = [&output.stdout, &output.stderr].map(|text| String::from_utf8_lossy(text).into_owned());
    let [told, complained] = texts;
    (output.status.success(), told, complained)
}
