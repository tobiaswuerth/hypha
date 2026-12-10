use core::str;
use std::fs::{self, File, OpenOptions};
#[cfg(unix)]
use std::os::unix::fs::FileExt;
#[cfg(windows)]
use std::os::windows::fs::FileExt;
use std::path::{Path, PathBuf};

use hypha_domain::answers::{Code, Failure};

use crate::Site;
use crate::ledger::storage;

pub const BRIEFS: &str = "briefs";
pub const ROLES: &str = "roles";
pub const TRACES: &str = "runs";
pub const MOST_TRACES: i64 = 200;
pub const MOST_TRACE_BYTES: u64 = 65_536;
pub const CHECKS: &str = "checks";
pub const MOST_PROOF_BYTES: u64 = 8_192;
const NEW: &str = "hypha-new";
pub const MOST_STAGED: usize = 64;
const LONGEST_CHARACTER: usize = 4;
const CONTINUATION_MASK: u8 = 0b1100_0000;
const CONTINUATION: u8 = 0b1000_0000;

#[derive(Debug)]
pub struct Trace {
    pub path: PathBuf,
    pub file: File,
}

impl Trace {
    pub fn twin(&self) -> Result<File, Failure> {
        self.file.try_clone().map_err(storage(&self.path))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Traced {
    pub text: String,
    pub next: u64,
    pub more: bool,
}

pub fn keep_brief(site: &Site, name: &str, content: &str) -> Result<PathBuf, Failure> {
    kept(site, BRIEFS, &format!("{name}.md"), content)
}

pub fn keep_tools(site: &Site, name: &str, content: &str) -> Result<PathBuf, Failure> {
    kept(site, BRIEFS, &format!("{name}.json"), content)
}

pub fn drop_brief(site: &Site, name: &str) -> Result<(), Failure> {
    dropped(&within(site, BRIEFS, &format!("{name}.md")))?;
    dropped(&within(site, BRIEFS, &format!("{name}.json")))
}

pub fn role_file(site: &Site, name: &str) -> Result<Option<String>, Failure> {
    let path = within(site, ROLES, &format!("{name}.md"));
    if !path.try_exists().map_err(storage(&path))? {
        return Ok(None);
    }
    fs::read_to_string(&path).map(Some).map_err(storage(&path))
}

pub fn keep_role(site: &Site, name: &str, content: &str) -> Result<PathBuf, Failure> {
    kept(site, ROLES, &format!("{name}.md"), content)
}

pub fn drop_role(site: &Site, name: &str) -> Result<(), Failure> {
    dropped(&within(site, ROLES, &format!("{name}.md")))
}

pub fn open_trace(site: &Site, job: i64) -> Result<Trace, Failure> {
    let path = within(site, TRACES, &format!("{job}.log"));
    let folder = site.store.with_file_name(TRACES);
    fs::create_dir_all(&folder).map_err(storage(&folder))?;
    dropped(&within(site, TRACES, &format!("{}.log", job - MOST_TRACES)))?;
    let file = File::create(&path).map_err(storage(&path))?;
    Ok(Trace { path, file })
}

pub fn open_proof_log(site: &Site, goal: &str) -> Result<Trace, Failure> {
    let path = within(site, CHECKS, &format!("{goal}.log"));
    let folder = site.store.with_file_name(CHECKS);
    fs::create_dir_all(&folder).map_err(storage(&folder))?;
    let file = File::create(&path).map_err(storage(&path))?;
    Ok(Trace { path, file })
}

pub fn read_proof_log(site: &Site, goal: &str) -> Result<String, Failure> {
    let path = within(site, CHECKS, &format!("{goal}.log"));
    if !path.try_exists().map_err(storage(&path))? {
        return Ok(String::new());
    }
    let file = File::open(&path).map_err(storage(&path))?;
    let length = file.metadata().map_err(storage(&path))?.len();
    let from = length.saturating_sub(MOST_PROOF_BYTES);
    let mut bytes = vec![0_u8; usize::try_from(length - from).unwrap_or_default()];
    let mut filled = 0;
    let mut read = bytes.len();
    while read > 0 && filled < bytes.len() {
        let rest = bytes.get_mut(filled..).unwrap_or_default();
        read = part(&file, rest, from + wide(filled), &path)?;
        filled += read;
    }
    bytes.truncate(filled);
    let start = bytes
        .iter()
        .position(|byte| byte & CONTINUATION_MASK != CONTINUATION)
        .unwrap_or(bytes.len());
    Ok(String::from_utf8_lossy(bytes.get(start..).unwrap_or_default()).into_owned())
}

pub fn read_trace(site: &Site, job: i64, from: u64) -> Result<Traced, Failure> {
    let path = within(site, TRACES, &format!("{job}.log"));
    if !path.try_exists().map_err(storage(&path))? {
        return Ok(Traced {
            text: String::new(),
            next: 0,
            more: false,
        });
    }
    let file = File::open(&path).map_err(storage(&path))?;
    let length = file.metadata().map_err(storage(&path))?.len();
    let from = from.min(length);
    let wanted = usize::try_from(MOST_TRACE_BYTES.min(length - from)).unwrap_or_default();
    let mut bytes = vec![0_u8; wanted];
    let mut filled = 0;
    let mut read = wanted;
    while read > 0 && filled < wanted {
        let rest = bytes.get_mut(filled..).unwrap_or_default();
        read = part(&file, rest, from + wide(filled), &path)?;
        filled += read;
    }
    bytes.truncate(filled);
    let read = wide(bytes.len());
    let more = from + read < length;
    let whole = bytes.iter().rposition(|byte| *byte == b'\n').map(|at| at + 1);
    let kept = match whole {
        Some(end) if more => bytes.get(..end).unwrap_or_default(),
        _ => bytes.get(..complete(&bytes)).unwrap_or_default(),
    };
    Ok(Traced {
        text: String::from_utf8_lossy(kept).into_owned(),
        next: from + wide(kept.len()),
        more,
    })
}

fn complete(bytes: &[u8]) -> usize {
    let start = bytes.len().saturating_sub(LONGEST_CHARACTER);
    let tail = bytes.get(start..).unwrap_or_default();
    let lead = tail
        .iter()
        .rposition(|byte| byte & CONTINUATION_MASK != CONTINUATION)
        .map_or(bytes.len(), |at| start + at);
    match str::from_utf8(bytes.get(lead..).unwrap_or_default()) {
        Err(cut) if cut.error_len().is_none() => lead,
        _ => bytes.len(),
    }
}

fn wide(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(MOST_TRACE_BYTES)
}

#[cfg(unix)]
fn part(file: &File, bytes: &mut [u8], from: u64, path: &Path) -> Result<usize, Failure> {
    file.read_at(bytes, from).map_err(storage(path))
}

#[cfg(windows)]
fn part(file: &File, bytes: &mut [u8], from: u64, path: &Path) -> Result<usize, Failure> {
    file.seek_read(bytes, from).map_err(storage(path))
}

fn within(site: &Site, folder: &str, file: &str) -> PathBuf {
    site.store.with_file_name(folder).join(file)
}

fn kept(site: &Site, folder: &str, file: &str, content: &str) -> Result<PathBuf, Failure> {
    let path = within(site, folder, file);
    let folder = site.store.with_file_name(folder);
    fs::create_dir_all(&folder).map_err(storage(&folder))?;
    put(&path, content)?;
    Ok(path)
}

fn dropped(path: &Path) -> Result<(), Failure> {
    if path.try_exists().map_err(storage(path))? {
        fs::remove_file(path).map_err(storage(path))?;
    }
    Ok(())
}

pub fn placed(path: &Path, content: &str) -> Result<(), Failure> {
    let folder = path.parent().unwrap_or(Path::new(""));
    fs::create_dir_all(folder).map_err(storage(folder))?;
    put(path, content)
}

pub fn put(path: &Path, content: &str) -> Result<(), Failure> {
    let staged = staged(path)?;
    fs::write(&staged, content).map_err(storage(path))?;
    OpenOptions::new()
        .write(true)
        .open(&staged)
        .and_then(|file| file.sync_all())
        .map_err(storage(path))?;
    fs::rename(&staged, path).map_err(storage(path))
}

fn staged(path: &Path) -> Result<PathBuf, Failure> {
    let mut refused = Ok(());
    for number in 0..MOST_STAGED {
        let staged = path.with_extension(format!("{NEW}-{number}"));
        match File::create_new(&staged) {
            Ok(_) => return Ok(staged),
            Err(error) => refused = Err(error),
        }
    }
    if !path
        .with_extension(format!("{NEW}-0"))
        .try_exists()
        .map_err(storage(path))?
    {
        refused.map_err(storage(path))?;
    }
    let pattern = path.with_extension(format!("{NEW}-*"));
    Err(Failure::new(
        Code::Storage,
        format!(
            "{MOST_STAGED} unfinished writes of {} are left beside it: delete {} while no Hypha command runs",
            path.display(),
            pattern.display()
        ),
    ))
}
