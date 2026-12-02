use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::render::delta::{freed, took_over};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Claim, Node, Operation};
use hypha_domain::work::{forfeited, hold, lost};

fn task(id: &str, status: Status) -> Node {
    Node {
        status,
        ..Node::new(id, Kind::Task, "Parse tables")
    }
}

fn held(owner: &str) -> Node {
    Node {
        fence: 4,
        claim: Some(Claim {
            owner: owner.to_owned(),
            session: 0,
            lease_until: 900,
            taken_at: 0,
        }),
        ..task("t-9k2", Status::Claimed)
    }
}

fn change(seq: i64, actor: &str, operation: Operation) -> Change {
    Change {
        seq,
        at: 0,
        actor: actor.to_owned(),
        entity: "t-9k2".to_owned(),
        operation,
        detail: String::new(),
    }
}

fn detailed(seq: i64, actor: &str, operation: Operation, detail: String) -> Change {
    Change {
        detail,
        ..change(seq, actor, operation)
    }
}

fn said<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| (failure.code, failure.message))
}

#[test]
fn a_claim_is_lost_once_another_took_it_over_or_freed_it() {
    let history = [
        change(1, "a", Operation::Claim),
        detailed(2, "b", Operation::Claim, took_over("a")),
    ];
    assert!(lost(&held("b"), "a", &history));
    assert!(!lost(&held("a"), "a", &history));
    assert!(!lost(&held("b"), "c", &history));
    let freed = [
        change(1, "a", Operation::Claim),
        detailed(2, "human", Operation::Release, freed("a")),
    ];
    assert!(lost(&task("t-9k2", Status::Open), "a", &freed));
}

#[test]
fn a_claim_its_owner_ended_or_took_back_is_not_lost() {
    let open = task("t-9k2", Status::Open);
    let done = task("t-9k2", Status::Done);
    let released = [change(1, "a", Operation::Claim), change(2, "a", Operation::Release)];
    assert!(!lost(&open, "a", &released));
    let concluded = [change(1, "a", Operation::Claim), change(2, "a", Operation::Conclude)];
    assert!(!lost(&done, "a", &concluded));
    let regained = [
        change(1, "a", Operation::Claim),
        detailed(2, "b", Operation::Claim, took_over("a")),
        change(3, "a", Operation::Claim),
        change(4, "a", Operation::Conclude),
    ];
    assert!(!lost(&done, "a", &regained));
    let moved = [
        change(1, "a", Operation::Claim),
        detailed(2, "a", Operation::Claim, took_over("a")),
    ];
    assert!(!lost(&open, "a", &moved));
}

#[test]
fn the_task_forfeited_last_is_the_newest_one_another_took_from_the_actor() {
    let on = |entity: &str, change: Change| Change {
        entity: entity.to_owned(),
        ..change
    };
    let changes = [
        on("t-1", change(1, "a", Operation::Claim)),
        on("t-1", detailed(2, "human", Operation::Claim, took_over("a"))),
        on("t-2", change(3, "a", Operation::Claim)),
        on("t-2", detailed(4, "human", Operation::Release, freed("a"))),
        on("t-3", change(5, "b", Operation::Claim)),
    ];
    assert_eq!(forfeited("a", &changes), Some("t-2"));
    assert_eq!(forfeited("b", &changes), None);
    assert_eq!(forfeited("c", &changes), None);
    let since = [changes.as_slice(), &[on("t-4", change(6, "a", Operation::Claim))]].concat();
    assert_eq!(forfeited("a", &since), None);
}

#[test]
fn a_task_held_by_another_is_refused_and_a_lost_one_says_how_to_keep_the_work() {
    let goal = Node::new("g-1", Kind::Goal, "Tables load");
    assert_eq!(
        said(hold(&goal, "a", 0, None, &[], false)),
        Some((
            Code::Refused,
            "g-1 is a goal, not a task: name the task you claimed with --task".to_owned()
        ))
    );
    assert_eq!(
        said(hold(&held("b"), "a", 0, None, &[], false)),
        Some((
            Code::Refused,
            "t-9k2 is not claimed by you: b holds it with fence 4; claim a ready task with hypha next --claim"
                .to_owned()
        ))
    );
    let history = [
        change(1, "a", Operation::Claim),
        detailed(2, "b", Operation::Claim, took_over("a")),
    ];
    assert_eq!(
        said(hold(&held("b"), "a", 0, None, &history, true)),
        Some((
            Code::Refused,
            "t-9k2 is no longer yours: b holds it with fence 4; your checkpoint is kept as a late one; keep your \
             findings with hypha add finding \"<title>\" --from t-9k2"
                .to_owned()
        ))
    );
    let ended = [history.as_slice(), &[change(3, "b", Operation::Conclude)]].concat();
    assert_eq!(
        said(hold(&task("t-9k2", Status::Done), "a", 0, None, &ended, false)),
        Some((
            Code::Refused,
            "t-9k2 is no longer yours: it is done; keep your findings with hypha add finding \"<title>\" --from t-9k2"
                .to_owned()
        ))
    );
}

#[test]
fn a_task_its_caller_concluded_or_released_is_not_lost_and_a_retry_hears_so() {
    let concluded = [change(1, "a", Operation::Claim), change(2, "a", Operation::Conclude)];
    assert_eq!(
        said(hold(&task("t-9k2", Status::Done), "a", 0, None, &concluded, true)),
        Some((
            Code::Refused,
            "t-9k2 is done already, concluded by you: nothing to do; hypha show t-9k2 lists its findings".to_owned()
        ))
    );
    assert_eq!(
        said(hold(&task("t-9k2", Status::Done), "b", 0, None, &concluded, true)),
        Some((
            Code::Refused,
            "t-9k2 is not claimed by you: it is done; claim a ready task with hypha next --claim".to_owned()
        ))
    );
    let released = [change(1, "a", Operation::Claim), change(2, "a", Operation::Release)];
    assert_eq!(
        said(hold(&task("t-9k2", Status::Open), "a", 0, None, &released, true)),
        Some((
            Code::Refused,
            "t-9k2 is not claimed by you: it is open; claim a ready task with hypha next --claim".to_owned()
        ))
    );
    let reopened = [concluded.as_slice(), &[change(3, "human", Operation::Status)]].concat();
    assert_eq!(
        said(hold(&task("t-9k2", Status::Open), "a", 0, None, &reopened, true)),
        Some((
            Code::Refused,
            "t-9k2 is not claimed by you: it is open; claim a ready task with hypha next --claim".to_owned()
        ))
    );
}
