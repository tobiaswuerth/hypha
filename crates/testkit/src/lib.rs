use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::PathBuf;

pub const ROOT: &str = "hypha-tests";

#[macro_export]
macro_rules! fresh {
    ($name:expr) => {
        $crate::fresh(env!("CARGO_TARGET_TMPDIR"), env!("CARGO_PKG_NAME"), $name)
    };
}

pub fn fresh(target: &str, package: &str, name: &str) -> io::Result<PathBuf> {
    let folder = env::temp_dir()
        .join(ROOT)
        .join(checkout(target))
        .join(package)
        .join(name);
    fs::create_dir_all(&folder)?;
    fs::remove_dir_all(&folder)?;
    fs::create_dir_all(&folder)?;
    #[cfg(unix)]
    let folder = fs::canonicalize(folder)?;
    Ok(folder)
}

#[must_use]
pub fn checkout(target: &str) -> String {
    let mut hasher = DefaultHasher::new();
    target.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
