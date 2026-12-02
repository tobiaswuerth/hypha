use std::path::Path;
use std::process::{Command, Output};

const AGENT: &str = "HYPHA_AGENT";

pub fn hypha(folder: &Path, agent: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hypha"));
    command.current_dir(folder).env_remove(AGENT);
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
