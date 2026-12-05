use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::render::orient::Progress;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Checkpoint, Claim, Node, Operation};
use hypha_domain::work::{
    Ending, UNNAMED_CLAIM, chosen, claimable, complete, ending, grounded, hold, noted, resumable, unnamed, unplanned,
    whole,
};

fn task(id: &str, status: Status) -> Node {
    Node {
        status,
        ..Node::new(id, Kind::Task, "Parse tables")
    }
}

fn held(owner: &str, session: u64) -> Node {
    Node {
        fence: 4,
        claim: Some(Claim {
            owner: owner.to_owned(),
            session,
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

fn checkpoint(seq: i64, late: bool) -> Checkpoint {
    Checkpoint {
        task: "t-9k2".to_owned(),
        seq,
        at: 0,
        agent: "a".to_owned(),
        done: "parsed".to_owned(),
        remaining: String::new(),
        decisions: String::new(),
        uncertain: String::new(),
        late,
    }
}

fn said<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| (failure.code, failure.message))
}

#[test]
fn an_unnamed_command_line_call_may_not_claim_and_a_served_one_may() {
    assert_eq!(said(unnamed(false, 0)), Some((Code::Refused, UNNAMED_CLAIM.to_owned())));
    assert!(unnamed(true, 0).is_ok());
    assert!(unnamed(false, 7).is_ok());
}

#[test]
fn only_an_unsettled_task_whose_blockers_are_settled_is_claimed() {
    let goal = Node::new("g-1", Kind::Goal, "Tables load");
    assert_eq!(
        said(claimable(&goal, &[])),
        Some((
            Code::Refused,
            "g-1 is a goal, not a task: only tasks are claimed; hypha next lists the ready ones".to_owned()
        ))
    );
    assert_eq!(
        said(claimable(&task("t-1", Status::Done), &[])),
        Some((
            Code::Refused,
            "t-1 is done already: hypha update t-1 --status open opens it again".to_owned()
        ))
    );
    assert_eq!(
        said(claimable(&task("t-1", Status::Later), &[])),
        Some((
            Code::Refused,
            "t-1 is later: hypha update t-1 --status open takes it up again".to_owned()
        ))
    );
    let blockers = [task("t-2", Status::Open), task("t-3", Status::Done)];
    assert_eq!(
        said(claimable(&task("t-1", Status::Open), &blockers)),
        Some((
            Code::Refused,
            "t-1 waits on t-2 open \"Parse tables\": settle those first, or take a ready task with hypha next --claim"
                .to_owned()
        ))
    );
    assert!(claimable(&task("t-1", Status::Open), &[task("t-3", Status::Done)]).is_ok());
    assert!(claimable(&held("a", 0), &[]).is_ok());
}

#[test]
fn a_call_without_a_task_takes_the_one_claim() {
    let one = [held("a", 0)];
    assert_eq!(chosen(&one).map(|task| task.id.as_str()), Ok("t-9k2"));
    assert_eq!(
        said(chosen(&[])),
        Some((
            Code::Refused,
            "you hold no claim: pass --task <id>, or claim a task with hypha next --claim".to_owned()
        ))
    );
    let two = [held("a", 0), task("t-1", Status::Claimed)];
    assert_eq!(
        said(chosen(&two)),
        Some((
            Code::Argument,
            "you hold t-9k2, t-1: pass --task with one of them".to_owned()
        ))
    );
}

#[test]
fn the_owner_holds_its_claim_in_its_own_session_or_with_the_fence() {
    let mine = held("a", 9);
    assert!(hold(&mine, "a", 9, None, &[], false).is_ok());
    assert!(hold(&mine, "a", 0, None, &[], false).is_ok());
    assert!(hold(&held("a", 0), "a", 5, None, &[], false).is_ok());
    assert!(hold(&mine, "a", 5, Some(4), &[], false).is_ok());
    assert_eq!(
        said(hold(&mine, "a", 5, None, &[], false)),
        Some((
            Code::Refused,
            "t-9k2 is held by another process acting as a (fence 4): if that process is gone, take it over with \
             hypha next --task t-9k2"
                .to_owned()
        ))
    );
    assert_eq!(
        said(hold(&mine, "a", 9, Some(3), &[], false)),
        Some((
            Code::Conflict,
            "t-9k2 is at fence 4, not 3: it was claimed again since; hypha show t-9k2 says by whom".to_owned()
        ))
    );
}

#[test]
fn notes_count_when_one_holds_more_than_spaces() {
    assert!(noted(&["", " parsed ", "", ""]));
    assert!(!noted(&["", "  ", "", ""]));
}

#[test]
fn a_conclusion_ends_done_dropped_or_released_and_never_both() {
    assert_eq!(ending(false, false), Ok(Ending::Done));
    assert_eq!(ending(true, false), Ok(Ending::Dropped));
    assert_eq!(ending(false, true), Ok(Ending::Released));
    assert_eq!(said(ending(true, true)).map(|(code, _)| code), Some(Code::Argument));
    let endings = [Ending::Done, Ending::Dropped, Ending::Released];
    assert_eq!(
        endings.map(Ending::status),
        [Status::Done, Status::Dropped, Status::Open]
    );
    assert_eq!(endings.map(Ending::word), ["concluded", "dropped", "released"]);
    assert_eq!(
        endings.map(Ending::operation),
        [Operation::Conclude, Operation::Conclude, Operation::Release]
    );
}

#[test]
fn done_and_dropped_need_a_finding_or_a_reason_for_none() {
    let task = held("a", 0);
    assert!(grounded(&task, Ending::Done, 1, false).is_ok());
    assert!(grounded(&task, Ending::Dropped, 0, true).is_ok());
    assert!(grounded(&task, Ending::Released, 0, false).is_ok());
    assert_eq!(
        said(grounded(&task, Ending::Done, 0, false)),
        Some((
            Code::Refused,
            "concluding t-9k2 needs a finding, also when it did not work: pass --finding \"<what you found>\", \
             --findings <id>, or --nothing \"<why there is none>\""
                .to_owned()
        ))
    );
    assert_eq!(
        said(grounded(&task, Ending::Done, 1, true)).map(|(code, _)| code),
        Some(Code::Argument)
    );
}

#[test]
fn a_release_needs_a_checkpoint_or_parts_since_the_last_claim() {
    let owned = held("a", 0);
    let history = [change(1, "b", Operation::Claim), change(5, "a", Operation::Claim)];
    let part = |seq| Node {
        created_seq: seq,
        ..task("t-1", Status::Open)
    };
    assert!(resumable(&owned, &[checkpoint(6, false)], &history, &[]).is_ok());
    assert!(resumable(&owned, &[], &history, &[part(4), part(8)]).is_ok());
    assert!(
        resumable(
            &owned,
            &[checkpoint(3, false), checkpoint(7, true)],
            &history,
            &[part(4)]
        )
        .is_err()
    );
    assert_eq!(
        said(resumable(&owned, &[], &[], &[])),
        Some((
            Code::Refused,
            "releasing t-9k2 needs a checkpoint since it was claimed, or parts added to it: pass --done, \
             --remaining, --decisions or --uncertain, or split it with hypha add task \"<part>\" --parent t-9k2 \
             --criterion \"<how to tell>\", so that the next agent can go on"
                .to_owned()
        ))
    );
}

#[test]
fn a_task_is_concluded_only_once_its_parts_are_settled() {
    let parent = held("a", 0);
    let settled = [task("t-1", Status::Done), task("t-2", Status::Dropped)];
    assert!(whole(&parent, &settled).is_ok());
    let open = [
        task("t-1", Status::Done),
        task("t-3", Status::Open),
        task("t-4", Status::Claimed),
    ];
    assert_eq!(
        said(whole(&parent, &open)),
        Some((
            Code::Refused,
            "t-9k2 has open parts t-3 open \"Parse tables\", t-4 claimed \"Parse tables\": settle them first, or hand \
             t-9k2 back with hypha conclude --release"
                .to_owned()
        ))
    );
}

#[test]
fn a_goal_needs_planning_while_none_of_its_tasks_is_open() {
    let goal = Node::new("g-1", Kind::Goal, "Tables load");
    let progress = |tasks: Vec<Node>| Progress {
        goal: goal.clone(),
        tasks,
    };
    assert!(unplanned(&progress(Vec::new())));
    assert!(unplanned(&progress(vec![task("t-1", Status::Done)])));
    assert!(!unplanned(&progress(vec![
        task("t-1", Status::Done),
        task("t-2", Status::Claimed)
    ])));
    assert!(unplanned(&progress(vec![
        task("t-1", Status::Done),
        task("t-2", Status::Later)
    ])));
    assert!(!unplanned(&progress(vec![
        task("t-2", Status::Later),
        task("t-3", Status::Open)
    ])));
}

#[test]
fn a_goal_is_complete_when_it_has_tasks_and_all_are_settled() {
    let goal = Node::new("g-1", Kind::Goal, "Tables load");
    let progress = |tasks: Vec<Node>| Progress {
        goal: goal.clone(),
        tasks,
    };
    assert!(!complete(&progress(Vec::new())));
    assert!(complete(&progress(vec![
        task("t-1", Status::Done),
        task("t-2", Status::Dropped)
    ])));
    assert!(!complete(&progress(vec![
        task("t-1", Status::Done),
        task("t-2", Status::Open)
    ])));
    assert!(!complete(&progress(vec![
        task("t-1", Status::Done),
        task("t-2", Status::Later)
    ])));
}
