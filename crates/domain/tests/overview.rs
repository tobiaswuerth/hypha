use hypha_domain::ago::{DAY, MINUTE};
use hypha_domain::audit::{Concern, TROUBLES, Trouble};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::ranking::Candidate;
use hypha_domain::render::agenda::{Blocked, resting};
use hypha_domain::render::orient::Busy;
use hypha_domain::render::overview::{MOST_STATUS, NOBODY, NOTHING_NEEDED, Overview, Sent, Worker, overview};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Agent, Claim, EVERYONE, Lease, Node};

const NOW: i64 = 1_000_000;
const IDLE_SECONDS: i64 = 86_400;

fn agent(name: &str, last_at: i64) -> Agent {
    Agent {
        name: name.to_owned(),
        seen: 0,
        last_at,
        session: 0,
    }
}

fn claimed(id: &str, owner: &str) -> Node {
    Node {
        status: Status::Claimed,
        claim: Some(Claim {
            owner: owner.to_owned(),
            session: 0,
            lease_until: NOW + 50 * MINUTE,
            taken_at: NOW - 10 * MINUTE,
        }),
        ..Node::new(id, Kind::Task, "Parse tables")
    }
}

fn hint(id: &str, to: &str) -> Node {
    Node {
        recipient: to.to_owned(),
        ..Node::new(id, Kind::Hint, "Look at the parser")
    }
}

fn empty() -> Overview {
    Overview {
        workers: Vec::new(),
        lease: None,
        ready: Vec::new(),
        blocked: Vec::new(),
        asked: Vec::new(),
        concerns: Vec::new(),
        hints: Vec::new(),
        idle: None,
        idle_seconds: IDLE_SECONDS,
        delta: None,
        now: NOW,
    }
}

fn planned(owner: &str, until: i64) -> Lease {
    Lease {
        name: PLAN.to_owned(),
        owner: owner.to_owned(),
        until,
        seq: 1,
    }
}

#[test]
fn an_idle_planning_round_says_what_starts_the_next() {
    let round = planned("a", NOW - MINUTE);
    let text = overview(&Overview {
        lease: Some(round.clone()),
        idle: Some(round),
        ..empty()
    });
    let expected = format!(
        "PLANNING   idle since a's round, until new goals, questions, findings or hints\nREADY      {}\n",
        resting("a", true)
    );
    assert!(text.contains(&expected), "{text}");
}

#[test]
fn agents_with_a_claim_come_first_and_those_without_one_are_counted_past_the_budget() {
    let mut workers: Vec<Worker> = (0..MOST_STATUS)
        .map(|place| Worker {
            agent: agent(&format!("b{place}"), NOW - MINUTE),
            claims: Vec::new(),
        })
        .collect();
    workers.push(Worker {
        agent: agent("a", NOW - MINUTE),
        claims: vec![Busy {
            task: claimed("t-1", "a"),
            checkpoint: None,
        }],
    });
    let text = overview(&Overview { workers, ..empty() });
    let expected = "AGENTS     a on t-1 \"Parse tables\" · no checkpoint · 50 min left · last call 1 min ago\n\
                    \x20          b0 · no claim · last call 1 min ago\n";
    assert!(text.starts_with(expected), "{text}");
    assert!(text.contains("b6 · no claim · last call 1 min ago\n           1 more agent without a claim\nPLANNING"));
    assert!(!text.contains("find --status claimed"), "{text}");
}

#[test]
fn an_empty_project_shows_nobody_nothing_ready_and_nothing_needed() {
    let expected = format!(
        "AGENTS     {NOBODY}\nPLANNING   nobody\nREADY      none: an agent's hypha next --claim plans what comes \
         next\nNEEDS YOU  {NOTHING_NEEDED}\n"
    );
    assert_eq!(overview(&empty()), expected);
}

#[test]
fn agents_show_each_claim_with_checkpoint_lease_and_last_call_and_the_quiet_ones_are_counted() {
    let workers = vec![
        Worker {
            agent: agent("a", NOW - 2 * MINUTE),
            claims: vec![
                Busy {
                    task: claimed("t-1", "a"),
                    checkpoint: Some(NOW - 10 * MINUTE),
                },
                Busy {
                    task: claimed("t-2", "a"),
                    checkpoint: None,
                },
            ],
        },
        Worker {
            agent: agent("c", NOW - 3 * 3_600),
            claims: Vec::new(),
        },
        Worker {
            agent: agent("d", NOW - IDLE_SECONDS),
            claims: Vec::new(),
        },
    ];
    let lease = Lease {
        name: PLAN.to_owned(),
        owner: "c".to_owned(),
        until: NOW + 8 * MINUTE,
        seq: 1,
    };
    let text = overview(&Overview {
        workers,
        lease: Some(lease),
        delta: Some(Vec::new()),
        ..empty()
    });
    let expected = "AGENTS     a on t-1 \"Parse tables\" · checkpoint 10 min ago · 50 min left · last call 2 min ago\n\
                    \x20          a on t-2 \"Parse tables\" · no checkpoint · 50 min left · last call 2 min ago\n\
                    \x20          c · no claim · last call 3 h ago\n\
                    \x20          1 more agent quiet for a day or more\n\
                    PLANNING   c plans what comes next (8 min left)\n";
    assert!(text.starts_with(expected), "{text}");
    assert!(text.ends_with("SINCE YOUR LAST CALL  nothing new\n"), "{text}");
}

