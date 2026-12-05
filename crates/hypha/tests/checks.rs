mod calls;
mod common;
mod projects;
mod views;

use std::error::Error;
use std::path::PathBuf;

use common::hypha;
use projects::{added, goal, shown, step};
use views::{HYPHA, driven, heard_all, heard_until, quit, serve};

#[cfg(windows)]
const SLEEPS: &str = "powershell -NoProfile -Command Start-Sleep -Seconds 30";

#[cfg(not(windows))]
const SLEEPS: &str = "sleep 30";

fn checked(name: &str, check: &str, seconds: &str) -> Result<(PathBuf, String), Box<dyn Error>> {
    let (folder, _) = goal(name)?;
    let checked = added(
        &folder,
        &["goal", "Ship it", "--criterion", "its check passes", "--check", check],
    )?;
    step(&folder, &checked)?;
    driven(&folder, "1")?;
    let limit = hypha(&folder, None)
        .args(["drive", "--check-seconds", seconds])
        .output()?;
    assert!(limit.status.success(), "{}", String::from_utf8_lossy(&limit.stderr));
    Ok((folder, checked))
}

#[test]
fn serve_runs_the_check_of_a_goal_and_marks_the_goal_met_once_it_passes() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked("checks-pass", &format!("\"{HYPHA}\" --version"), "60")?;
    let mut view = serve(&folder)?;
    heard_until(&mut view, &format!("the check of {goal} passed, so it is met"))?;
    heard_until(&mut view, "a1 concluded ")?;
    assert!(shown(&folder, &goal)?.starts_with(&format!("{goal} goal met ")));
    quit(view)?;
    Ok(())
}

#[cfg(windows)]
#[test]
fn a_check_runs_with_a_console_of_its_own_without_a_window() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked(
        "checks-console",
        "powershell -NoProfile -ExecutionPolicy Bypass -File probe.ps1",
        "60",
    )?;
    std::fs::write(
        folder.join("probe.ps1"),
        "Add-Type -Namespace Probe -Name Console -MemberDefinition '\
         [DllImport(\"kernel32.dll\")] public static extern System.IntPtr GetConsoleWindow(); \
         [DllImport(\"kernel32.dll\")] public static extern uint GetConsoleProcessList(uint[] list, uint count);'\n\
         $list = New-Object 'uint32[]' 64\n\
         $count = [Probe.Console]::GetConsoleProcessList($list, 64)\n\
         $server = (Get-CimInstance Win32_Process -Filter \"ProcessId=$PID\").ParentProcessId\n\
         if ([Probe.Console]::GetConsoleWindow() -ne [System.IntPtr]::Zero) { exit 1 }\n\
         if ($list | Select-Object -First $count | Where-Object { $_ -eq $server }) { exit 2 }\n",
    )?;
    let mut view = serve(&folder)?;
    let heard = heard_until(&mut view, &format!("the check of {goal} "))?;
    let told = heard.last().ok_or("serve said nothing of the check")?;
    assert!(
        told.contains(&format!("the check of {goal} passed, so it is met")),
        "{told}"
    );
    quit(view)?;
    Ok(())
}

#[test]
fn serve_ends_a_check_that_runs_past_its_seconds() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked("checks-slow", SLEEPS, "1")?;
    let mut view = serve(&folder)?;
    let failed = format!("the check of {goal} failed: ran out of time");
    heard_all(&mut view, &[&failed, "paused after 1 runs, ", "a1 concluded "])?;
    assert!(shown(&folder, &goal)?.starts_with(&format!("{goal} goal open ")));
    quit(view)?;
    Ok(())
}
