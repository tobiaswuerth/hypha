use hypha_app::Spawned;
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System};

pub fn listed() -> Vec<Spawned> {
    System::new().into_iter().flat_map(running).collect()
}

fn running(mut system: System) -> Vec<Spawned> {
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    system.processes().values().map(seen).collect()
}

fn seen(process: &Process) -> Spawned {
    Spawned {
        pid: process.pid().as_u32(),
        parent: process.parent().map_or(0, Pid::as_u32),
        name: process.name().to_string_lossy().into_owned(),
        seconds: process.run_time(),
    }
}
