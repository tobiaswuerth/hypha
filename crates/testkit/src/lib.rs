use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn fresh(base: &str, name: &str) -> io::Result<PathBuf> {
    let folder = Path::new(base).join(name);
    fs::create_dir_all(&folder)?;
    fs::remove_dir_all(&folder)?;
    fs::create_dir_all(&folder)?;
    Ok(folder)
}
