use hypha_domain::decisions::{
    Deciding, MOST_RECENT, YOURS, addressed, awaits_decision, awaits_follow_up, busy, deciding, decisions, latest,
    most, newest, reaches, yours,
};
use hypha_domain::jobs::Yield;
use hypha_domain::kinds::Kind;
use hypha_domain::profiles::{DECIDE, REVIEW};
use hypha_domain::render::decisions::matter;
use hypha_domain::statuses::Status;
use hypha_domain::values::{EVERYONE, HUMAN, Job, Node};

fn question(to: &str, status: Status) -> Node {
    Node {
        recipient: to.to_owned(),
        status,
        created_seq: 10,
        ..Node::new("q-0001", Kind::Question, "Which parser?")
    }
}

fn run(name: &str, node: &str, started_seq: i64, ended_at: i64) -> Job {
    Job {
        started_seq,
        ended_at,
        ..Job::new(name, DECIDE.name, node, 5)
    }
}

fn answer(author: &str, created_seq: i64) -> Node {
    Node {
        author: author.to_owned(),
        created_seq,
        ..Node::new("d-0001", Kind::Decision, "Use the streaming parser")
    }
}

fn node(id: &str, kind: Kind, area: &str, created_seq: i64) -> Node {
    Node {
        area: area.to_owned(),
        created_seq,
        status: kind.initial(),
        ..Node::new(id, kind, "Tables")
    }
}

#[test]
fn only_a_question_to_the_human_or_to_all_is_addressed_to_the_deciders() {
    assert!(addressed(&question(HUMAN, Status::Open)));
    assert!(addressed(&question(EVERYONE, Status::Open)));
    assert!(!addressed(&question("b", Status::Open)));
    assert!(!addressed(&question("", Status::Open)));
    let hint = Node {
        recipient: HUMAN.to_owned(),
        ..Node::new("h-0001", Kind::Hint, "Mind the cache")
    };
    assert!(!addressed(&hint));
}

#[test]
fn a_question_reaches_the_human_when_it_is_theirs_and_while_driven_only_after_the_decide_runs_left_it_open() {
    let count = |runs: usize, yours: bool| Deciding {
        question: "q-0001".to_owned(),
        runs,
        most: if yours { 3 } else { 2 },
        yours,
    };
    let open = |to: &str| question(to, Status::Open);
    assert!(reaches(&open(HUMAN), None, false));
    assert!(reaches(&open(HUMAN), Some(&count(0, false)), false));
    assert!(!reaches(&open(EVERYONE), None, false));
    assert!(!reaches(&open("b"), None, true));
    assert!(!reaches(&open(HUMAN), Some(&count(1, false)), true));
    assert!(reaches(&open(HUMAN), Some(&count(2, false)), true));
    assert!(!reaches(&open(EVERYONE), Some(&count(1, false)), true));
    assert!(reaches(&open(EVERYONE), Some(&count(2, false)), true));
    assert!(!reaches(&open(HUMAN), Some(&count(2, true)), true));
    assert!(reaches(&open(HUMAN), Some(&count(3, true)), true));
    assert!(!reaches(&question(HUMAN, Status::Answered), None, false));
    assert!(!reaches(&Node::new("t-0001", Kind::Task, "A task"), None, false));
}

#[test]
fn a_question_the_human_left_to_the_deciders_gets_one_more_run() {
    assert_eq!(most(&question(HUMAN, Status::Open), 5), 5);
    let asked = question(HUMAN, Status::Open);
    assert!(!yours(&asked));
    assert_eq!(most(&asked, 2), 2);
    let left = Node {
        tags: vec!["parser".to_owned(), YOURS.to_owned()],
        ..asked
    };
    assert!(yours(&left));
    assert_eq!(most(&left, 2), 3);
}

