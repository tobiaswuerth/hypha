use std::fs;
use std::io;
use std::path::Path;

pub const CRATES: &str = "crates";
pub const TOOLS: &str = "xtask";
pub const MANIFEST: &str = "Cargo.toml";
pub const CONFIG: &str = ".cargo/config.toml";
pub const CONFIGS: [&str; 2] = [".cargo/config", CONFIG];
pub const CLIPPY: [&str; 2] = ["clippy.toml", ".clippy.toml"];
pub const SHIPPED: &str = "src";
pub const TESTS: &str = "tests";
pub const UNREAD: [&str; 3] = ["build.rs", "examples", "benches"];
pub const PAGE: &str = "crates/web/page";
pub const RUST: [&str; 1] = ["rs"];
pub const PAGE_KINDS: [&str; 13] = [
    "js", "mjs", "cjs", "jsx", "ts", "mts", "cts", "tsx", "css", "html", "htm", "svg", "xml",
];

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
    pub unread: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub manifest: String,
    pub config: String,
    pub clippy_files: Vec<String>,
    pub cargo_files: Vec<String>,
    pub members: Vec<Member>,
    pub pages: Vec<Source>,
}

pub fn read(root: &Path) -> io::Result<Workspace> {
    let mut folders = vec![TOOLS.to_owned()];
    for entry in fs::read_dir(root.join(CRATES))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            folders.push(format!("{CRATES}/{}", entry.file_name().to_string_lossy()));
        }
    }
    folders.sort_unstable();
    let places: Vec<String> = [String::new(), format!("{CRATES}/")]
        .into_iter()
        .chain(folders.iter().map(|folder| format!("{folder}/")))
        .collect();
    let present = |names: &[&str]| -> Vec<String> {
        places
            .iter()
            .flat_map(|place| names.iter().map(move |name| format!("{place}{name}")))
            .filter(|path| root.join(path).is_file())
            .collect()
    };
    let clippy_files = present(&CLIPPY);
    let cargo_files = present(&CONFIGS).into_iter().filter(|path| path != CONFIG).collect();
    let members = folders
        .into_iter()
        .map(|folder| member(root, folder))
        .collect::<io::Result<Vec<Member>>>()?;
    let mut pages = Vec::new();
    gather(root, PAGE, &PAGE_KINDS, &mut pages)?;
    pages.sort_unstable_by(|one, other| one.path.cmp(&other.path));
    Ok(Workspace {
        manifest: fs::read_to_string(root.join(MANIFEST))?,
        config: fs::read_to_string(root.join(CONFIG)).unwrap_or_default(),
        clippy_files,
        cargo_files,
        members,
        pages,
    })
}

fn member(root: &Path, folder: String) -> io::Result<Member> {
    let mut sources = Vec::new();
    for part in [SHIPPED, TESTS] {
        gather(root, &format!("{folder}/{part}"), &RUST, &mut sources)?;
    }
    sources.sort_unstable_by(|one, other| one.path.cmp(&other.path));
    let unread = UNREAD
        .iter()
        .map(|name| format!("{folder}/{name}"))
        .filter(|path| root.join(path).exists())
        .collect();
    Ok(Member {
        manifest: fs::read_to_string(root.join(&folder).join(MANIFEST))?,
        sources,
        unread,
        folder,
    })
}

fn gather(root: &Path, path: &str, kinds: &[&str], sources: &mut Vec<Source>) -> io::Result<()> {
    let kind = Path::new(path).extension().unwrap_or_default();
    if kinds.iter().any(|one| kind == *one) {
        sources.push(Source {
            path: path.to_owned(),
            text: fs::read_to_string(root.join(path))?,
        });
    } else if root.join(path).is_dir() {
        for entry in fs::read_dir(root.join(path))? {
            gather(
                root,
                &format!("{path}/{}", entry?.file_name().to_string_lossy()),
                kinds,
                sources,
            )?;
        }
    }
    Ok(())
}
