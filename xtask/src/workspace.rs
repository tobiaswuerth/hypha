use std::fs;
use std::io;
use std::path::Path;

pub const CRATES: &str = "crates";
pub const TOOLS: &str = "xtask";
pub const MANIFEST: &str = "Cargo.toml";
pub const SHIPPED: &str = "src";
pub const TESTS: &str = "tests";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub path: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub folder: String,
    pub manifest: String,
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub manifest: String,
    pub members: Vec<Member>,
}

pub fn read(root: &Path) -> io::Result<Workspace> {
    let mut folders = vec![TOOLS.to_owned()];
    for entry in fs::read_dir(root.join(CRATES))? {
        folders.push(format!("{CRATES}/{}", entry?.file_name().to_string_lossy()));
    }
    folders.sort_unstable();
    let members = folders
        .into_iter()
        .map(|folder| member(root, folder))
        .collect::<io::Result<Vec<Member>>>()?;
    Ok(Workspace {
        manifest: fs::read_to_string(root.join(MANIFEST))?,
        members,
    })
}

fn member(root: &Path, folder: String) -> io::Result<Member> {
    let mut sources = Vec::new();
    for part in [SHIPPED, TESTS] {
        gather(root, &format!("{folder}/{part}"), &mut sources)?;
    }
    sources.sort_unstable_by(|one, other| one.path.cmp(&other.path));
    Ok(Member {
        manifest: fs::read_to_string(root.join(&folder).join(MANIFEST))?,
        sources,
        folder,
    })
}

fn gather(root: &Path, path: &str, sources: &mut Vec<Source>) -> io::Result<()> {
    if Path::new(path).extension().is_some_and(|extension| extension == "rs") {
        sources.push(Source {
            path: path.to_owned(),
            text: fs::read_to_string(root.join(path))?,
        });
    } else if root.join(path).is_dir() {
        for entry in fs::read_dir(root.join(path))? {
            gather(
                root,
                &format!("{path}/{}", entry?.file_name().to_string_lossy()),
                sources,
            )?;
        }
    }
    Ok(())
}
