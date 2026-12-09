use hypha_domain::answers::Code;
use hypha_domain::jobs::Yield;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::{Key, USUAL};
use hypha_domain::profiles::{
    BRIEF, FILE, Occasion, PLAN, PROFILES, RETIRED_ROLES, REVIEW, TIDY, WORK, brief, briefed, fitting, profile,
    retired_role,
};
use hypha_domain::render::jobs::{
    LOST_HOW, REMAINING, assigned, idle, planned, reclaimed, reviewed, settled, silent, taken_back, tidied, traced,
    under_review, unfinished,
};
use hypha_domain::values::Node;

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn the_state_of_the_project_picks_the_profile_of_a_run() {
    assert_eq!(fitting(Occasion::Task), &WORK);
    assert_eq!(fitting(Occasion::Review), &REVIEW);
    assert_eq!(fitting(Occasion::Plan), &PLAN);
    assert_eq!(fitting(Occasion::Tidy), &TIDY);
}

#[test]
fn a_profile_is_found_by_its_name_and_a_wrong_name_lists_the_right_ones() -> Result<(), String> {
    for known in PROFILES {
        assert_eq!(profile(known.name), Ok(&known));
    }
    let refused = profile("coach").err().ok_or("found a profile")?;
    assert_eq!(refused.code, Code::Argument);
    assert_eq!(refused.message, "no role coach: use one of plan, work, review, tidy");
    Ok(())
}

#[test]
fn every_profile_has_a_name_of_its_own_and_says_how_to_work_and_to_end() {
    let names: Vec<&str> = PROFILES.iter().map(|profile| profile.name).collect();
    assert_eq!(names, ["plan", "work", "review", "tidy"]);
    for profile in PROFILES {
        assert!(!profile.summary.is_empty(), "{}", profile.name);
        assert!(!profile.when.is_empty(), "{}", profile.name);
        assert!(!profile.rules.is_empty(), "{}", profile.name);
        assert!(!profile.endings.is_empty(), "{}", profile.name);
        assert!(!profile.actions.is_empty(), "{}", profile.name);
    }
}

#[test]
fn a_planner_parks_an_idea_that_serves_no_goal_now_and_takes_up_a_later_item_when_nothing_is_ready() {
    let rules = PLAN.rules.join("\n");
    assert!(
        rules.contains(
            "Park an idea that does not serve a goal now: add it as a task, then hypha update <id> --status later."
        ),
        "{rules}"
    );
    assert!(
        rules.contains(
            "When nothing is ready and no goal needs planning, take up the LATER item that serves an open goal best \
             with hypha update <id> --status open."
        ),
        "{rules}"
    );
    assert!(PLAN.actions.contains(&"update"));
}

#[test]
fn only_the_work_profile_concludes() {
    for profile in PROFILES {
        assert_eq!(
            profile.actions.contains(&"conclude"),
            profile.name == "work",
            "{}",
            profile.name
        );
    }
}

#[test]
fn a_command_takes_its_brief_as_text_or_as_the_path_of_a_file() {
    assert_eq!(
        briefed(&words(&["agent", "--prompt", BRIEF, "Read {file} first"])),
        Ok(())
    );
    assert_eq!(briefed(&words(&["agent", FILE])), Ok(()));
}

#[test]
fn a_command_that_takes_no_brief_is_refused_with_the_way_to_give_one() -> Result<(), String> {
    let refused = briefed(&words(&["agent", "--fast"]))
        .err()
        .ok_or("ran without a brief")?;
    assert_eq!(refused.code, Code::Argument);
    assert_eq!(
        refused.message,
        "the command has no place for the brief: write {brief} where the agent's harness takes its prompt, or {file} \
         for the path of a file that holds it"
    );
    Ok(())
}

