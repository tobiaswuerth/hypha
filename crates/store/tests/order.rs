use std::error::Error;

use hypha_domain::answers::Failure;
use hypha_domain::jobs::{Yield, unfinished};
use hypha_domain::kinds::Kind;
use hypha_domain::values::{Change, Job, Node, Operation};
use hypha_store::{Ledger, create, write};
use hypha_testkit::fresh;

const SEED: u64 = 0x9e37_79b9_7f4a_7c15;
const SEQUENCES: u64 = 60;
const STEPS: u64 = 30;
const RUN_ENDS: [Yield; 3] = [Yield::Nothing, Yield::Returned, Yield::Concluded];
const ROUND_ENDS: [Yield; 3] = [Yield::Planned, Yield::Unplanned, Yield::Silent];

struct Draw(u64);

impl Draw {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }

    fn pick(&mut self, ends: [Yield; 3]) -> Yield {
        match self.below(3) {
            0 => ends.first(),
            1 => ends.get(1),
            _ => ends.last(),
        }
        .copied()
        .unwrap_or(Yield::Silent)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    RunEnded(Yield),
    RoundStarted(i64),
    RoundEnded(i64, Yield),
    PartMade,
}

#[derive(Default)]
struct Story {
    events: Vec<Event>,
    run: Option<i64>,
    round: Option<i64>,
    parts: Vec<Node>,
}

impl Story {
    fn unfinished(&self) -> bool {
        let Some(end) = self
            .events
            .iter()
            .rposition(|event| matches!(event, Event::RunEnded(_)))
        else {
            return false;
        };
        let after = self.events.get(end..).unwrap_or_default();
        let fruitless = after
            .first()
            .is_some_and(|event| matches!(event, Event::RunEnded(Yield::Nothing | Yield::Returned)));
        let split = after.contains(&Event::PartMade);
        let seen = after.iter().any(|event| match event {
            Event::RoundStarted(n) => self.events.iter().any(
                |later| matches!(later, Event::RoundEnded(ended, Yield::Planned | Yield::Unplanned) if ended == n),
            ),
            _ => false,
        });
        fruitless && !split && !seen
    }
}

fn started(ledger: &mut Ledger<'_>, profile: &str, node: &str, at: i64) -> Result<i64, Failure> {
    ledger.start_job(&Job::new("a", profile, node, at))
}

fn ended(ledger: &mut Ledger<'_>, n: i64, at: i64, result: Yield) -> Result<bool, Failure> {
    let job = Job {
        n,
        ended_at: at,
        result: result.name().to_owned(),
        ..Job::new("a", "work", "", 0)
    };
    ledger.end_job(&job)
}

fn changed(ledger: &mut Ledger<'_>, entity: &str, at: i64) -> Result<i64, Failure> {
    let change = Change {
        seq: 0,
        at,
        actor: "a".to_owned(),
        entity: entity.to_owned(),
        operation: Operation::Add,
        detail: String::new(),
    };
    ledger.append(&change)
}

fn part(ledger: &mut Ledger<'_>, id: &str, at: i64) -> Result<Node, Failure> {
    let node = Node {
        created_at: at,
        created_seq: ledger.newest()?.saturating_add(1),
        ..Node::new(id, Kind::Task, "A part")
    };
    ledger.insert_node(&node)?;
    changed(ledger, id, at)?;
    Ok(node)
}

fn step(ledger: &mut Ledger<'_>, story: &mut Story, draw: &mut Draw, task: &str, at: i64) -> Result<(), Failure> {
    match (draw.below(5), story.run, story.round) {
        (0, None, _) => story.run = Some(started(ledger, "work", task, at)?),
        (0, Some(n), _) => {
            let result = draw.pick(RUN_ENDS);
            ended(ledger, n, at, result)?;
            story.events.push(Event::RunEnded(result));
            story.run = None;
        }
        (1, _, None) => {
            let n = started(ledger, "plan", "", at)?;
            story.events.push(Event::RoundStarted(n));
            story.round = Some(n);
        }
        (1, _, Some(n)) => {
            let result = draw.pick(ROUND_ENDS);
            ended(ledger, n, at, result)?;
            story.events.push(Event::RoundEnded(n, result));
            story.round = None;
        }
        (2, _, _) => {
            let id = format!("{task}-{}", story.parts.len());
            story.parts.push(part(ledger, &id, at)?);
            story.events.push(Event::PartMade);
        }
        (3, _, _) => {
            changed(ledger, task, at)?;
        }
        _ => {
            let n = started(ledger, "work", "elsewhere", at)?;
            ended(ledger, n, at, Yield::Concluded)?;
        }
    }
    Ok(())
}

fn told(ledger: &Ledger<'_>, story: &Story, task: &str) -> Result<bool, Failure> {
    Ok(unfinished(
        task,
        &ledger.jobs_of(task)?,
        &story.parts,
        &ledger.jobs_of("")?,
    ))
}

#[test]
fn whether_a_task_waits_for_the_planner_follows_the_order_of_events_however_many_share_a_second()
-> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("order")?)?;
    let mut draw = Draw(SEED);
    let mut clock = 100;
    let mut differing = Vec::new();
    let mut waited = 0;
    write(&site, |ledger| {
        for sequence in 0..SEQUENCES {
            let task = format!("t-{sequence:04}");
            let mut story = Story::default();
            for moment in 0..STEPS {
                clock += i64::from(draw.below(4) == 0);
                step(ledger, &mut story, &mut draw, &task, clock)?;
                let derived = told(ledger, &story, &task)?;
                if derived != story.unfinished() {
                    differing.push(format!(
                        "{task} after step {moment}: told {derived}, {:?}",
                        story.events
                    ));
                }
                waited += usize::from(derived);
            }
            if let Some(n) = story.round {
                ended(ledger, n, clock, Yield::Silent)?;
            }
        }
        Ok(())
    })?;
    assert_eq!(differing, Vec::<String>::new());
    assert!(waited > 100, "the sequences rarely left a task waiting: {waited}");
    Ok(())
}
