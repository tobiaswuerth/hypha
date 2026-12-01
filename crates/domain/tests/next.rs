use hypha_domain::ago::MINUTE;
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::Candidate;
use hypha_domain::render::next::{
    CLAIM_ONE, MOST_NEXT, NARROW, PARTED, counted, holding, kept, listing, outside, parted, rest, taken,
};
use hypha_domain::render::orient::MOST_READY;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Node};

const NOW: i64 = 100_000;

fn held(id: &str, fence: i64) -> Node {
    held_in(id, fence, 0)
}

fn held_in(id: &str, fence: i64, session: u64) -> Node {
    Node {
        status: Status::Claimed,
        fence,
        claim: Some(Claim {
            owner: "a".to_owned(),
            session,
            lease_until: NOW + 40 * MINUTE,
            taken_at: NOW,
        }),
        ..Node::new(id, Kind::Task, "Parse tables")
    }
}

fn ready(count: usize) -> Vec<Candidate> {
    (1..=count)
        .map(|place| Candidate {
            task: Node {
                created_at: NOW,
                ..Node::new(&format!("t-{place}"), Kind::Task, "Parse")
            },
            unblocks: 0,
            neighbours: Vec::new(),
        })
        .collect()
}

#[test]
fn the_count_defaults_to_the_ready_budget_and_stays_within_one_and_ten() {
    assert_eq!(counted(None), MOST_READY);
    assert_eq!(counted(Some(0)), 1);
    assert_eq!(counted(Some(3)), 3);
    assert_eq!(counted(Some(50)), MOST_NEXT);
}

#[test]
fn the_ready_tasks_are_listed_best_first_and_cut() {
    let expected = format!(
        "ready: 3 tasks, best first\nt-1 p2 \"Parse\"\nt-2 p2 \"Parse\"\n1 more: hypha next --count 3\n{CLAIM_ONE}\n"
    );
    assert_eq!(listing(&ready(3), "", 2, NOW), expected);
}

#[test]
fn a_cut_names_a_call_that_shows_the_rest_and_past_the_most_a_call_that_lists_them() {
    assert_eq!(rest(MOST_NEXT, ""), format!("hypha next --count {MOST_NEXT}"));
    assert_eq!(rest(2, "topic/subtopic"), "hypha next --area topic/subtopic --count 2");
    assert_eq!(rest(MOST_NEXT + 1, ""), NARROW);
    assert!(NARROW.starts_with("hypha find --kind task --status open"), "{NARROW}");
    let text = listing(&ready(24), "", MOST_NEXT, NOW);
    assert!(
        text.ends_with(&format!("t-10 p2 \"Parse\"\n14 more: {NARROW}\n{CLAIM_ONE}\n")),
        "{text}"
    );
}

#[test]
fn an_area_without_ready_tasks_points_to_those_ready_elsewhere() {
    assert_eq!(
        outside("topic/subtopic", 3),
        "no task ready in area topic/subtopic; 3 tasks ready elsewhere: hypha next lists them\n"
    );
    assert_eq!(
        outside("topic", 1),
        "no task ready in area topic; 1 task ready elsewhere: hypha next lists them\n"
    );
}

#[test]
fn a_claim_says_its_fence_and_whom_it_was_taken_from() {
    let task = held("t-1", 2);
    assert_eq!(taken(&task, None), "claimed t-1 with fence 2\n");
    assert_eq!(taken(&task, Some("b")), "claimed t-1 with fence 2, taken over from b\n");
    assert_eq!(kept(&task), "you hold t-1 already, with fence 2\n");
}

#[test]
fn a_live_claim_comes_first_and_the_answer_says_how_to_take_a_second() {
    let text = holding(&[held("t-1", 1), held("t-2", 3)], 7, NOW);
    assert_eq!(
        text,
        "you hold t-1 \"Parse tables\" · 40 min left · fence 1\nyou hold t-2 \"Parse tables\" · 40 min left · fence \
         3\nconclude or release t-1 first with hypha conclude, or pass --task <id> to take a second\n"
    );
}

#[test]
fn a_claim_of_another_process_acting_as_you_is_marked_and_the_answer_says_how_to_take_it_over() {
    let text = holding(&[held_in("t-1", 2, 4), held_in("t-2", 3, 7)], 7, NOW);
    assert_eq!(
        text,
        format!(
            "you hold t-1 \"Parse tables\" · 40 min left · fence 2 · {PARTED}\nyou hold t-2 \"Parse tables\" · 40 min \
             left · fence 3\nt-1 is held by another process acting as you: if it is gone, take it over with hypha next \
             --task t-1, or pass --task <id> to take a second\n"
        )
    );
    assert!(parted(&held_in("t-1", 2, 4), 7));
    assert!(!parted(&held_in("t-1", 2, 4), 0));
    assert!(!parted(&held_in("t-1", 2, 0), 7));
    assert!(!parted(&Node::new("t-1", Kind::Task, "Parse tables"), 7));
}
