use hypha_domain::answers::{Code, Failure};
use hypha_domain::playbook::{named, parse, written};
use hypha_domain::render::playbooks::{applied, defaulted, exported, listed};
use hypha_store::{Ledger, keep_playbook, playbook_exists, playbook_file, set_default};

use crate::playbooks::{absent, applied as applying, captured, shelf};
use crate::table::{Context, Opening, Parameter, Tail, Verb};

const EXPORT: &str = "export";
const APPLY: &str = "apply";
const DEFAULT: &str = "default";
const REPLACE: &str = "replace";

const PARAMETERS: [Parameter; 4] = [
    Parameter::text(
        EXPORT,
        "save this project's setup (its policy, its drive settings but the command, and its edited roles) as the \
         playbook of this name",
    ),
    Parameter::text(
        APPLY,
        "write the playbook of this name into this project: its policy, drive settings and roles, and nothing it leaves out",
    ),
    Parameter::text(
        DEFAULT,
        "make the playbook of this name the one hypha init applies to a new project",
    ),
    Parameter::flag(REPLACE, "with --export, overwrite a playbook of that name"),
];

pub const PLAYBOOK: Verb = Verb {
    name: "playbook",
    summary: "List the playbooks, save this project's setup as one, apply one to it, or make one the default for new projects",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let given = &context.call.arguments;
    let home = &context.call.setting.home;
    let asked = [EXPORT, APPLY, DEFAULT]
        .iter()
        .filter(|name| given.text(name).is_some())
        .count();
    if asked > 1 {
        return Err(Failure::new(
            Code::Argument,
            "--export, --apply and --default exclude each other: pass one of them",
        ));
    }
    if given.flag(REPLACE) && given.text(EXPORT).is_none() {
        return Err(Failure::new(
            Code::Argument,
            "--replace goes with --export: pass --export <name> too, or drop --replace",
        ));
    }
    if let Some(name) = given.text(EXPORT) {
        named(name)?;
        if playbook_exists(home, name)? && !given.flag(REPLACE) {
            let message =
                format!("playbook {name} exists already: pass --replace to overwrite it, or use another name");
            return Err(Failure::new(Code::Exists, message));
        }
        let book = captured(context.site, ledger)?;
        keep_playbook(home, name, &written(&book))?;
        return Ok(exported(name, &book));
    }
    if let Some(name) = given.text(APPLY) {
        let text = playbook_file(home, name)?.ok_or_else(|| absent(name))?;
        let book = parse(name, &text)?;
        applying(context.site, ledger, &book)?;
        return Ok(applied(name, &book));
    }
    if let Some(name) = given.text(DEFAULT) {
        if !playbook_exists(home, name)? {
            return Err(absent(name));
        }
        set_default(home, name)?;
        return Ok(defaulted(name));
    }
    Ok(listed(&shelf(home)?))
}