#[test]
fn a_brief_says_who_the_agent_is_what_it_gets_and_how_it_ends() {
    let role = hypha_domain::profiles::usual(&WORK);
    let text = brief(
        &role,
        &USUAL,
        "a",
        "claimed t-0001 with fence 1\nt-0001 task claimed \"Parse tables\"\n\n",
    );
    assert!(
        text.starts_with("You are a. Hypha started you for one job on this project"),
        "{text}"
    );
    assert!(
        text.contains(
            " nobody reads your chat. You have 5 min for this job: then Hypha ends your command and every process it \
             started, and each answer from Hypha says how much time is left. Your actions in Hypha are show, find, \
             add, conclude: call each as the tool of that name where your harness lists Hypha's tools, and as the \
             command written below where it does not.\n\nYOUR TASK\n"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "\n\nYOUR TASK\nclaimed t-0001 with fence 1\nt-0001 task claimed \"Parse tables\"\n\nHOW TO WORK\n- "
        ),
        "{text}"
    );
    assert!(
        text.contains("\nHOW TO END\nEnd in one of these ways, then stop:\n- finished: hypha conclude --finding "),
        "{text}"
    );
    assert!(
        text.contains("\n- not finished: hypha conclude --release --done "),
        "{text}"
    );
    assert!(
        text.ends_with(
            "\n- blocked: hypha conclude --release --done \"<what is done>\" --remaining \"<what remains>\" --blocked \
             \"<what must hold before this task can go on>\": it becomes a goal that this task waits on\n"
        ),
        "{text}"
    );
}

#[test]
fn a_planner_is_told_to_plan_and_to_work_on_nothing() {
    let role = hypha_domain::profiles::usual(&PLAN);
    let text = brief(&role, &USUAL, "b", "nothing ready: you plan what comes next\n");
    assert!(
        text.contains("\n\nWHAT TO PLAN\nnothing ready: you plan what comes next\n\nHOW TO WORK\n- Plan only"),
        "{text}"
    );
    assert!(text.contains("\n- Claim no task"), "{text}");
    assert!(text.contains("hypha add question "), "{text}");
}

#[test]
fn a_planner_turns_an_answer_of_the_human_into_work_and_checks_a_goal_whose_tasks_are_settled() {
    let role = hypha_domain::profiles::usual(&PLAN);
    let text = brief(&role, &USUAL, "b", "nothing ready\n");
    assert!(
        text.contains("A question the human ANSWERED is news: turn each answer into work."),
        "{text}"
    );
    assert!(
        text.contains("hypha add decision \"<the choice>\" --body \"<why>\" --link answers:<question>"),
        "{text}"
    );
    assert!(text.contains("--blocks <the task>"), "{text}");
    assert!(
        text.contains("A goal whose tasks are all SETTLED: check it against its criterion"),
        "{text}"
    );
    assert!(text.contains("hypha update <goal> --status met"), "{text}");
    assert!(
        text.contains(
            "name at least three different ways to get there that the settled tasks did not try, and add the most \
             promising as tasks, several at once where they stand alone, as HOW says,"
        ),
        "{text}"
    );
    assert!(text.contains("\n- reached: stop once the goal is marked met"), "{text}");
    assert!(
        text.contains("an account, money, a secret or a preference only they can state"),
        "{text}"
    );
    assert!(
        text.contains("Your actions in Hypha are show, find, add, update"),
        "{text}"
    );
}

#[test]
fn the_roles_that_were_taken_out_are_named_with_the_fix_for_a_file_that_is_left() {
    assert_eq!(RETIRED_ROLES, ["rethink", "decide"]);
    for name in RETIRED_ROLES {
        assert!(profile(name).is_err(), "{name} is a role again");
        assert_eq!(
            retired_role(name),
            format!(
                "the file .hypha/roles/{name}.md is ignored: Hypha has no {name} role any more, and the plan role \
                 does its work: delete the file"
            )
        );
    }
}

