#[must_use]
pub fn how(minutes: u32, tasks: usize, agents: usize) -> String {
    let side = if agents > 1 {
        format!(
            " {agents} agents work at once: where the goals hold work that stands alone, keep {agents} tasks that can \
             start across them, counting those that run, each on other files or another avenue, so that they run side \
             by side; work that needs what another task finds waits for it with --after."
        )
    } else {
        String::new()
    };
    format!(
        "each task is as much as one worker carries through in {minutes} min: work that builds on what it finds stays \
         in one task, so that one agent keeps what it learned, and a small goal takes one task. Name the files, \
         commands or addresses it needs; its criterion is one thing anyone can see. Add at most {tasks} now, the ones \
         that can start; later rounds add more from their results.{side} Split an unfinished task into parts with \
         --parent <task>, or drop it with hypha update <task> --status dropped"
    )
}
