use hypha_domain::ago::MINUTE;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::{PLAN, Turn};
use hypha_domain::render::agenda::{Agenda, Answered, MOST_PLANNED, Stuck, agenda};
use hypha_domain::render::orient::Progress;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Lease, Node};

const NOW: i64 = 100_000;

fn lease(owner: &str) -> Lease {
    Lease {
        name: PLAN.to_owned(),
        owner: owner.to_owned(),
        until: NOW + 10 * MINUTE,
        seq: 4,
    }
}

fn task(id: &str, status: Status) -> Node {
    Node {
        status,
        ..Node::new(id, Kind::Task, "Parse")
    }
}

fn empty(turn: Turn) -> Agenda {
    Agenda {
        goals: vec![Progress {
            goal: Node::new("g-1", Kind::Goal, "Tables load"),
            tasks: vec![task("t-1", Status::Open)],
        }],
        closed: 0,
        waiting: Vec::new(),
        turn,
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

#[test]
fn the_planner_reads_each_stuck_task_with_what_its_runs_left_and_the_list_is_cut_like_the_others() {
    let note = |agent: &str, uncertain: &str| Checkpoint {
        task: "t-1".to_owned(),
        seq: 3,
        at: NOW,
        agent: agent.to_owned(),
        done: String::new(),
        remaining: String::new(),
        decisions: String::new(),
        uncertain: uncertain.to_owned(),
        late: false,
    };
    let stuck = |id: &str| Stuck {
        task: task(id, Status::Open),
        runs: 2,
        left: vec![
            note("a", "no permission to write the file"),
            note("b", "the header row"),
        ],
    };
    let view = Agenda {
        stuck: vec![stuck("t-1"), stuck("t-2")],
        ..empty(Turn::Plan(lease("a")))
    };
    let text = agenda(&view);
    let expected = "STUCK      t-1 \"Parse\" · 2 runs without a result · a: no permission to write the file · b: the \
                    header row\n           t-2 \"Parse\" · 2 runs without a result";
    assert!(text.contains(expected), "{text}");
    let many = Agenda {
        stuck: (0..=MOST_PLANNED).map(|place| stuck(&format!("t-{place}"))).collect(),
        ..empty(Turn::Plan(lease("a")))
    };
    assert!(agenda(&many).contains("hypha find --kind task --status open"));
    let plain = agenda(&empty(Turn::Plan(lease("a"))));
    assert!(!plain.contains("STUCK"), "{plain}");
}

#[test]
fn the_planner_reads_each_answer_of_the_human_with_its_question_and_what_it_said() {
    let question = |id: &str| Node {
        status: Status::Answered,
        ..Node::new(id, Kind::Question, "Which parser?")
    };
    let answer = |id: &str, body: &str| Node {
        author: "human".to_owned(),
        body: body.to_owned(),
        ..Node::new(id, Kind::Decision, "Stream it")
    };
    let view = Agenda {
        answered: vec![
            Answered {
                question: question("q-1"),
                answer: answer("d-1", "buffering all rows costs too much memory"),
            },
            Answered {
                question: question("q-2"),
                answer: answer("d-2", ""),
            },
        ],
        ..empty(Turn::Plan(lease("a")))
    };
    let text = agenda(&view);
    let expected = "ANSWERED   q-1 \"Which parser?\" · answered by human · d-1 \"Stream it\" · buffering all rows costs too \
                    much memory\n           q-2 \"Which parser?\" · answered by human · d-2 \"Stream it\"\n";
    assert!(text.contains(expected), "{text}");
    let none = agenda(&empty(Turn::Plan(lease("a"))));
    assert!(!none.contains("ANSWERED"), "{none}");
}
