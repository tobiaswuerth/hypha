use crate::drive::Drive;
use crate::render::lists::{number, section};

pub const OFF: &str = "off: hypha drive --start lets hypha serve start agents for this project";
pub const NO_COMMAND: &str = "none yet: pass --command \"<the command that starts your agent for one job, with {file} or \
                              {brief} in it>\"";
pub const NO_MODEL: &str = "none: a role names its own, or the command needs none";

#[must_use]
pub fn driven(drive: &Drive, spent: usize) -> String {
    let state = if drive.on {
        format!(
            "on: {} at once, {spent} of {} runs spent since the start",
            number(drive.agents, "agent", "agents"),
            drive.runs
        )
    } else {
        OFF.to_owned()
    };
    let command = if drive.command.trim().is_empty() {
        NO_COMMAND.to_owned()
    } else {
        drive.command.clone()
    };
    let model = if drive.model.trim().is_empty() {
        NO_MODEL.to_owned()
    } else {
        drive.model.clone()
    };
    let said = if drive.said.is_empty() {
        String::new()
    } else {
        section("SAID", core::slice::from_ref(&drive.said))
    };
    section("DRIVE", &[state]) + &section("COMMAND", &[command]) + &section("MODEL", &[model]) + &said
}
