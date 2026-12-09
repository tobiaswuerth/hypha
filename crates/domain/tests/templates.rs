use std::error::Error;

use hypha_domain::answers::Code;
use hypha_domain::templates::{Template, merged, templates};

fn template(name: &str, command: &str) -> Template {
    Template {
        name: name.to_owned(),
        command: command.to_owned(),
    }
}

#[test]
fn each_entry_has_a_name_in_brackets_and_a_command_under_it() -> Result<(), Box<dyn Error>> {
    let text = "# my agents\n\n[fast]\nagent --brief {brief}\n\n[slow]\nagent {file}\n  --model {model}  \n# aside\n";
    assert_eq!(
        templates(text)?,
        [
            template("fast", "agent --brief {brief}"),
            template("slow", "agent {file} --model {model}")
        ]
    );
    Ok(())
}

#[test]
fn a_file_without_entries_offers_none() -> Result<(), Box<dyn Error>> {
    assert_eq!(templates("")?, Vec::<Template>::new());
    assert_eq!(templates("# nothing yet\n\n")?, Vec::<Template>::new());
    Ok(())
}

#[test]
fn a_malformed_file_is_refused_with_the_line_and_the_fix() -> Result<(), Box<dyn Error>> {
    let cases = [
        (
            "agent {brief}\n",
            "templates.txt line 1: a command stands before any [name]: put a line like [mine] above it",
        ),
        (
            "[]\nagent {brief}\n",
            "templates.txt line 1: [] names no template: write a name between the brackets, like [mine]",
        ),
        (
            "# c\n[a b]\nagent {brief}\n",
            "templates.txt line 2: \"a b\" cannot name a template: use 1 to 32 letters, digits, - or _",
        ),
        (
            "[a]\n[b]\nx {brief}\n",
            "templates.txt line 1: [a] has no command: write the command under it, or remove the line",
        ),
        (
            "[a]\n",
            "templates.txt line 1: [a] has no command: write the command under it, or remove the line",
        ),
        (
            "[a]\nx {brief}\n[a]\ny {brief}\n",
            "templates.txt line 3: [a] is there twice: rename or remove one",
        ),
        (
            "[a\nx {brief}\n",
            "templates.txt line 1: \"[a\" is no [name] line: close the bracket and write nothing after it, like [mine]",
        ),
        (
            "[a] trailing\nx {brief}\n",
            "templates.txt line 1: \"[a] trailing\" is no [name] line: close the bracket and write nothing after it, like [mine]",
        ),
        (
            "[a]\nx\0y {brief}\n",
            "templates.txt line 2: the command has a control character: remove it",
        ),
        (
            "[a]\nx\u{7f}y {brief}\n",
            "templates.txt line 2: the command has a control character: remove it",
        ),
        (
            "[a]\rx {brief}\r",
            "templates.txt has line ends of a lone CR: save it with LF or CRLF line ends",
        ),
    ];
    for (text, said) in cases {
        let refused = templates(text).err().ok_or("accepted")?;
        assert_eq!(refused.code, Code::Argument, "{text:?}");
        assert_eq!(refused.message, said, "{text:?}");
    }
    Ok(())
}

#[test]
fn the_users_entries_come_first_and_win_by_name_over_the_built_in_ones() {
    let user = [template("alpha", "mine {brief}"), template("extra", "x {brief}")];
    let built_in = [template("beta", "b {brief}"), template("alpha", "b2 {brief}")];
    assert_eq!(
        merged(&user, &built_in),
        [
            template("alpha", "mine {brief}"),
            template("extra", "x {brief}"),
            template("beta", "b {brief}")
        ]
    );
    assert_eq!(merged(&[], &built_in), built_in);
    assert_eq!(merged(&user, &[]), user);
}

#[test]
fn a_byte_order_mark_a_tab_and_crlf_line_ends_are_fine() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        templates("\u{feff}[mine]\r\nagent\t{brief}\r\n")?,
        [template("mine", "agent\t{brief}")]
    );
    Ok(())
}
