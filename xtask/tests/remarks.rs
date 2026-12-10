mod common;

use common::{problems, sound};
use xtask::remarks::{MARKED, SCRIPTED, STYLED};
use xtask::sources::REMARK;
use xtask::workspace::{PAGE_KINDS, Source, Workspace};

fn page(path: &str, text: &str) -> Vec<String> {
    let workspace = Workspace {
        pages: vec![Source {
            path: format!("crates/web/page/{path}"),
            text: text.to_owned(),
        }],
        ..sound(&[], &[])
    };
    problems(&workspace)
}

fn named(path: &str, lines: &[usize]) -> Vec<String> {
    lines
        .iter()
        .map(|line| format!("crates/web/page/{path}:{line}: {REMARK}"))
        .collect()
}

#[test]
fn a_comment_in_a_style_sheet_or_in_markup_is_named_with_its_line() {
    assert_eq!(
        page("board.css", "a {\n  color: red;\n}\n/* the board */\n"),
        named("board.css", &[4])
    );
    assert_eq!(
        page(
            "board.css",
            "a::before {\n  content: \"/* no */\";\n  quotes: '/*' '*/';\n}\n"
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        page("index.html", "<p>one</p>\n<!-- the list -->\n"),
        named("index.html", &[2])
    );
    assert_eq!(page("icon.svg", "<svg><!-- one --></svg>\n"), named("icon.svg", &[1]));
    assert_eq!(
        page("index.html", "<p>one</p>\n<!-->\n<p title=\"two\""),
        named("index.html", &[2])
    );
    assert_eq!(page("board.css", "a {}\n/* open"), named("board.css", &[2]));
}

#[test]
fn a_comment_in_a_script_is_named_wherever_it_stands() {
    let script = "const one = 1; // note\n// note\nconst two = 2;\n/* note */\nconst half = one / 2; // note\n";
    assert_eq!(page("app.js", script), named("app.js", &[1, 2, 4, 5]));
    assert_eq!(page("app.js", "const one = 1;\n/**/\n"), named("app.js", &[2]));
}

#[test]
fn jsdoc_holds_tags_only_and_any_other_line_is_a_comment() {
    let tags = "/** @type {number} */\nconst one = 1;\n/**\n * @param {string} two\n * @returns {string}\n \
                */\nfunction two(two) {\n  return two;\n}\n";
    assert_eq!(page("app.js", tags), Vec::<String>::new());
    let prose = "/** The first. */\nconst one = 1;\n/**\n * @param {string} two\n * the second\n */\nfunction \
                 two(two) {\n  return two;\n}\n/** */\n";
    assert_eq!(page("app.js", prose), named("app.js", &[1, 3, 10]));
    assert_eq!(
        page(
            "types/view.d.ts",
            "export interface One {\n  /** How many. */\n  one: number;\n}\n"
        ),
        named("types/view.d.ts", &[2])
    );
}

#[test]
fn what_strings_templates_and_patterns_hold_is_no_comment() {
    let script = "const url = 'https://example.com';\nconst glob = \"**/*.rs\";\nconst both = `// ${'/*'} \
                  */`;\nconst nested = `a ${`b ${'//'}`} c ${{ one: 1 }.one}`;\nconst slash = /\\/\\//u;\nconst \
                  within = /[/*]/u;\nconst ratio = (one / two) / three;\nconst ended = `\\`` + '\\'//' + \
                  \"\\\"/*\";\nfunction slashes() {\n  return /\\/\\//u.test(url);\n}\nconst [first] = [/\\//u];\n";
    assert_eq!(page("app.js", script), Vec::<String>::new());
    assert_eq!(page("app.js", "const open = 'one\n// two\n"), named("app.js", &[2]));
    assert_eq!(page("app.js", "const open = /one\n// two\n"), named("app.js", &[2]));
    assert_eq!(page("app.js", "const open = `one ${`two"), Vec::<String>::new());
    assert_eq!(page("app.js", "const open = 'one"), Vec::<String>::new());
    assert_eq!(page("app.js", "const open = /one"), Vec::<String>::new());
}

#[test]
fn a_file_of_a_kind_the_page_does_not_script_is_not_read_for_comments() {
    assert_eq!(page("notes.txt", "// one\n/* two */\n"), Vec::<String>::new());
}

#[test]
fn a_comment_inside_a_template_expression_is_named_and_a_pattern_there_hides_nothing() {
    let script =
        "const t = `${ /`/.source }`;\n// one\nconst u = `${a /* two */}`;\nconst v = `${\n  // three\n  b\n}`;\n";
    assert_eq!(page("app.js", script), named("app.js", &[2, 3, 5]));
}

#[test]
fn a_pattern_after_the_head_of_a_statement_and_a_division_after_an_operand_are_told_apart() {
    let script = "while (a) /'/.test(b); // one\nfor (;;) /'/.test(a); // two\nif (a) /\\/\\//.test('x');\nx = \
                  a++ /2; // three\nx = a-- / 2; // four\nx = a.return / 2; // five\nx = a instanceof /'/; // six\n\
                  x = f(a) / 2; // seven\n";
    assert_eq!(page("app.js", script), named("app.js", &[1, 2, 4, 5, 6, 7, 8]));
}

#[test]
fn a_string_continued_over_a_line_ending_of_two_characters_hides_no_comment() {
    assert_eq!(
        page("app.js", "x = 'abc\\\r\n// still the string';\r\n"),
        Vec::<String>::new()
    );
}

#[test]
fn jsdoc_holds_known_tags_with_a_type_and_a_name_and_no_prose() {
    let kept = "/** @param {string} one @param {{ two: number }} [two] */\n/**\n * @typedef {import('./x.js').Y} \
                Z\n * @template T\n * @returns {T}\n * @override\n */\n";
    assert_eq!(page("app.js", kept), Vec::<String>::new());
    for prose in [
        "/** @ prose here */\n",
        "/**\n * @@@ more\n */\n",
        "/** @description what it does */\n",
        "/** @param {string} one the first */\n",
        "/** @returns {string} the name */\n",
        "/** @type {number */\n",
    ] {
        assert_eq!(page("app.js", prose), named("app.js", &[1]), "{prose:?}");
    }
}

#[test]
fn markup_names_the_comments_of_its_scripts_and_styles_and_passes_what_holds_no_comment() {
    let markup = "<a title=\"<!-- x -->\">one</a>\n<script>var a = \"<!--\"; // two\n</script>\n<style>p { color: red; \
                  } /* three */</style>\n<textarea><!-- x --></textarea>\n<!--->\n<svg><![CDATA[ <!-- x --> \
                  ]]></svg>\n<!-- a --!> b\n";
    assert_eq!(page("index.html", markup), named("index.html", &[2, 4, 6, 8]));
}

#[test]
fn a_url_in_a_style_sheet_is_no_comment() {
    let sheet = "a { background: url(//example.com/*a*/b.png); }\nb { mask: url( data:x/*a*/ ); }\n/* c */\n";
    assert_eq!(page("board.css", sheet), named("board.css", &[3]));
}

#[test]
fn every_kind_of_script_and_markup_is_read() {
    for path in ["one.mjs", "one.cjs", "one.jsx", "one.tsx", "one.mts", "one.cts"] {
        assert_eq!(page(path, "// one\n"), named(path, &[1]), "{path}");
    }
    for path in ["one.htm", "one.xml"] {
        assert_eq!(page(path, "<!-- one -->\n"), named(path, &[1]), "{path}");
    }
}

#[test]
fn every_kind_the_page_is_read_for_is_a_kind_the_scan_reads_and_back() {
    let read: Vec<&str> = SCRIPTED.into_iter().chain(STYLED).chain(MARKED).collect();
    assert!(PAGE_KINDS.iter().all(|kind| read.contains(kind)), "{PAGE_KINDS:?}");
    assert!(read.iter().all(|kind| PAGE_KINDS.contains(kind)), "{read:?}");
}
