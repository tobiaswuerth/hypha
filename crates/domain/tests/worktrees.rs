use hypha_domain::worktrees::main_checkout;

#[test]
fn an_absolute_unix_gitdir_points_to_the_main_checkout() {
    let found = main_checkout(
        "gitdir: /home/someone/main/.git/worktrees/feature\n",
        "/home/someone/feature",
    );
    assert_eq!(found.as_deref(), Some("/home/someone/main"));
}

#[test]
fn an_absolute_windows_gitdir_keeps_its_drive_and_backslashes() {
    let found = main_checkout(
        "gitdir: C:\\work\\main\\.git\\worktrees\\feature\r\n",
        "C:\\work\\feature",
    );
    assert_eq!(found.as_deref(), Some("C:\\work\\main"));
}

#[test]
fn a_windows_gitdir_with_forward_slashes_stays_forward() {
    let found = main_checkout("gitdir: C:/work/main/.git/worktrees/feature", "C:/work/feature");
    assert_eq!(found.as_deref(), Some("C:/work/main"));
}

#[test]
fn a_relative_gitdir_is_read_from_the_worktrees_folder() {
    let found = main_checkout("gitdir: ../main/.git/worktrees/feature", "/home/someone/feature/");
    assert_eq!(found.as_deref(), Some("/home/someone/main"));
    let found = main_checkout("gitdir: ..\\main\\.git\\worktrees\\feature", "C:\\work\\feature");
    assert_eq!(found.as_deref(), Some("C:\\work\\main"));
    let found = main_checkout("gitdir: ./../main/.git/worktrees/feature", "C:\\work\\feature");
    assert_eq!(found.as_deref(), Some("C:\\work\\main"));
}

#[test]
fn a_network_share_keeps_its_leading_backslashes() {
    let found = main_checkout(
        "gitdir: \\\\server\\share\\main\\.git\\worktrees\\feature",
        "\\\\server\\share\\feature",
    );
    assert_eq!(found.as_deref(), Some("\\\\server\\share\\main"));
}

#[test]
fn a_gitdir_that_is_no_worktree_has_no_main_checkout() {
    let submodule = main_checkout("gitdir: ../.git/modules/library", "/home/someone/main/library");
    assert_eq!(submodule, None);
    assert_eq!(main_checkout("gitdir: /main/.git/other/feature", "/feature"), None);
    assert_eq!(main_checkout("gitdir: feature", "/"), None);
}

#[test]
fn a_file_without_a_gitdir_has_no_main_checkout() {
    assert_eq!(main_checkout("", "/home/someone/feature"), None);
    assert_eq!(main_checkout("gitdir:   \n", "/home/someone/feature"), None);
    assert_eq!(main_checkout("ref: refs/heads/main\n", "/home/someone/feature"), None);
}
