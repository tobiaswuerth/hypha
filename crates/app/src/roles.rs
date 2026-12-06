use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::{Drive, words};
use hypha_domain::profiles::{
    Filling, PROFILES, RETIRED_ROLES, Role, filled, minutes, named, profile, retired_role, role, written,
};
use hypha_store::{Site, drop_role, find, keep_role, role_file};

use crate::VERBS;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub name: String,
    pub model: String,
    pub arguments: String,
    pub actions: String,
    pub minutes: String,
    pub prompt: String,
}

pub fn roles(directory: &Path) -> Result<Vec<Role>, Failure> {
    let site = find(directory)?;
    PROFILES.iter().map(|each| role_of(&site, each.name)).collect()
}

pub fn ignored(directory: &Path) -> Result<Vec<String>, Failure> {
    let site = find(directory)?;
    let mut said = Vec::new();
    for name in RETIRED_ROLES {
        if role_file(&site, name)?.is_some() {
            said.push(retired_role(name));
        }
    }
    Ok(said)
}

pub fn role_of(site: &Site, name: &str) -> Result<Role, Failure> {
    let known = profile(name)?;
    role(known, role_file(site, name)?.as_deref())
}

pub fn keep(directory: &Path, edit: &Edit) -> Result<Role, Failure> {
    let site = find(directory)?;
    let actions = named(&edit.actions);
    known_actions(&actions)?;
    let known = role_of(&site, &edit.name)?;
    let edited = Role {
        model: edit.model.trim().to_owned(),
        arguments: edit.arguments.trim().to_owned(),
        actions,
        minutes: minutes(known.profile, edit.minutes.trim())?,
        prompt: edit.prompt.trim().to_owned() + "\n",
        edited: true,
        ..known
    };
    keep_role(&site, &edit.name, &written(&edited))?;
    Ok(edited)
}

pub fn known_actions(actions: &[String]) -> Result<(), Failure> {
    for action in actions {
        if !VERBS.iter().any(|verb| verb.agents && verb.name == action) {
            return Err(Failure::new(Code::Argument, unknown(action)));
        }
    }
    Ok(())
}

pub fn reset(directory: &Path, name: &str) -> Result<Role, Failure> {
    let site = find(directory)?;
    profile(name)?;
    drop_role(&site, name)?;
    role_of(&site, name)
}

pub fn fillable(site: &Site, drive: &Drive) -> Result<(), Failure> {
    let command = words(&drive.command);
    for each in &PROFILES {
        let role = role_of(site, each.name)?;
        filled(&command, &filling(&role, drive, "", "", "")).map_err(|failure| {
            let message = format!("role {}: {}", each.name, failure.message);
            Failure::new(failure.code, message)
        })?;
    }
    Ok(())
}

#[must_use]
pub fn filling<'a>(role: &'a Role, drive: &'a Drive, brief: &'a str, file: &'a str, tools: &'a str) -> Filling<'a> {
    let model = if role.model.trim().is_empty() {
        drive.model.as_str()
    } else {
        role.model.as_str()
    };
    Filling {
        brief,
        file,
        tools,
        model,
        arguments: &role.arguments,
    }
}

fn unknown(action: &str) -> String {
    let names: Vec<&str> = VERBS.iter().filter(|verb| verb.agents).map(|verb| verb.name).collect();
    format!("{action} is no action of an agent: use some of {}", names.join(", "))
}
