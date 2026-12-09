use hypha_domain::ago::MINUTE;
use hypha_domain::health::{JOURNAL, LEAST_SQLITE, Observation};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::render::agenda::resting;
use hypha_domain::render::next::PARTED;
use hypha_domain::render::orient::{Holding, NOTHING_READY, Orientation, orientation};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Lease, Node};

const NOW: i64 = 100_000;

fn empty() -> Orientation {
    Orientation {
        project: "/work/project".to_owned(),
        actor: "b".to_owned(),
        named: true,
        holdings: Vec::new(),
        asked: Vec::new(),
        hints: Vec::new(),
        goals: Vec::new(),
        delta: None,
        others: Vec::new(),
        ready: Vec::new(),
        concerns: Vec::new(),
        nodes: Vec::new(),
        observation: Observation {
            sqlite: LEAST_SQLITE,
            journal: JOURNAL.to_owned(),
            store: "/work/project/.hypha/store.db".to_owned(),
        },
        idle: None,
        session: 0,
        now: NOW,
    }
}

fn held(id: &str, session: u64) -> Holding {
    Holding {
        task: Node {
            status: Status::Claimed,
            fence: 4,
            claim: Some(Claim {
                owner: "b".to_owned(),
                session,
                lease_until: NOW + 12 * MINUTE,
                taken_at: NOW,
            }),
            ..Node::new(id, Kind::Task, "Parse tables")
        },
        checkpoint: None,
        recorded: Vec::new(),
    }
}

#[test]
fn a_claim_held_in_another_process_acting_as_the_agent_says_how_to_take_it_over() {
    let view = Orientation {
        holdings: vec![held("t-1", 4), held("t-2", 7)],
        session: 7,
        ..empty()
    };
    let text = orientation(&view);
    let expected = format!(
        "holding t-1 \"Parse tables\" · claimed just now · 12 min left · fence 4 · {PARTED}: if it is gone, hypha \
         next --task t-1 takes it over\n           holding t-2 \"Parse tables\" · claimed just now · 12 min left · \
         fence 4\n"
    );
    assert!(text.contains(&expected), "{text}");
}

#[test]
fn nothing_ready_while_planning_idles_says_what_starts_the_next_round() {
    let round = Lease {
        name: PLAN.to_owned(),
        owner: "a".to_owned(),
        until: NOW - MINUTE,
        seq: 3,
    };
    let view = Orientation {
        idle: Some(round),
        ..empty()
    };
    let text = orientation(&view);
    assert!(
        text.contains(&format!("READY      {}\n", resting("a", false))),
        "{text}"
    );
    assert!(orientation(&empty()).contains(&format!("READY      {NOTHING_READY}\n")));
}