#[test]
fn a_run_counts_for_the_question_it_took_up_since_it_was_asked_and_once_it_is_over() {
    let asked = question(HUMAN, Status::Open);
    let jobs = [
        run("a", "q-0001", 12, 0),
        run("b", "q-0001", 11, 0),
        run("c", "q-0001", 12, 40),
        run("d", "q-0002", 12, 40),
        run("e", "q-0001", 9, 40),
        Job::new("f", REVIEW.name, "q-0001", 5),
    ];
    assert_eq!(
        decisions(&asked, &jobs),
        1,
        "only a run that ended with a result counts"
    );
    let at_once = [run("a", "q-0001", 10, 40)];
    assert_eq!(decisions(&asked, &at_once), 1);
}

#[test]
fn an_open_question_to_the_human_awaits_a_decision_until_enough_runs_left_it_open() {
    let asked = question(HUMAN, Status::Open);
    let one = [run("c", "q-0001", 12, 40)];
    let two = [run("c", "q-0001", 12, 40), run("d", "q-0001", 13, 50)];
    assert!(awaits_decision(&asked, &[], 2));
    assert!(awaits_decision(&asked, &one, 2));
    assert!(!awaits_decision(&asked, &two, 2));
    assert!(awaits_decision(&asked, &two, 3), "the policy allows a third run");
    assert!(!awaits_decision(&asked, &[], 0), "the policy asks the human at once");
    let left = Node {
        tags: vec![YOURS.to_owned()],
        ..asked.clone()
    };
    assert!(awaits_decision(&left, &two, 2));
    assert!(!awaits_decision(&question("b", Status::Open), &[], 2));
    assert!(!awaits_decision(&question(HUMAN, Status::Answered), &[], 2));
}

#[test]
fn what_the_view_needs_to_know_of_a_question_is_its_runs_its_most_and_whether_it_is_the_deciders() {
    let left = Node {
        tags: vec![YOURS.to_owned()],
        ..question(EVERYONE, Status::Open)
    };
    let jobs = [run("c", "q-0001", 12, 40)];
    assert_eq!(
        deciding(&left, &jobs, 2),
        Deciding {
            question: "q-0001".to_owned(),
            runs: 1,
            most: 3,
            yours: true
        }
    );
    assert_eq!(deciding(&question(HUMAN, Status::Open), &[], 2).most, 2);
    assert_eq!(deciding(&question(HUMAN, Status::Open), &[], 4).most, 4);
    assert_eq!(
        latest(&[answer(HUMAN, 15), answer("b", 18)]).map(|node| node.created_seq),
        Some(18)
    );
    assert_eq!(latest(&[]), None);
}

#[test]
fn an_answer_of_the_human_calls_for_one_run_that_turns_it_into_work() {
    let settled = question(HUMAN, Status::Answered);
    let before = [run("c", "q-0001", 12, 40)];
    let after = [run("c", "q-0001", 20, 40)];
    assert!(awaits_follow_up(&settled, &[answer(HUMAN, 15)], &before));
    assert!(!awaits_follow_up(&settled, &[answer(HUMAN, 15)], &after));
    let at_once = [run("c", "q-0001", 15, 40)];
    assert!(!awaits_follow_up(&settled, &[answer(HUMAN, 15)], &at_once));
    let other = [run("c", "q-0002", 20, 40)];
    assert!(awaits_follow_up(&settled, &[answer(HUMAN, 15)], &other));
    assert!(!awaits_follow_up(&settled, &[answer("b", 15)], &[]));
    assert!(!awaits_follow_up(&settled, &[], &[]));
    assert!(!awaits_follow_up(
        &question(HUMAN, Status::Open),
        &[answer(HUMAN, 15)],
        &[]
    ));
}

#[test]
fn the_newest_answer_decides_whether_the_human_gave_it() {
    let settled = question(HUMAN, Status::Answered);
    let answers = [answer(HUMAN, 15), answer("b", 18)];
    assert!(!awaits_follow_up(&settled, &answers, &[]));
    let answers = [answer("b", 14), answer(HUMAN, 16)];
    assert!(awaits_follow_up(&settled, &answers, &[]));
}

#[test]
fn a_decide_run_that_is_live_keeps_another_from_starting() {
    let live = vec!["a".to_owned()];
    assert!(busy(&[run("a", "q-0001", 12, 0)], &live));
    assert!(!busy(&[run("a", "q-0001", 12, 40)], &live));
    assert!(!busy(&[run("b", "q-0001", 12, 0)], &live));
    assert!(!busy(&[], &live));
}

