use std::collections::BTreeSet;

use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::overview::{binds, cited, current, due, entry, of_project, sourced, succeeds};
use hypha_domain::render::tidy::matter;
use hypha_domain::statuses::Status;
use hypha_domain::tidy::{Mess, Project};
use hypha_domain::values::{HUMAN, Node};

fn summary(id: &str, area: &str, seq: i64, status: Status) -> Node {
    Node {
        area: area.to_owned(),
        created_seq: seq,
        status,
        ..Node::new(id, Kind::Summary, "Where the import stands")
    }
}

#[test]
fn the_summary_of_the_project_is_due_after_as_many_runs_as_the_policy_says_and_never_at_zero() {
    assert!(!due(0, 0));
    assert!(!due(0, 500));
    assert!(!due(50, 49));
    assert!(due(50, 50));
    assert!(due(50, 51));
    assert!(due(1, 1));
}

#[test]
fn the_summary_of_the_project_is_the_newest_current_summary_without_an_area() {
    let nodes = [
        summary("s-0001", "", 1, Status::Superseded),
        summary("s-0002", "", 3, Status::Current),
        summary("s-0003", "", 2, Status::Current),
        summary("s-0004", "ingest", 4, Status::Current),
        Node::new("f-0001", Kind::Finding, "Inserts are slow"),
    ];
    assert_eq!(current(&nodes).map(|node| node.id.as_str()), Some("s-0002"));
    assert!(of_project(&nodes[0]));
    assert!(!of_project(&nodes[3]));
    assert!(!of_project(&nodes[4]));
    assert_eq!(current(&nodes[3..]), None);
}

#[test]
fn the_sources_bind_an_agent_s_summary_of_the_project_and_leave_the_human_and_the_areas_free() {
    let whole = summary("s-0001", "", 1, Status::Current);
    let area = summary("s-0002", "ingest", 2, Status::Current);
    assert!(binds("a", &whole));
    assert!(!binds(HUMAN, &whole));
    assert!(!binds("a", &area));
    assert!(!binds(HUMAN, &area));
}

#[test]
fn the_ids_a_line_names_are_its_sources_and_each_line_needs_one_that_exists() {
    assert_eq!(
        cited("g-1a2b open: inserts are slow (f-31cq, hy-9k2q); t-, x-1, g-a b-c f-31cq."),
        ["g-1a2b", "f-31cq", "hy-9k2q", "g-a", "f-31cq"]
    );
    assert_eq!(cited("no ids here, a well-known re-run, g-1a-2b"), Vec::<&str>::new());
    assert_eq!(
        cited("g-bv8z_ok, g-bv8z-extra, f-31cq_ and _t-9k2q"),
        Vec::<&str>::new()
    );
    assert_eq!(cited("(g-bv8z)_ok f-31cq. t-9k2q"), ["g-bv8z", "f-31cq", "t-9k2q"]);
    let known: BTreeSet<String> = ["g-0001", "f-0001"].into_iter().map(str::to_owned).collect();
    assert_eq!(sourced("g-0001 open (f-0001)\n\n  \nf-0001 holds", &known), Ok(()));
    for empty in ["", "  \n\n "] {
        assert_eq!(
            sourced(empty, &known)
                .err()
                .map(|failure| (failure.code, failure.message)),
            Some((
                Code::Argument,
                "the summary of the project has no line: give it --body, one line per goal, each ending with the \
                 ids it rests on, like (g-1a2b, f-31cq)"
                    .to_owned()
            ))
        );
    }
    let bare = sourced("g-0001 open\nall is well", &known).err();
    assert_eq!(
        bare.map(|failure| (failure.code, failure.message)),
        Some((
            Code::Argument,
            "line 2 of the summary of the project names no node: end it with the ids it rests on, like (g-1a2b, \
             f-31cq), or leave the claim out"
                .to_owned()
        ))
    );
    let unknown = sourced("g-0001 waits on t-0009", &known).err();
    assert_eq!(
        unknown.map(|failure| failure.message),
        Some("the summary of the project names t-0009, which is no node: hypha find finds the id it means".to_owned())
    );
}

#[test]
fn a_brief_names_the_summary_of_the_project_with_its_age_and_says_the_graph_holds() {
    let made = summary("s-0002", "", 3, Status::Current);
    assert!(entry(&made, 1, "just now").contains(", written just now, 1 run ago: "));
    assert_eq!(
        entry(&made, 12, "3 h ago"),
        "THE PROJECT  s-0002 \"Where the import stands\" sums up the whole project, written 3 h ago, 12 runs ago: \
         hypha show s-0002 reads it first. Where it and the graph disagree, the graph holds."
    );
}

#[test]
fn a_tidy_run_for_the_project_gets_the_one_before_and_the_goals_and_nothing_else() {
    let before = Node {
        body: "g-0001 open (g-0001)\nf-0001 holds (f-0001)".to_owned(),
        ..summary("s-0001", "", 1, Status::Current)
    };
    let goals: Vec<Node> = (0..12)
        .map(|at| Node::new(&format!("g-{at:04}"), Kind::Goal, "Cut the import time"))
        .collect();
    let mess = Mess {
        moot: vec![Node::new("t-0001", Kind::Task, "Load")],
        project: Some(Project {
            previous: Some(before),
            runs: 40,
            goals: goals.clone(),
        }),
        ..Mess::default()
    };
    let text = matter(&mess);
    assert!(
        text.starts_with(
            "the summary of the whole project is due: 40 runs since the last one\n\nPROJECT  write the summary of the \
             whole project, as the PROJECT rule says; the other items wait for the next tidy run\n- the one before: \
             s-0001 summary current \"Where the import stands\"\n  g-0001 open (g-0001)\n  f-0001 holds (f-0001)\n- \
             g-0000 goal open \"Cut the import time\"\n"
        ),
        "{text}"
    );
    assert!(text.contains("- g-0009 goal open"), "{text}");
    assert!(!text.contains("g-0010"), "{text}");
    assert!(text.ends_with("- 2 more: hypha find --kind goal\n"), "{text}");
    assert!(!text.contains("MOOT"), "{text}");
    let first = matter(&Mess {
        project: Some(Project {
            previous: None,
            runs: 1,
            goals: goals.into_iter().take(1).collect(),
        }),
        ..Mess::default()
    });
    assert_eq!(
        first,
        "the summary of the whole project is due: 1 run since the start\n\nPROJECT  write the summary of the whole \
         project, as the PROJECT rule says; the other items wait for the next tidy run\n- g-0000 goal open \"Cut the \
         import time\"\n"
    );
}

#[test]
fn only_a_summary_of_the_project_supersedes_one_when_an_agent_links_it_and_the_human_stays_free() {
    let whole = summary("s-0001", "", 1, Status::Current);
    let next = summary("s-0002", "", 2, Status::Current);
    let area = summary("s-0003", "q2", 3, Status::Current);
    let other = summary("s-0004", "q3", 4, Status::Current);
    assert_eq!(succeeds("bot", &next, &whole), Ok(()));
    assert_eq!(succeeds(HUMAN, &area, &whole), Ok(()));
    assert_eq!(succeeds("bot", &area, &other), Ok(()));
    assert_eq!(succeeds("bot", &whole, &area), Ok(()));
    assert_eq!(
        succeeds("bot", &area, &whole)
            .err()
            .map(|failure| (failure.code, failure.message)),
        Some((
            Code::Refused,
            "s-0001 is the summary of the whole project, which only another summary of the whole project supersedes: \
             add that without --area, each line ending with the ids it rests on, like (g-1a2b, f-31cq)"
                .to_owned()
        ))
    );
}
