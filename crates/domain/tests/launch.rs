use hypha_domain::answers::Code;
use hypha_domain::launch::{MOST_NAME_CHARS, Placeholders, agent_name, argv, launched};

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

const VALUES: Placeholders<'static> = Placeholders {
    name: "a",
    folder: "/home/me/shop",
    hypha: "/bin/hypha",
};

#[test]
fn an_agent_is_named_with_letters_digits_hyphens_and_underscores() {
    for name in ["a", "b2", "review-bot", "Agent_7", &"x".repeat(MOST_NAME_CHARS)] {
        assert_eq!(agent_name(name), Ok(()), "{name}");
    }
    for name in [
        "",
        "all",
        "two words",
        "a;b",
        "ä",
        "a\"b",
        &"x".repeat(MOST_NAME_CHARS + 1),
    ] {
        let refused = agent_name(name).err();
        assert_eq!(
            refused.as_ref().map(|failure| failure.code),
            Some(Code::Argument),
            "{name}"
        );
    }
    let refused = agent_name("a b").err().map(|failure| failure.message);
    assert_eq!(
        refused.as_deref(),
        Some(
            "\"a b\" cannot name an agent: use 1 to 32 letters, digits, - or _, like a, b2 or review-bot, and not all"
        )
    );
}

#[test]
fn the_terminal_template_takes_the_name_the_folder_hypha_and_the_command() {
    let command = words("claude --append-system-prompt you-are-{name}");
    assert_eq!(
        argv(&words("{hypha} run {name} -- {command}"), &command, &VALUES),
        words("/bin/hypha run a -- claude --append-system-prompt you-are-a")
    );
    let script = vec![
        "osascript".to_owned(),
        "-e".to_owned(),
        "do script \"cd '{folder}' && '{hypha}' run {name} -- {command}\"".to_owned(),
    ];
    assert_eq!(
        argv(&script, &words("claude --model haiku"), &VALUES),
        [
            "osascript",
            "-e",
            "do script \"cd '/home/me/shop' && '/bin/hypha' run a -- claude --model haiku\""
        ]
    );
}

#[test]
fn a_launch_says_what_runs_and_how_to_end_it() {
    assert_eq!(
        launched("a", &words("claude --model haiku")),
        "started a in a new terminal: it runs claude --model haiku until hypha stop a ends it"
    );
}
