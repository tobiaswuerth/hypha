pub const GITDIR: &str = "gitdir:";
pub const GIT: &str = ".git";
pub const WORKTREES: &str = "worktrees";

#[must_use]
pub fn main_checkout(git_file: &str, folder: &str) -> Option<String> {
    let pointed = git_file
        .lines()
        .find_map(|line| line.trim().strip_prefix(GITDIR))
        .map(str::trim)
        .filter(|pointed| !pointed.is_empty())?;
    let joined = if absolute(pointed) {
        pointed.to_owned()
    } else {
        format!("{}/{pointed}", folder.trim_end_matches(['/', '\\']))
    };
    let separator = if joined.contains('\\') { "\\" } else { "/" };
    let root: String = joined
        .chars()
        .take_while(|&character| character == '/' || character == '\\')
        .collect();
    let mut parts: Vec<&str> = Vec::new();
    for part in joined
        .split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
    {
        if part == ".." {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    let [main @ .., git, worktrees, _] = parts.as_slice() else {
        return None;
    };
    if *git != GIT || *worktrees != WORKTREES {
        return None;
    }
    Some(format!(
        "{}{}",
        root.replace(['/', '\\'], separator),
        main.join(separator)
    ))
}

fn absolute(path: &str) -> bool {
    let mut characters = path.chars();
    let lettered = characters.next().is_some_and(|letter| letter.is_ascii_alphabetic());
    path.starts_with(['/', '\\']) || (lettered && characters.next() == Some(':'))
}
