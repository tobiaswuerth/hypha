use xtask::scan::{Scanned, attributes, paths, scan, words};

fn code(text: &str) -> String {
    scan(text).code
}

#[test]
fn code_without_text_or_comments_stays_as_it_is() {
    let text = "fn longest<'a>(one: &'a str) -> &'a str {\n    'outer: loop {\n        break 'outer one;\n    }\n}\n";
    assert_eq!(
        scan(text),
        Scanned {
            code: text.to_owned(),
            comments: Vec::new()
        }
    );
}

#[test]
fn comments_leave_the_code_and_keep_their_lines() {
    let scanned = scan("let one = 1; // first\n/* second\n   /* nested */ still */ let two = 2;\n/// third\n");
    assert_eq!(scanned.code, "let one = 1; \n\n let two = 2;\n\n");
    assert_eq!(scanned.comments, [1, 2, 4]);
}

#[test]
fn a_comment_may_end_with_the_text() {
    assert_eq!(
        scan("// to the end"),
        Scanned {
            code: String::new(),
            comments: vec![1]
        }
    );
    assert_eq!(
        scan("let one = 1; /* open /* twice */"),
        Scanned {
            code: "let one = 1; ".to_owned(),
            comments: vec![1]
        }
    );
}

#[test]
fn strings_leave_the_code_and_what_they_hold_is_no_comment() {
    assert_eq!(
        scan("let link = \"https://example.org\"; let quote = \"say \\\"hi\\\" // no\";\n").comments,
        [0_usize; 0]
    );
    assert_eq!(code("let link = \"https://example.org\";\n"), "let link = ;\n");
    assert_eq!(code("let lines = \"one\ntwo\";\n"), "let lines = \n;\n");
    assert_eq!(code("let open = \"never closed"), "let open = ");
}

#[test]
fn raw_strings_end_at_their_own_hashes() {
    assert_eq!(code("let raw = r\"// one\"; let two = 2;"), "let raw = ; let two = 2;");
    assert_eq!(
        code("let raw = br#\"a \"quoted\" // word\"#; let two = 2;"),
        "let raw = b; let two = 2;"
    );
    assert_eq!(code("let raw = r##\"one \"# two\"##;"), "let raw = ;");
    assert_eq!(code("let open = r#\"never closed\""), "let open = ");
}

#[test]
fn a_raw_name_is_no_raw_string() {
    assert_eq!(code("let r#type = 1;"), "let r#type = 1;");
}

#[test]
fn characters_leave_the_code_and_lifetimes_stay() {
    assert_eq!(
        code("let quote = '\"'; let slash = '/'; let tick = '\\''; let wide = '\\u{2F}';"),
        "let quote = ; let slash = ; let tick = ; let wide = ;"
    );
    assert_eq!(code("impl<'a> Holder<'a> {}"), "impl<'a> Holder<'a> {}");
    assert_eq!(code("let open = '\\"), "let open = ");
}

#[test]
fn a_line_splits_into_words_and_into_paths_that_keep_their_colons() {
    let line = "places.iter().any(std::path::Path::exists_now)";
    let found: Vec<&str> = words(line).filter(|word| !word.is_empty()).collect();
    assert_eq!(found, ["places", "iter", "any", "std", "path", "Path", "exists_now"]);
    let found: Vec<&str> = paths(line).filter(|path| !path.is_empty()).collect();
    assert_eq!(found, ["places", "iter", "any", "std::path::Path::exists_now"]);
}

#[test]
fn an_attribute_spans_its_brackets_however_deep_and_however_many_lines() {
    assert_eq!(
        attributes("fn one() {}\n#[a([1, [2]],\n  b)]\nfn two() {}\n"),
        [(2, "#[a([1, [2]],\n  b)]".to_owned())]
    );
    assert_eq!(attributes("#![a("), [(1, "#![a(".to_owned())]);
}
