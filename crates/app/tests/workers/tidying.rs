use std::error::Error;

use hypha_app::{ADD, Arguments, UPDATE, begin, work};
use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;

use super::{Act, Worker, kept, order, task, worker};
use crate::common::{NOW, project, seed};
use crate::mess::messy;

#[test]
fn a_messy_graph_with_nothing_else_due_gets_a_tidy_run_that_merges_drops_and_retracts() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-run")?;
    messy(&setting)?;
    let hand = worker(&setting, Act::Tidies);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na tidied: 6 nodes retired\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    let said = hand.said.borrow().concat();
    assert!(said.contains("\na tidies the graph\n"), "{said}");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("\n\nWHAT TO TIDY\n6 items to tidy\n\nDUPLICATES  "),
        "{brief}"
    );
    assert!(
        brief.contains(
            "set 1\n- f-0001 finding stated parser \"Tables parse\" · refs src/f-0001.rs#L1\n- f-0002 finding stated \
             parser \"Tables parse well\" · refs src/f-0002.rs#L1\nset 2\n- f-0003 finding stated parser \"Rows \
             load\" · refs src/f-0003.rs#L1\n- f-0004 finding stated parser \"Rows load fast\" · refs \
             src/f-0004.rs#L1\n\nMOOT TASKS"
        ),
        "{brief}"
    );
    assert!(
        brief.contains(
            "MOOT TASKS  open tasks of a goal that is met or dropped\n- t-0001 task open \"Load one table\"\n"
        ),
        "{brief}"
    );
    assert!(
        brief.contains(
            "CONTRADICTED  current nodes that current nodes both support and oppose\n- f-0005 finding stated"
        ),
        "{brief}"
    );
    assert!(
        brief.contains("Your actions in Hypha are show, find, add, update"),
        "{brief}"
    );
    assert!(
        !brief.contains("f-0008"),
        "a pair that shares only some of its words is no duplicate\n{brief}"
    );
    for id in ["t-0001", "t-0002", "t-0003"] {
        assert_eq!(task(&setting, id)?.status, Status::Dropped);
    }
    assert_eq!(task(&setting, "f-0005")?.status, Status::Retracted);
    for id in ["f-0001", "f-0002"] {
        assert_eq!(task(&setting, id)?.status, Status::Superseded);
    }
    assert_eq!(task(&setting, "f-0003")?.status, Status::Stated);
    assert_eq!(
        kept(&setting, "")?,
        [["a", "tidy", "a ended with exit code 0", "tidied"].map(str::to_owned)]
    );
    Ok(())
}

#[test]
fn a_tidy_run_that_retires_nothing_is_not_called_again_until_the_graph_changed() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-again")?;
    messy(&setting)?;
    let first = worker(&setting, Act::Leaves);
    assert_eq!(
        work(&setting, &order("a"), &first)?,
        "a ended with exit code 1\na retired no node\n"
    );
    assert_eq!(first.role.borrow().as_str(), "tidy");
    let idle = worker(&setting, Act::Tidies);
    let said = work(&setting, &order("b"), &idle)?;
    assert!(said.starts_with("nothing for b to do\n"), "{said}");
    assert_eq!(idle.role.borrow().as_str(), "");
    seed(&setting, Node::new("f-0009", Kind::Finding, "Cells escape"), "c")?;
    let next = worker(&setting, Act::Leaves);
    work(&setting, &order("c"), &next)?;
    assert_eq!(next.role.borrow().as_str(), "tidy");
    let results: Vec<String> = kept(&setting, "")?
        .into_iter()
        .map(|[_, profile, _, result]| format!("{profile} {result}"))
        .collect();
    assert_eq!(results, ["tidy untidied", "tidy untidied"]);
    Ok(())
}

#[test]
fn a_tidy_run_that_never_calls_hypha_says_so_and_is_not_called_again() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-silent")?;
    messy(&setting)?;
    assert_eq!(
        work(&setting, &order("a"), &worker(&setting, Act::Mute))?,
        "a ended with exit code 0\na never called Hypha, so nothing was planned, reviewed, tidied or decided: its \
         trace says why\n"
    );
    let idle = worker(&setting, Act::Tidies);
    assert!(work(&setting, &order("b"), &idle)?.starts_with("nothing for b to do\n"));
    assert_eq!(
        kept(&setting, "")?,
        [["a", "tidy", "a ended with exit code 0", "silent"].map(str::to_owned)]
    );
    Ok(())
}

#[test]
fn a_ready_task_comes_before_a_tidy_run() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-after-work")?;
    messy(&setting)?;
    seed(&setting, Node::new("t-0009", Kind::Task, "Parse lists"), "human")?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na concluded t-0009\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "work");
    Ok(())
}

#[test]
fn another_live_run_holds_a_tidy_run_back() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-alone")?;
    messy(&setting)?;
    begin(&setting, "b", "agent", NOW)?;
    let hand = worker(&setting, Act::Tidies);
    let said = work(&setting, &order("a"), &hand)?;
    assert!(said.starts_with("nothing for a to do\n"), "{said}");
    assert_eq!(hand.role.borrow().as_str(), "");
    Ok(())
}

#[test]
fn fewer_than_five_items_are_left_alone() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-few")?;
    messy(&setting)?;
    work(&setting, &order("a"), &worker(&setting, Act::Tidies))?;
    seed(&setting, Node::new("f-0009", Kind::Finding, "Cells escape"), "c")?;
    let hand = worker(&setting, Act::Tidies);
    let said = work(&setting, &order("b"), &hand)?;
    assert!(said.starts_with("nothing for b to do\n"), "{said}");
    assert_eq!(hand.role.borrow().as_str(), "");
    Ok(())
}

impl Worker {
    pub fn tidies(&self, name: &str, role: &str) -> Result<u32, String> {
        for id in ["t-0001", "t-0002", "t-0003"] {
            let dropped = Arguments::default()
                .with("id", id)
                .with("status", "dropped")
                .with("reason", "its goal is met");
            self.does(name, role, &UPDATE, dropped)?;
        }
        let merged = Arguments::default()
            .with("kind", "finding")
            .with("title", "Tables parse well")
            .with(
                "refs",
                vec!["src/f-0001.rs#L1".to_owned(), "src/f-0002.rs#L1".to_owned()],
            )
            .with("area", "parser")
            .with(
                "link",
                vec!["supersedes:f-0001".to_owned(), "supersedes:f-0002".to_owned()],
            );
        self.does(name, role, &ADD, merged)?;
        let retracted = Arguments::default()
            .with("id", "f-0005")
            .with("status", "retracted")
            .with("reason", "the disk benchmark shows it cold");
        self.does(name, role, &UPDATE, retracted)
    }
}
