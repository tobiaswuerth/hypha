use hypha_domain::answers::Code;
use hypha_domain::json::quoted;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::{room, sourced};
use hypha_domain::profiles::{
    DECIDE, Filling, MINUTES, PLAN, RETHINK, REVIEW, TIDY, WORK, allows, barred, filled, named, role, tools_file,
    usual, written,
};

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

const FILLING: Filling<'static> = Filling {
    brief: "Do {file} well",
    file: "/p/.hypha/briefs/a.md",
    tools: "/p/.hypha/tools/a.json",
    model: " small ",
    arguments: "--effort low \"two words\"",
};

#[test]
fn a_role_without_a_file_is_the_usual_one_of_its_profile() {
    let usual = usual(&WORK);
    assert!(!usual.edited);
    assert_eq!(usual.model, "");
    assert_eq!(usual.arguments, "");
    assert_eq!(usual.actions, ["show", "find", "add", "conclude"]);
    assert!(
        usual
            .prompt
            .starts_with("HOW TO WORK\n- Do this one task and nothing beyond it"),
        "{}",
        usual.prompt
    );
    assert!(
        usual
            .prompt
            .contains("\nHOW TO END\nEnd in one of these ways, then stop:\n- finished: "),
        "{}",
        usual.prompt
    );
    assert_eq!(role(&WORK, None), Ok(usual));
}

#[test]
fn a_file_without_a_rule_line_is_all_prompt() -> Result<(), String> {
    let made = role(&PLAN, Some("  Plan small.\nNothing else.\n\n")).map_err(|failure| failure.message)?;
    assert!(made.edited);
    assert_eq!(made.prompt, "Plan small.\nNothing else.\n");
    assert_eq!(made.actions, usual(&PLAN).actions);
    assert_eq!(made.model, "");
    Ok(())
}

#[test]
fn a_file_with_a_rule_line_sets_the_model_the_arguments_and_the_actions() -> Result<(), String> {
    let text = "model: small\n\narguments:  --effort low \nactions: show, find ,,update\n  ---  \nPlan small.\n\nStop early.\n";
    let made = role(&PLAN, Some(text)).map_err(|failure| failure.message)?;
    assert!(made.edited);
    assert_eq!(made.model, "small");
    assert_eq!(made.arguments, "--effort low");
    assert_eq!(made.actions, ["show", "find", "update"]);
    assert_eq!(made.prompt, "Plan small.\n\nStop early.\n");
    Ok(())
}

#[test]
fn a_setting_line_without_a_colon_or_with_an_unknown_name_is_refused() -> Result<(), String> {
    for text in ["colour: red\n---\nx\n", "model small\n---\nx\n"] {
        let refused = role(&WORK, Some(text)).err().ok_or("accepted a bad setting")?;
        assert_eq!(refused.code, Code::Argument, "{text}");
        assert!(
            refused.message.contains("above its --- line, which is no setting"),
            "{}",
            refused.message
        );
        assert!(
            refused.message.starts_with("the file of the work role has the line"),
            "{}",
            refused.message
        );
    }
    Ok(())
}

#[test]
fn a_role_written_and_read_again_is_the_same_role() -> Result<(), String> {
    let mut made = usual(&WORK);
    made.model = "small".to_owned();
    made.arguments = "--effort low".to_owned();
    let text = written(&made);
    assert!(
        text.starts_with(
            "model: small\narguments: --effort low\nactions: show, find, add, conclude\nminutes: 5\n---\n"
        ),
        "{text}"
    );
    let back = role(&WORK, Some(&text)).map_err(|failure| failure.message)?;
    assert_eq!(back.model, made.model);
    assert_eq!(back.arguments, made.arguments);
    assert_eq!(back.actions, made.actions);
    assert_eq!(back.minutes, made.minutes);
    assert_eq!(back.prompt, made.prompt);
    assert!(back.edited);
    Ok(())
}

#[test]
fn a_run_has_five_minutes_unless_the_file_of_its_role_sets_other_minutes() -> Result<(), String> {
    assert_eq!(MINUTES, 5);
    assert_eq!(usual(&WORK).minutes, MINUTES);
    let made = role(&WORK, Some("minutes: 8\n---\nWork.\n")).map_err(|failure| failure.message)?;
    assert_eq!(made.minutes, 8);
    assert!(written(&made).contains("\nminutes: 8\n---\n"), "{}", written(&made));
    let blank = role(&WORK, Some("minutes:\n---\nWork.\n")).map_err(|failure| failure.message)?;
    assert_eq!(blank.minutes, MINUTES);
    for wrong in ["0", "121", "five", "-3"] {
        let refused = role(&WORK, Some(&format!("minutes: {wrong}\n---\nx\n")))
            .err()
            .ok_or("accepted wrong minutes")?;
        assert_eq!(refused.code, Code::Argument, "{wrong}");
        assert_eq!(
            refused.message,
            format!("the file of the work role says minutes: {wrong}: write a whole number from 1 to 120")
        );
    }
    Ok(())
}

