use hypha_domain::answers::Code;
use hypha_domain::profiles::{
    Filling, PLAN, WORK, allows, barred, filled, named, quoted, role, tools_file, usual, written,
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
        usual.prompt.starts_with("HOW TO WORK\n- Do this one task."),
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
        text.starts_with("model: small\narguments: --effort low\nactions: show, find, add, conclude\n---\n"),
        "{text}"
    );
    let back = role(&WORK, Some(&text)).map_err(|failure| failure.message)?;
    assert_eq!(back.model, made.model);
    assert_eq!(back.arguments, made.arguments);
    assert_eq!(back.actions, made.actions);
    assert_eq!(back.prompt, made.prompt);
    assert!(back.edited);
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
        tools_file("/bin/hypha", "a1", "work"),
        "{\"mcpServers\":{\"hypha\":{\"command\":\"/bin/hypha\",\"args\":[\"mcp\"],\"env\":{\"HYPHA_AGENT\":\"a1\",\
         \"HYPHA_ROLE\":\"work\"}}}}\n"
    );
}

#[test]
fn text_is_quoted_as_json() {
    assert_eq!(quoted("plain"), "\"plain\"");
    assert_eq!(quoted("C:\\bin \"x\"\n\t\r"), "\"C:\\\\bin \\\"x\\\"\\n\\t\\r\"");
    assert_eq!(quoted("a\u{1}b\u{7f}é"), "\"a\\u0001b\\u007fé\"");
}
