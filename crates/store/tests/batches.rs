use std::error::Error;

use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Job, Node, Operation};
use hypha_store::{Filter, create, write};
use hypha_testkit::fresh;

fn change(entity: &str, detail: &str) -> Change {
    Change {
        seq: 0,
        at: 100,
        actor: "a".to_owned(),
        entity: entity.to_owned(),
        operation: Operation::Edit,
        detail: detail.to_owned(),
    }
}

#[test]
fn the_jobs_and_histories_of_the_nodes_a_filter_keeps_come_in_one_statement_each_oldest_first()
-> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("batches")?)?;
    let open = Filter {
        kind: Some(Kind::Task),
        status: Some(Status::Open),
        ..Filter::default()
    };
    let (jobs, history, statements) = write(&site, |ledger| {
        let done = Node {
            status: Status::Done,
            ..Node::new("t-0002", Kind::Task, "Count the rows")
        };
        for node in [Node::new("t-0001", Kind::Task, "Parse the tables"), done] {
            ledger.insert_node(&node)?;
        }
        for (name, task) in [("a", "t-0001"), ("b", "t-0002"), ("c", "t-0001"), ("d", "")] {
            ledger.start_job(&Job::new(name, "work", task, 100))?;
        }
        for (task, detail) in [("t-0001", "title"), ("t-0002", "body"), ("t-0001", "criterion")] {
            ledger.append(&change(task, detail))?;
        }
        let begun = ledger.statements();
        let jobs: Vec<String> = ledger.jobs_on(&open)?.into_iter().map(|job| job.name).collect();
        let history: Vec<String> = ledger
            .histories(&open)?
            .into_iter()
            .map(|change| change.detail)
            .collect();
        Ok((jobs, history, ledger.statements() - begun))
    })?;
    assert_eq!(jobs, ["a", "c"]);
    assert_eq!(history, ["title", "criterion"]);
    assert_eq!(statements, 2);
    Ok(())
}
