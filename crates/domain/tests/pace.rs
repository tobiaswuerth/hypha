use hypha_domain::render::pace::how;

#[test]
fn a_planner_sizes_a_task_to_fill_a_run_keeps_work_that_builds_on_itself_together_and_fills_the_agents() {
    let told = how(5, 3, 1);
    assert!(how(5, 7, 1).contains("Add at most 7 now"));
    assert!(
        told.starts_with(
            "each task is as much as one worker carries through in 5 min: work that builds on what it \
                          finds stays in one task, so that one agent keeps what it learned, and a small goal takes one \
                          task."
        ),
        "{told}"
    );
    assert!(!told.contains("one step"), "{told}");
    assert!(!told.contains("agents work at once"), "{told}");
    let wide = how(5, 4, 4);
    assert!(wide.contains("Add at most 4 now, the ones that can start; later rounds add more from their results. 4 agents work at once: "), "{wide}");
    assert!(
        wide.contains("waits for it with --after. Split an unfinished task"),
        "{wide}"
    );
}
