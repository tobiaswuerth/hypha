use std::error::Error;

use hypha_app::{Counted, Setting, begin, tick};
use hypha_domain::kinds::Kind;
use hypha_domain::schedule::Tick;
use hypha_domain::values::{Job, Node};
use hypha_store::{find, write};

use super::{driven, limits, start, task};
use crate::common::{NOW, project, seed};
use crate::mess::messy;

fn question(setting: &Setting, id: &str, to: &str) -> Result<(), Box<dyn Error>> {
    let asked = Node {
        recipient: to.to_owned(),
        ..Node::new(id, Kind::Question, "Which parser?")
    };
    seed(setting, asked, "b")
}

fn ticked(setting: &Setting, workers: usize) -> Result<Tick, Box<dyn Error>> {
    Ok(tick(setting, NOW, NOW, &limits(workers, 10), &mut Counted::default())?)
}

#[test]
fn a_question_to_decide_calls_a_run_beside_the_workers_of_a_driven_project() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-decide")?;
    driven(&setting, NOW, 3, 10)?;
    question(&setting, "q-0001", "human")?;
    assert_eq!(ticked(&setting, 3)?, start(&["a1"]));
    task(&setting, "t-0001")?;
    assert_eq!(ticked(&setting, 3)?, start(&["a1", "a2"]));
    Ok(())
}

#[test]
fn a_question_nobody_decides_calls_no_run() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-decide-none")?;
    question(&setting, "q-0001", "human")?;
    assert_eq!(ticked(&setting, 3)?, Tick::Still(0));
    let named = project("tick-decide-named")?;
    driven(&named, NOW, 3, 10)?;
    question(&named, "q-0001", "b")?;
    assert_eq!(ticked(&named, 3)?, Tick::Still(0));
    Ok(())
}

#[test]
fn a_decide_run_that_is_live_holds_the_next_one_back_and_a_question_comes_before_a_tidy_run()
-> Result<(), Box<dyn Error>> {
    let setting = project("tick-decide-live")?;
    driven(&setting, NOW, 3, 10)?;
    messy(&setting)?;
    question(&setting, "q-0002", "human")?;
    assert_eq!(ticked(&setting, 3)?, start(&["a1"]));
    begin(&setting, "a1", "agent", NOW)?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.start_job(&Job::new("a1", "decide", "q-0002", NOW))
    })?;
    assert_eq!(ticked(&setting, 3)?, Tick::Rest);
    Ok(())
}
