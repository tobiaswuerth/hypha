use hypha_domain::ago::MINUTE;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::{PLAN, Turn};
use hypha_domain::relations::Relation;
use hypha_domain::render::agenda::{Agenda, agenda};
use hypha_domain::render::orient::Progress;
use hypha_domain::values::{Lease, Link, Node};
use hypha_domain::waiting::Deadlock;

const NOW: i64 = 100_000;

fn planning() -> Agenda {
    let lease = Lease {
        name: PLAN.to_owned(),
        owner: "a".to_owned(),
        until: NOW + 10 * MINUTE,
        seq: 4,
    };
    Agenda {
        goals: vec![Progress {
            goal: Node::new("g-1", Kind::Goal, "Tables load"),
            tasks: vec![Node::new("t-1", Kind::Task, "Parse")],
        }],
        closed: 0,
        waiting: Vec::new(),
        turn: Turn::Plan(lease),
        claim: true,
        questions: Vec::new(),
        hypotheses: Vec::new(),
        blocked: Vec::new(),
        claims: Vec::new(),
        deadlocks: Vec::new(),
        unfinished: Vec::new(),
        stuck: Vec::new(),
        unmet: Vec::new(),
        answered: Vec::new(),
        later: Vec::new(),
        proofs: Vec::new(),
        ready: 0,
        minutes: 5,
        tasks: 3,
        agents: 1,
        human: true,
        now: NOW,
    }
}

fn deadlock(first: &str, second: &str) -> Deadlock {
    Deadlock {
        members: vec![first.to_owned(), second.to_owned()],
        unlink: Link::new(first, Relation::Blocks, second),
    }
}

#[test]
fn the_planner_is_told_each_cycle_of_waiting_before_anything_else_with_the_command_that_breaks_it() {
    let view = Agenda {
        deadlocks: vec![deadlock("t-1", "t-2"), deadlock("t-3", "t-4")],
        ..planning()
    };
    let text = agenda(&view);
    let first = "DEADLOCK   t-1, t-2 wait on each other: hypha update t-1 --unlink blocks:t-2\n";
    let second = "           t-3, t-4 wait on each other: hypha update t-3 --unlink blocks:t-4\n";
    assert!(text.contains(&format!("{first}{second}GOALS")), "{text}");
    assert!(!agenda(&planning()).contains("DEADLOCK"));
}

#[test]
fn a_planner_is_shown_at_most_five_cycles_and_that_the_next_round_lists_the_rest() {
    let many: Vec<Deadlock> = (0..7).map(|each| deadlock(&format!("t-{each}"), "t-9")).collect();
    let text = agenda(&Agenda {
        deadlocks: many,
        ..planning()
    });
    assert_eq!(text.matches("wait on each other").count(), 5, "{text}");
    assert!(
        text.contains("\n           2 more: break these first, and the next round lists the rest\n"),
        "{text}"
    );
}
