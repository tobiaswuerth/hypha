use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::{AGENTS, CHECK_SECONDS, MODEL, RUNS, drive};
use hypha_domain::playbook::{Playbook, Shelved, parse};
use hypha_domain::policy::{KEYS, policy};
use hypha_domain::profiles::{PROFILES, profile, role};
use hypha_domain::render::playbooks::{initial, unapplied, unread};
use hypha_store::{Ledger, Site, default_playbook, keep_role, playbook_file, playbook_names, role_file};

use crate::roles::{known_actions, role_of};
use crate::verbs::policy::{drop_stale, store_limit};

pub fn absent(name: &str) -> Failure {
    Failure::new(
        Code::Missing,
        format!("no playbook {name}: hypha playbook lists the playbooks, hypha playbook --export {name} saves one"),
    )
}

pub fn captured(site: &Site, ledger: &Ledger<'_>) -> Result<Playbook, Failure> {
    let settings = ledger.settings()?;
    let (driving, rules) = (drive(&settings), policy(&settings));
    let mut edited = Vec::new();
    for each in &PROFILES {
        if let Some(file) = role_file(site, each.name)? {
            role_of(site, each.name)?;
            edited.push((each.name.to_owned(), file.trim_end().to_owned() + "\n"));
        }
    }
    Ok(Playbook {
        policy: KEYS.iter().map(|key| (*key, rules.get(*key))).collect(),
        agents: Some(driving.agents),
        runs: Some(driving.runs),
        check_seconds: Some(driving.check_seconds),
        model: Some(driving.model),
        roles: edited,
        ignored: Vec::new(),
    })
}

fn checked(book: &Playbook) -> Result<(), Failure> {
    for (name, text) in &book.roles {
        known_actions(&role(profile(name)?, Some(text))?.actions)?;
    }
    Ok(())
}

pub fn applied(site: &Site, ledger: &mut Ledger<'_>, book: &Playbook) -> Result<(), Failure> {
    checked(book)?;
    written(site, ledger, book)
}

fn written(site: &Site, ledger: &mut Ledger<'_>, book: &Playbook) -> Result<(), Failure> {
    for (key, value) in &book.policy {
        store_limit(ledger, *key, *value)?;
    }
    drop_stale(ledger)?;
    let numbers = [
        (AGENTS, book.agents),
        (RUNS, book.runs),
        (CHECK_SECONDS, book.check_seconds),
    ];
    for (name, value) in numbers {
        if let Some(value) = value {
            ledger.set(name, &value.to_string())?;
        }
    }
    if let Some(model) = &book.model {
        ledger.set(MODEL, model.trim())?;
    }
    for (name, text) in &book.roles {
        keep_role(site, name, text)?;
    }
    Ok(())
}

pub fn shelf(home: &Path) -> Result<Vec<Shelved>, Failure> {
    let default = default_playbook(home)?;
    let mut shelved = Vec::new();
    for name in playbook_names(home)? {
        let text = playbook_file(home, &name)?.unwrap_or_default();
        let (book, problem) = match parse(&name, &text) {
            Ok(book) => (Some(book), String::new()),
            Err(failure) => (None, failure.message),
        };
        shelved.push(Shelved {
            default: default.as_deref() == Some(name.as_str()),
            name,
            book,
            problem,
        });
    }
    Ok(shelved)
}

pub fn begun(site: &Site, ledger: &mut Ledger<'_>, home: &Path) -> Result<String, Failure> {
    let name = match default_playbook(home) {
        Ok(Some(name)) => name,
        Ok(None) => return Ok(String::new()),
        Err(failure) => return Ok(unread(&failure.message)),
    };
    match ready(home, &name) {
        Ok(book) => {
            written(site, ledger, &book)?;
            Ok(initial(&name, &book))
        }
        Err(failure) => Ok(unapplied(&name, &failure.message)),
    }
}

fn ready(home: &Path, name: &str) -> Result<Playbook, Failure> {
    let book = parse(name, &playbook_file(home, name)?.ok_or_else(|| absent(name))?)?;
    checked(&book)?;
    Ok(book)
}