#[test]
fn a_planner_makes_each_task_as_much_as_one_run_carries() {
    let text = brief(
        &hypha_domain::profiles::usual(&PLAN),
        &USUAL,
        "b",
        "nothing ready
",
    );
    assert!(
        text.contains("as much as one worker carries through in one run"),
        "{text}"
    );
    assert!(!text.contains("one step"), "{text}");
}

#[test]
fn a_planner_places_what_it_adds_under_a_goal_of_the_human_and_a_tidier_places_what_was_left_outside() {
    let text = brief(&hypha_domain::profiles::usual(&PLAN), &USUAL, "b", "nothing ready\n");
    assert!(
        text.contains(
            "Place each task and goal you add under a goal the human set: --parent <goal> names the goal it serves"
        ),
        "{text}"
    );
    assert!(
        text.contains("--criterion \"<how to tell>\" --parent <the goal of the task> --blocks <the task>"),
        "{text}"
    );
    let tidy = brief(&hypha_domain::profiles::usual(&TIDY), &USUAL, "b", "1 item to tidy\n");
    assert!(
        tidy.contains("then put it under the goal it serves: hypha update <id> --link part_of:<goal>"),
        "{tidy}"
    );
}

#[test]
fn a_planner_hears_that_an_unfinished_task_it_leaves_whole_is_tried_again() {
    let text = brief(&hypha_domain::profiles::usual(&PLAN), &USUAL, "b", "nothing ready\n");
    let wider = brief(
        &hypha_domain::profiles::usual(&PLAN),
        &USUAL.with(Key::Tasks, 6),
        "b",
        "nothing ready\n",
    );
    assert!(text.contains("can start now, at most 3; say"), "{text}");
    assert!(wider.contains("can start now, at most 6; say"), "{wider}");
    assert!(
        text.contains(
            "\n- An UNFINISHED task did not fit one run: split what remains into parts with --parent <task>, drop it, \
             or leave it whole to have a worker try it again once this round ends.\n"
        ),
        "{text}"
    );
}

#[test]
fn the_terminal_hears_what_a_run_is_for_and_how_it_was_settled() {
    let task = Node::new("t-0001", Kind::Task, "Parse tables");
    assert_eq!(
        assigned("a", &WORK, Some(&task)),
        "a works on t-0001 \"Parse tables\"\n"
    );
    assert_eq!(assigned("a", &PLAN, None), "a plans what comes next\n");
    assert_eq!(assigned("a", &TIDY, None), "a tidies the graph\n");
    assert_eq!(idle("a", "nothing ready\n"), "nothing for a to do\nnothing ready\n");
    assert_eq!(settled("a", "t-0001", Yield::Concluded), "a concluded t-0001\n");
    assert_eq!(settled("a", "t-0001", Yield::Dropped), "a dropped t-0001\n");
    assert_eq!(settled("a", "t-0001", Yield::Returned), "a handed t-0001 back\n");
    assert_eq!(settled("a", "t-0001", Yield::Reviewed), "a handed t-0001 back\n");
    assert_eq!(settled("a", "t-0001", Yield::Tidied), "a handed t-0001 back\n");
    assert_eq!(settled("a", "t-0001", Yield::Untidied), "a handed t-0001 back\n");
    assert_eq!(
        settled("a", "t-0001", Yield::Nothing),
        "a left t-0001 without a result: it is handed back with a checkpoint\n"
    );
    assert_eq!(
        settled("a", "t-0001", Yield::Silent),
        "a never called Hypha, so the run does not count against t-0001: its trace says why\n"
    );
    assert_eq!(
        silent("a"),
        "a never called Hypha, so nothing was planned, reviewed or tidied: its trace says why\n"
    );
}