#[test]
fn ready_blocked_hints_and_everything_the_view_lists_under_needs_you_are_listed_and_cut() {
    let ready = (0..=MOST_STATUS)
        .map(|place| Candidate {
            task: Node {
                created_at: NOW,
                ..Node::new(&format!("t-{place}"), Kind::Task, "Parse")
            },
            unblocks: 0,
            neighbours: Vec::new(),
        })
        .collect();
    let blocked = vec![Blocked {
        task: Node::new("t-9", Kind::Task, "Merge"),
        blockers: vec![Node::new("q-1", Kind::Question, "Which parser?")],
    }];
    let asked = vec![Node {
        author: "b".to_owned(),
        ..Node::new("q-1", Kind::Question, "Which parser?")
    }];
    let concerns = vec![
        Concern {
            trouble: Trouble::Stale,
            subject: "b on t-3, no checkpoint for 2 h".to_owned(),
            command: "hypha next --task t-3".to_owned(),
            asking: true,
        },
        Concern {
            trouble: Trouble::Marked,
            subject: "f-1 finding stated \"Spans\"".to_owned(),
            command: "hypha update f-1 --reviewed".to_owned(),
            asking: false,
        },
        Concern {
            trouble: Trouble::Settled,
            subject: "g-1 goal open \"Parse\" · 2 of 2 tasks settled; check its criterion".to_owned(),
            command: "hypha update g-1 --status met".to_owned(),
            asking: true,
        },
    ];
    let hints = vec![
        Sent {
            hint: hint("h-1", "b"),
            delivered: Some(NOW - 3 * MINUTE),
        },
        Sent {
            hint: hint("h-2", "c"),
            delivered: None,
        },
        Sent {
            hint: hint("h-3", EVERYONE),
            delivered: None,
        },
    ];
    let lapsed = Lease {
        name: PLAN.to_owned(),
        owner: "c".to_owned(),
        until: NOW - DAY,
        seq: 1,
    };
    let text = overview(&Overview {
        lease: Some(lapsed),
        ready,
        blocked,
        asked,
        concerns,
        hints,
        ..empty()
    });
    let expected = [
        "PLANNING   nobody\n",
        "READY      9 tasks, best first\n           t-0 p2 \"Parse\"\n",
        "           1 more: hypha next --count 9\n",
        "BLOCKED    t-9 \"Merge\" waits on q-1\n",
        "NEEDS YOU  q-1 \"Which parser?\" asked by b: hypha add decision \"<answer>\" --link answers:q-1\n\
         \x20          b on t-3, no checkpoint for 2 h: hypha next --task t-3\n\
         \x20          g-1 goal open \"Parse\" · 2 of 2 tasks settled; check its criterion: hypha update g-1 \
         --status met\n",
        "HINTS      h-1 to b: delivered 3 min ago\n           h-2 to c: not yet\n           h-3 to all: every agent \
         sees it in orient\n",
    ];
    for part in expected {
        assert!(text.contains(part), "{part} in {text}");
    }
    assert!(!text.contains("f-1 finding"), "{text}");
}

#[test]
fn every_kind_of_concern_the_view_asks_the_human_reaches_needs_you_and_no_other() {
    for trouble in TROUBLES {
        let concern = Concern {
            trouble,
            subject: format!("subject of {}", trouble.label()),
            command: "hypha review".to_owned(),
            asking: true,
        };
        let unasked = overview(&Overview {
            concerns: vec![Concern {
                asking: false,
                ..concern.clone()
            }],
            ..empty()
        });
        assert!(!unasked.contains("subject of"), "{unasked}");
        let text = overview(&Overview {
            concerns: vec![concern],
            ..empty()
        });
        let wanted = format!(
            "NEEDS YOU  subject of {}: hypha review
",
            trouble.label()
        );
        assert!(text.contains(&wanted), "{wanted} in {text}");
    }
}