#[test]
fn the_newest_decisions_and_findings_of_the_area_are_listed_newest_first() {
    let mut nodes = vec![
        node("f-0001", Kind::Finding, "parser", 1),
        node("d-0001", Kind::Decision, "parser", 2),
        node("f-0002", Kind::Finding, "writer", 3),
        node("t-0001", Kind::Task, "parser", 4),
        Node {
            status: Status::Retracted,
            ..node("f-0003", Kind::Finding, "parser", 5)
        },
    ];
    nodes.extend((6..6 + i64::try_from(MOST_RECENT).unwrap_or_default()).map(|at| {
        let id = format!("f-1{at:03}");
        node(&id, Kind::Finding, "parser", at)
    }));
    let listed: Vec<&str> = newest(&nodes, "parser").iter().map(|each| each.id.as_str()).collect();
    assert_eq!(listed.len(), MOST_RECENT);
    assert_eq!(listed.first(), Some(&"f-1010"));
    assert!(!listed.contains(&"f-0003") && !listed.contains(&"t-0001") && !listed.contains(&"f-0002"));
    let first: Vec<Node> = nodes.iter().take(5).cloned().collect();
    let few: Vec<&str> = newest(&first, "parser").iter().map(|each| each.id.as_str()).collect();
    assert_eq!(few, ["d-0001", "f-0001"]);
    let none: Vec<&str> = newest(&first, "").iter().map(|each| each.id.as_str()).collect();
    assert_eq!(none, Vec::<&str>::new());
}

#[test]
fn the_brief_of_an_open_question_shows_it_and_the_newest_nodes_of_its_area() {
    let asked = Node {
        area: "parser".to_owned(),
        ..question(HUMAN, Status::Open)
    };
    let recent = node("d-0001", Kind::Decision, "parser", 2);
    let text = matter(
        &asked,
        "q-0001 question open v1 p2 \"Which parser?\"\n",
        None,
        &[&recent],
    );
    assert_eq!(
        text,
        "q-0001 question open v1 p2 \"Which parser?\"\n\nNobody answered this question: decide it, as the rules below \
         say.\n\nNEWEST DECISIONS AND FINDINGS OF parser\n- d-0001 decision active parser \"Tables\"\n"
    );
}

#[test]
fn the_brief_of_a_question_left_to_the_deciders_or_answered_says_so() {
    let left = Node {
        tags: vec![YOURS.to_owned()],
        ..question(EVERYONE, Status::Open)
    };
    assert_eq!(
        matter(&left, "q-0001 question open\n", None, &[]),
        "q-0001 question open\n\nThe human left this question to you: choose, and do not leave it open.\n"
    );
    let reply = Node {
        body: "Use the streaming one.\n".to_owned(),
        ..answer(HUMAN, 15)
    };
    let settled = question(HUMAN, Status::Answered);
    assert_eq!(
        matter(&settled, "q-0001 question answered\n", Some(&reply), &[]),
        "q-0001 question answered\n\nThe human answered it with d-0001 decision active \"Use the streaming parser\": do \
         not decide again, turn the answer into work.\nUse the streaming one.\n"
    );
    let bare = Node {
        body: String::new(),
        ..reply
    };
    let text = matter(&settled, "q-0001 question answered\n", Some(&bare), &[&bare]);
    assert!(
        text.contains("turn the answer into work.\n\nNEWEST DECISIONS AND FINDINGS OF the project without an area\n")
    );
}

#[test]
fn a_decide_run_that_was_lost_leaves_its_question_for_another_run() {
    let asked = question(HUMAN, Status::Open);
    let lost = Job {
        result: Yield::Lost.name().to_owned(),
        ..run("a", "q-0001", 12, 40)
    };
    assert_eq!(decisions(&asked, std::slice::from_ref(&lost)), 0);
    assert!(awaits_decision(&asked, &[lost.clone(), lost], 2));
}
