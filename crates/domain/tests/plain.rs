use hypha_domain::answers::Code;
use hypha_domain::fields::{plain, title};

#[test]
fn plain_text_keeps_its_lines_and_tabs_and_ends_each_line_with_a_newline_alone() {
    assert_eq!(
        plain("body", "one\r\ntwo\tthree\n").ok().as_deref(),
        Some("one\ntwo\tthree\n")
    );
    assert_eq!(
        plain("title", "Caf\u{e9} \u{fc}n\u{ef}code \u{65e5}\u{672c} \u{1f600}")
            .ok()
            .as_deref(),
        Some("Caf\u{e9} \u{fc}n\u{ef}code \u{65e5}\u{672c} \u{1f600}")
    );
    assert_eq!(plain("title", "").ok().as_deref(), Some(""));
}

#[test]
fn a_control_character_or_a_turn_of_the_writing_direction_is_refused_by_its_code_point() {
    let cases = [
        ("Fix it\u{1b}]0;owned\u{7}", "U+001B"),
        ("ring\u{7}", "U+0007"),
        ("nul\u{0}", "U+0000"),
        ("over\rwritten", "U+000D"),
        ("back\u{8}space", "U+0008"),
        ("\u{7f}", "U+007F"),
        ("\u{9b}31m", "U+009B"),
        ("flip\u{202a}", "U+202A"),
        ("flip\u{202e}txt.exe", "U+202E"),
        ("isolate\u{2066}", "U+2066"),
        ("isolate\u{2069}", "U+2069"),
    ];
    for (text, shown) in cases {
        let failure = plain("title", text).err();
        assert_eq!(
            failure.map(|failure| (failure.code, failure.message)),
            Some((
                Code::Argument,
                format!("--title holds the control character {shown}: write it without control characters")
            )),
            "{text:?}"
        );
    }
    for kept in ["\u{2029}", "\u{2065}", "\u{206a}", "\u{2029}x"] {
        assert!(plain("title", kept).is_ok(), "{kept:?}");
    }
}

#[test]
fn a_title_is_one_line_whatever_character_would_break_it() {
    for broken in [
        "one\u{2028}two",
        "one\u{2029}two",
        "one\ntwo",
        "one\rtwo",
        "one\u{b}two",
        "one\u{c}two",
        "one\u{85}two",
    ] {
        assert_eq!(
            title(broken).err().map(|failure| failure.message),
            Some("a title is one line: put the rest in --body".to_owned()),
            "{broken:?}"
        );
    }
}

#[test]
fn a_title_without_a_letter_or_digit_is_refused_however_long_it_is() {
    for wordless in ["\u{200B}", " \u{2060}\u{FEFF} ", "---", "!? …"] {
        assert_eq!(
            title(wordless).err().map(|failure| failure.message),
            Some("a title needs a word: say in one line what the node holds".to_owned()),
            "{wordless:?}"
        );
    }
    assert_eq!(title("5 %"), Ok("5 %".to_owned()));
    assert_eq!(title("日本"), Ok("日本".to_owned()));
}