#[test]
fn only_the_roles_that_plan_add_tasks_and_only_a_few_in_one_run() -> Result<(), String> {
    assert_eq!(
        (PLAN.adds, RETHINK.adds, DECIDE.adds, WORK.adds, REVIEW.adds, TIDY.adds),
        (true, true, true, false, false, false)
    );
    assert_eq!(room(&PLAN, 2, 3), Ok(()));
    assert_eq!(room(&PLAN, 4, 5), Ok(()));
    assert_eq!(
        room(&RETHINK, 5, 5).err().map(|failure| failure.message),
        Some(
            "this rethink run added 5 tasks, the most one run adds: stop here, and the next round plans on from their \
             results"
                .to_owned()
        )
    );
    let full = room(&PLAN, 3, 3).err().ok_or("a fourth task was let in")?;
    assert_eq!(full.code, Code::Refused);
    assert_eq!(
        full.message,
        "this plan run added 3 tasks, the most one run adds: stop here, and the next round plans on from their results"
    );
    let worker = room(&WORK, 0, 3).err().ok_or("a worker added a task")?;
    assert_eq!(
        worker.message,
        "a work run adds no tasks: if your task is too big, end with hypha conclude --release --remaining \"<its \
         parts>\", and the planner splits it"
    );
    Ok(())
}

#[test]
fn a_task_a_planning_run_adds_says_what_it_follows_from() -> Result<(), String> {
    let from = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<String>>();
    for planner in [&PLAN, &RETHINK] {
        let bare = sourced(planner, None, &[])
            .err()
            .ok_or("a task from nowhere was let in")?;
        assert_eq!(bare.code, Code::Argument);
        assert_eq!(
            bare.message,
            "say where this task comes from: --from names the findings and tasks it follows from, several when \
             several did, or the goal when it follows from nothing done yet"
        );
        assert!(sourced(planner, Some(Kind::Goal), &[]).is_err());
        assert_eq!(sourced(planner, None, &from(&["f-1a2b", "t-3c4d"])), Ok(()));
        assert_eq!(
            sourced(planner, Some(Kind::Task), &[]),
            Ok(()),
            "a part follows from its task"
        );
    }
    assert_eq!(sourced(&WORK, None, &[]), Ok(()));
    Ok(())
}

#[test]
fn a_list_of_names_splits_at_commas_and_drops_blanks() {
    assert_eq!(named("a, b ,,c,"), ["a", "b", "c"]);
    assert_eq!(named(""), Vec::<String>::new());
}

#[test]
fn a_role_allows_its_actions_and_refuses_the_rest_with_the_list() {
    let planner = usual(&PLAN);
    assert!(allows(&planner, "add"));
    assert!(!allows(&planner, "conclude"));
    let refused = barred(&planner, "conclude");
    assert_eq!(refused.code, Code::Refused);
    assert_eq!(
        refused.message,
        "the plan role cannot call hypha conclude: this run may call show, find, add, update"
    );
}

#[test]
fn the_command_gets_the_brief_the_file_the_tools_the_model_and_the_arguments() -> Result<(), String> {
    let command = words(&[
        "agent",
        "--model={model}",
        "--mcp",
        "{mcp}",
        "{arguments}",
        "--prompt",
        "{brief}",
        "@{file}",
    ]);
    let argv = filled(&command, &FILLING).map_err(|failure| failure.message)?;
    assert_eq!(
        argv,
        [
            "agent",
            "--model=small",
            "--mcp",
            "/p/.hypha/tools/a.json",
            "--effort",
            "low",
            "two words",
            "--prompt",
            "Do {file} well",
            "@/p/.hypha/briefs/a.md"
        ]
    );
    Ok(())
}

#[test]
fn a_command_that_names_no_model_runs_without_one() -> Result<(), String> {
    let none = Filling { model: "", ..FILLING };
    let argv = filled(&words(&["agent", "{file}"]), &none).map_err(|failure| failure.message)?;
    assert_eq!(argv, ["agent", "/p/.hypha/briefs/a.md"]);
    Ok(())
}

#[test]
fn a_command_that_names_a_model_when_none_is_set_is_refused_with_the_way_to_set_one() -> Result<(), String> {
    let none = Filling { model: "  ", ..FILLING };
    let refused = filled(&words(&["agent", "-m", "{model}"]), &none)
        .err()
        .ok_or("filled without a model")?;
    assert_eq!(refused.code, Code::Missing);
    assert!(
        refused.message.starts_with("the command names {model}"),
        "{}",
        refused.message
    );
    assert!(
        refused.message.contains("hypha drive --model <name>"),
        "{}",
        refused.message
    );
    Ok(())
}

#[test]
fn the_tools_file_names_the_server_the_agent_and_its_role() {
    assert_eq!(
        tools_file("/bin/hypha", "a1", "work", 1_300),
        "{\"mcpServers\":{\"hypha\":{\"command\":\"/bin/hypha\",\"args\":[\"mcp\"],\"env\":{\"HYPHA_AGENT\":\"a1\",\
         \"HYPHA_ROLE\":\"work\",\"HYPHA_RUN_END\":\"1300\"}}}}\n"
    );
}

#[test]
fn text_is_quoted_as_json() {
    assert_eq!(quoted("plain"), "\"plain\"");
    assert_eq!(quoted("C:\\bin \"x\"\n\t\r"), "\"C:\\\\bin \\\"x\\\"\\n\\t\\r\"");
    assert_eq!(quoted("a\u{1}b\u{7f}é"), "\"a\\u0001b\\u007fé\"");
}
