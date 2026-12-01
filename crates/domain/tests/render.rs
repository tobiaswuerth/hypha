use hypha_domain::ago::MINUTE;
use hypha_domain::fields::MOST_TITLE_CHARS;
use hypha_domain::kinds::Kind;
use hypha_domain::render::line::{header, line, markers};
use hypha_domain::render::lists::{BAR, DOT, LABEL_WIDTH, brief, cut, more, number, section, tally};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Marker, Node};

const NOW: i64 = 50_000;

fn claimed(lease_until: i64) -> Node {
    Node {
        status: Status::Claimed,
        area: "ingest/pdf".to_owned(),
        claim: Some(Claim {
            owner: "b".to_owned(),
            session: 7,
            lease_until,
            taken_at: NOW - 40 * MINUTE,
        }),
        ..Node::new("t-9k2q", Kind::Task, "Handle merged cells")
    }
}

fn lines(count: usize) -> Vec<String> {
    (1..=count).map(|number| format!("line {number}")).collect()
}

#[test]
fn a_node_reads_as_one_line_of_id_kind_status_area_and_title() {
    let finding = Node {
        area: "ingest/pdf".to_owned(),
        ..Node::new("f-31cq", Kind::Finding, "Column spans appear only with ruling lines")
    };
    assert_eq!(
        line(&finding, &[]),
        "f-31cq finding stated ingest/pdf \"Column spans appear only with ruling lines\""
    );
}

#[test]
fn a_node_without_an_area_leaves_it_out() {
    let goal = Node::new("g-1a2b", Kind::Goal, "Tables reach the warehouse");
    assert_eq!(line(&goal, &[]), "g-1a2b goal open \"Tables reach the warehouse\"");
}

#[test]
fn markers_follow_the_line_in_their_order() {
    let finding = Node::new("f-31cq", Kind::Finding, "Spans need lines");
    assert_eq!(
        line(&finding, &[Marker::Review, Marker::NoEvidence]),
        "f-31cq finding stated \"Spans need lines\" [review] [no evidence]"
    );
}

#[test]
fn a_live_claim_is_marked_with_its_owner_and_time_left() {
    let task = claimed(NOW + 12 * MINUTE);
    assert_eq!(
        line(&task, &markers(&task, NOW)),
        "t-9k2q task claimed ingest/pdf \"Handle merged cells\" [claimed by b, 12 min left]"
    );
}

#[test]
fn an_expired_lease_and_a_review_are_marked() {
    let task = Node {
        review: true,
        ..claimed(NOW)
    };
    assert_eq!(markers(&task, NOW), [Marker::Review, Marker::LeaseExpired]);
    assert_eq!(markers(&Node::new("q-1", Kind::Question, "Why?"), NOW), []);
}

#[test]
fn a_header_shows_version_and_priority() {
    let task = Node {
        version: 7,
        priority: 1,
        ..claimed(NOW)
    };
    assert_eq!(header(&task), "t-9k2q task claimed v7 p1 \"Handle merged cells\"");
}

#[test]
fn a_cut_list_says_how_many_more_and_the_call_that_shows_them() {
    assert_eq!(
        cut(&lines(5), 3, "hypha next --count 10"),
        ["line 1", "line 2", "line 3", "2 more: hypha next --count 10"]
    );
    assert_eq!(more(12, "hypha find --since 40"), "12 more: hypha find --since 40");
}

#[test]
fn a_list_within_its_budget_is_not_cut() {
    assert_eq!(cut(&lines(3), 3, "next"), lines(3));
    assert_eq!(cut(&[], 3, "next"), Vec::<String>::new());
    assert_eq!(cut(&lines(2), 0, "hypha review"), ["2 more: hypha review"]);
}

#[test]
fn a_section_aligns_its_lines_after_the_label() {
    assert_eq!(section("YOU", &lines(2)), "YOU        line 1\n           line 2\n");
    assert_eq!(
        section("SINCE YOUR LAST CALL", &["nothing new".to_owned()]),
        "SINCE YOUR LAST CALL  nothing new\n"
    );
    assert_eq!(section("READY", &[]), "READY\n");
    assert_eq!(LABEL_WIDTH, "ATTENTION".len());
}

#[test]
fn parts_of_a_line_are_joined_by_dots_and_items_by_bars() {
    assert_eq!(["p1", "unblocks 3"].join(DOT), "p1 · unblocks 3");
    assert_eq!(["a", "b"].join(BAR), "a | b");
}

#[test]
fn a_number_takes_the_noun_that_fits_it() {
    assert_eq!(number(1, "stale claim", "stale claims"), "1 stale claim");
    assert_eq!(number(0, "node", "nodes"), "0 nodes");
    assert_eq!(number(3, "node", "nodes"), "3 nodes");
}

#[test]
fn a_tally_counts_kinds_in_their_order() {
    let kinds = [
        Kind::Finding,
        Kind::Task,
        Kind::Finding,
        Kind::Hypothesis,
        Kind::Finding,
    ];
    assert_eq!(tally(&kinds), "1 task, 1 hypothesis, 3 findings");
    assert_eq!(tally(&[]), "");
}

#[test]
fn a_brief_keeps_the_first_line_up_to_a_title_and_names_the_call_that_shows_the_rest() {
    assert_eq!(brief("all tables load", "hypha show g-1"), "all tables load");
    assert_eq!(brief("", "hypha show g-1"), "");
    assert_eq!(
        brief("Line one\nSECOND LINE", "hypha show g-1"),
        "Line one… (hypha show g-1)"
    );
    let long = format!("{} tail", "é".repeat(MOST_TITLE_CHARS - 1));
    assert_eq!(
        brief(&long, "hypha show t-1"),
        format!("{}… (hypha show t-1)", "é".repeat(MOST_TITLE_CHARS - 1))
    );
    let exact = "é".repeat(MOST_TITLE_CHARS);
    assert_eq!(brief(&exact, "hypha show t-1"), exact);
}