#[test]
fn a_planner_and_a_reviewer_are_heard_by_what_they_changed() {
    assert_eq!(planned("a", 0, 0), "a added nothing to the plan\n");
    assert_eq!(planned("a", 1, 0), "a planned: 1 node added, 0 statuses changed\n");
    assert_eq!(planned("a", 3, 1), "a planned: 3 nodes added, 1 status changed\n");
    assert_eq!(planned("a", 0, 2), "a planned: 0 nodes added, 2 statuses changed\n");
    assert_eq!(reviewed("a", 0), "a settled no finding\n");
    assert_eq!(reviewed("a", 1), "a reviewed: 1 finding settled\n");
    assert_eq!(reviewed("a", 2), "a reviewed: 2 findings settled\n");
}

#[test]
fn a_tidier_is_heard_by_the_nodes_it_retired() {
    assert_eq!(tidied("a", 0), "a retired no node\n");
    assert_eq!(tidied("a", 1), "a tidied: 1 node retired\n");
    assert_eq!(tidied("a", 4), "a tidied: 4 nodes retired\n");
}

#[test]
fn the_tidy_role_merges_drops_and_retracts_through_the_usual_verbs_and_concludes_nothing() {
    assert_eq!(TIDY.name, "tidy");
    assert_eq!(TIDY.actions, ["show", "find", "add", "update"]);
    assert_eq!(TIDY.heading, "WHAT TO TIDY");
    let text = brief(&hypha_domain::profiles::usual(&TIDY), &USUAL, "b", "3 items to tidy\n");
    for wanted in [
        "\n\nWHAT TO TIDY\n3 items to tidy\n\n",
        "hypha add finding \"<merged title>\" --refs <the refs of all of them> --link supersedes:<each of them>",
        "hypha update <task> --status dropped --reason \"<why it is moot>\"",
        "--status retracted --reason \"<what the evidence shows>\"",
        "never retract or supersede a node you did not read",
        "at most 20 nodes in one run",
        "tidied: stop once each set is merged",
        "nothing to tidy: stop",
    ] {
        assert!(text.contains(wanted), "{wanted}\n{text}");
    }
}

#[test]
fn a_trace_and_a_task_under_review_are_named_for_the_reader() {
    assert_eq!(
        traced("/p/.hypha/traces/a.log"),
        "what its command writes is kept in /p/.hypha/traces/a.log\n"
    );
    let task = Node {
        criterion: "tables load".to_owned(),
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    assert_eq!(
        under_review(&task),
        "t-0001 \"Parse tables\" is settled, and the findings below are what it left. Each waits for a second pair of \
         eyes.\ndone when: tables load\n"
    );
}

#[test]
fn a_run_without_a_result_leaves_a_note_that_fits_a_checkpoint() {
    assert_eq!(
        unfinished("a ended with exit code 1\n"),
        "the run ended before it concluded: a ended with exit code 1"
    );
    let long = unfinished(&"x".repeat(900));
    assert_eq!(long.chars().count(), 400);
    assert!(REMAINING.starts_with("see what the run left"), "{REMAINING}");
}

#[test]
fn a_run_that_was_lost_says_what_was_freed_and_how_it_ended() {
    assert_eq!(
        reclaimed("a3", &["t-0001".to_owned(), "t-0002".to_owned()], true),
        "a3's run stopped before it was settled: t-0001 is open again, t-0002 is open again, planning is free again"
    );
    assert_eq!(
        reclaimed("a3", &[], true),
        "a3's run stopped before it was settled: planning is free again"
    );
    assert_eq!(reclaimed("a3", &[], false), "a3's run stopped before it was settled");
    assert!(
        LOST_HOW.starts_with("the run stopped before Hypha settled it"),
        "{LOST_HOW}"
    );
    assert_eq!(
        taken_back("a3"),
        "a3's run was reclaimed before its command ended: Hypha settled it then\n"
    );
}

#[test]
fn the_planner_is_told_to_break_each_deadlock_before_it_plans_on() {
    let rule = PLAN.rules.iter().find(|rule| rule.starts_with("A DEADLOCK"));
    assert!(rule.is_some_and(|rule| rule.contains("break each with the command it names, then plan on")));
    assert!(WORK.rules.iter().all(|rule| !rule.contains("DEADLOCK")));
}
