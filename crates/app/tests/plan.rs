mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CONCLUDE, Call, HINT, NEXT, ORIENT, STATUS, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::relations::Relation;
use hypha_domain::render::agenda::resting;
use hypha_domain::render::orient::NOTHING_READY;
use hypha_domain::statuses::Status;
use hypha_domain::values::{HUMAN, Lease, Link, Node};
use hypha_store::{find, read, write};

const PLAN_SECONDS: i64 = 600;
const LATER: i64 = NOW + 7_200;

fn planning() -> Arguments {
    Arguments::default().with("claim", true)
}

fn lease(setting: &Setting) -> Result<Option<Lease>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.lease(PLAN))?)
}

fn graph(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let nodes = [
        Node {
            criterion: "all tables load".to_owned(),
            ..Node::new("g-0001", Kind::Goal, "Tables load")
        },
        Node {
            status: Status::Done,
            ..Node::new("t-0001", Kind::Task, "Read the sheets")
        },
        Node {
            status: Status::Done,
            ..Node::new("t-0002", Kind::Task, "Test the lines")
        },
        Node::new("t-0003", Kind::Task, "Merge cells"),
        Node::new("t-0004", Kind::Task, "Parse tables"),
        Node::new("t-0006", Kind::Task, "Load fonts"),
        Node::new("q-0001", Kind::Question, "Which parser?"),
        Node::new("hy-0001", Kind::Hypothesis, "Lines mark spans"),
        Node::new("hy-0002", Kind::Hypothesis, "Fonts mark headers"),
    ];
    for node in nodes {
        seed(setting, node, "human")?;
    }
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))?;
        ledger.insert_link(&Link::new("t-0002", Relation::Tests, "hy-0002"))?;
        ledger.insert_link(&Link::new("t-0004", Relation::Blocks, "t-0003"))
    })?;
    claim(setting, "t-0004", "b", 0, LATER)?;
    claim(setting, "t-0006", "d", 0, LATER)?;
    Ok(())
}

#[test]
fn without_an_open_goal_nothing_is_planned() -> Result<(), Box<dyn Error>> {
    let setting = project("goalless")?;
    let call = named(&setting, "a", NOW);
    let none = act(&NEXT, &call, planning())?;
    assert!(none.starts_with("nothing ready, and no goal yet: only the human sets goals: ask for one"));
    let met = Node {
        status: Status::Met,
        ..Node::new("g-0001", Kind::Goal, "Tables load")
    };
    seed(&setting, met, "human")?;
    let done = act(&NEXT, &call, planning())?;
    assert!(done.starts_with("nothing ready: every goal is met or dropped; only the human sets goals: "));
    assert_eq!(lease(&setting)?, None);
    Ok(())
}

#[test]
fn the_first_to_find_nothing_ready_plans_with_everything_it_needs() -> Result<(), Box<dyn Error>> {
    let setting = project("planner")?;
    graph(&setting)?;
    let answer = act(&NEXT, &named(&setting, "a", NOW), planning())?;
    let expected = [
        "nothing ready: you plan what comes next, the planning lease is yours (10 min left)\n",
        "g-0001 \"Tables load\" has all its tasks settled: check its criterion, then hypha update g-0001 --status met\n",
        "b on t-0004 \"Parse tables\" · 2 h left: t-0003 waits on it\n",
        "GOALS      g-0001 \"Tables load\" · when: all tables load · 1 of 1 tasks settled\n",
        "QUESTIONS  q-0001 \"Which parser?\" asked by human\n",
        "UNTESTED   hy-0001 \"Lines mark spans\"\n",
        "BLOCKED    t-0003 \"Merge cells\" waits on t-0004\n",
        "CLAIMS     b on t-0004 \"Parse tables\" · 2 h left\n           d on t-0006 \"Load fonts\" · 2 h left\n",
        "ADD        hypha add task \"<title>\" --parent g-0001 --from <the findings and tasks it follows from, or \
         g-0001> --criterion \"<how to tell>\"\n",
    ];
    for part in expected {
        assert!(answer.contains(part), "{part} in {answer}");
    }
    assert!(answer.starts_with(expected.first().copied().unwrap_or_default()));
    assert!(!answer.contains("hy-0002"));
    assert!(!answer.contains("d on t-0006 \"Load fonts\" · 2 h left: "));
    let taken = lease(&setting)?.ok_or("no planning lease")?;
    assert_eq!((taken.owner.as_str(), taken.until), ("a", NOW + PLAN_SECONDS));
    Ok(())
}

#[test]
fn while_planning_idles_orient_and_status_say_what_starts_the_next_round() -> Result<(), Box<dyn Error>> {
    let setting = project("idling")?;
    graph(&setting)?;
    act(&NEXT, &named(&setting, "a", NOW), planning())?;
    let later = NOW + PLAN_SECONDS + 10;
    let idle = format!("READY      {}\n", resting("a", true));
    let oriented = perform(&ORIENT, &named(&setting, "c", later))?;
    let asking = "READY      none, and nothing new since a's planning round: only the human starts the next one, with \
                  a goal, a hint or an answer; ask with hypha add question \"<what you need>\" --to human, or end \
                  here\n";
    assert!(oriented.contains(asking), "{oriented}");
    assert!(!oriented.contains("hypha add goal"), "{oriented}");
    let human = |now: i64, arguments: Arguments| Call::new(setting.clone(), now, 5, arguments);
    let watched = perform(&STATUS, &human(later, Arguments::default()))?;
    let planning = "PLANNING   idle since a's round, until new goals, questions, findings or hints\n";
    assert!(watched.contains(&format!("{planning}{idle}")), "{watched}");
    let hint = Arguments::default().with("text", "Plan the fonts");
    perform(&HINT, &human(later + 10, hint))?;
    let hinted = perform(&ORIENT, &named(&setting, "c", later + 20))?;
    assert!(hinted.contains(&format!("READY      {NOTHING_READY}\n")), "{hinted}");
    let open = perform(&STATUS, &human(later + 30, Arguments::default()))?;
    assert!(open.contains("PLANNING   nobody\n"), "{open}");
    Ok(())
}

#[test]
fn the_lease_is_refused_while_held_and_offered_again_only_after_news() -> Result<(), Box<dyn Error>> {
    let setting = project("replanning")?;
    graph(&setting)?;
    act(&NEXT, &named(&setting, "a", NOW), planning())?;
    let round = lease(&setting)?.ok_or("no planning lease")?.seq;
    let busy = "nothing ready: a plans what comes next (9 min left); meanwhile hypha review\n";
    let other = named(&setting, "c", NOW + 60);
    assert!(act(&NEXT, &other, planning())?.starts_with(busy));
    assert!(act(&NEXT, &other, Arguments::default())?.starts_with(busy));
    let again = act(&NEXT, &named(&setting, "a", NOW + 120), planning())?;
    assert!(again.starts_with("nothing ready: you plan what comes next, the planning lease is yours (10 min left)"));
    let renewed = lease(&setting)?.ok_or("no planning lease")?;
    assert_eq!((renewed.until, renewed.seq), (NOW + 120 + PLAN_SECONDS, round));
    let expired = named(&setting, "c", NOW + 120 + PLAN_SECONDS);
    let idle = "nothing ready, and nothing new since the last planning round by a: hypha review";
    assert!(act(&NEXT, &expired, planning())?.starts_with(idle));
    assert!(act(&NEXT, &expired, Arguments::default())?.starts_with(idle));
    added(
        &named(&setting, "b", NOW + 800),
        "finding",
        "Spans need lines",
        Arguments::default(),
    )?;
    let offered = act(&NEXT, &named(&setting, "c", NOW + 900), Arguments::default())?;
    assert!(offered.starts_with("nothing ready: hypha next --claim takes the planning lease"));
    let taken = act(&NEXT, &named(&setting, "c", NOW + 900), planning())?;
    assert!(taken.starts_with("nothing ready: you plan what comes next"));
    seed(&setting, Node::new("t-0007", Kind::Task, "Read the fonts"), "human")?;
    let claimed = act(&NEXT, &named(&setting, "c", NOW + 950), planning())?;
    assert!(claimed.starts_with("claimed t-0007 with fence 1\n"));
    let ended = lease(&setting)?.ok_or("no planning lease")?;
    assert_eq!((ended.owner.as_str(), ended.until), ("c", NOW + 950));
    assert_eq!(stored(&setting, "t-0007")?.status, Status::Claimed);
    Ok(())
}

const GIVEN_BACK: &str =
    "planning turn given back: the scheduler, or the next hypha next --claim, plans on from here\n";

fn goal(setting: &Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new("g-0001", Kind::Goal, "Tables load"), HUMAN)
}

#[test]
fn the_human_who_plans_by_hand_is_told_how_to_give_the_turn_back_and_status_says_it_too() -> Result<(), Box<dyn Error>>
{
    let setting = project("planning-human")?;
    goal(&setting)?;
    let taken = act(&NEXT, &named(&setting, HUMAN, NOW), planning())?;
    assert!(
        taken.starts_with(
            "nothing ready: you plan what comes next, the planning lease is yours (10 min left): add the steps, then \
             HYPHA_AGENT=human hypha conclude gives it back\n"
        ),
        "{taken}"
    );
    let watched = perform(&STATUS, &named(&setting, "a", NOW + 180))?;
    let line = "PLANNING   human plans what comes next (7 min left): HYPHA_AGENT=human hypha conclude gives it back\n";
    assert!(watched.contains(line), "{watched}");
    Ok(())
}

#[test]
fn conclude_gives_back_a_planning_turn_that_added_nothing_so_that_the_next_planner_starts_at_once()
-> Result<(), Box<dyn Error>> {
    let setting = project("planning-given-back")?;
    goal(&setting)?;
    let human = named(&setting, HUMAN, NOW);
    act(&NEXT, &human, planning())?;
    let given = act(&CONCLUDE, &human, Arguments::default())?;
    assert!(given.starts_with(GIVEN_BACK), "{given}");
    assert_eq!(lease(&setting)?, None);
    let agent = act(&NEXT, &named(&setting, "a", NOW + 1), planning())?;
    assert!(agent.starts_with("nothing ready: you plan what comes next"), "{agent}");
    Ok(())
}

#[test]
fn conclude_ends_a_planning_turn_that_added_steps_and_keeps_what_it_saw() -> Result<(), Box<dyn Error>> {
    let setting = project("planning-ended")?;
    goal(&setting)?;
    let human = named(&setting, HUMAN, NOW);
    act(&NEXT, &human, planning())?;
    let seen = lease(&setting)?.ok_or("no planning lease")?.seq;
    let step = Arguments::default()
        .with("parent", "g-0001")
        .with("from", vec!["g-0001".to_owned()])
        .with("criterion", "a table loads");
    added(&human, "task", "Read the sheets", step)?;
    let ended = Call { now: NOW + 60, ..human };
    let given = act(&CONCLUDE, &ended, Arguments::default())?;
    assert!(given.starts_with(GIVEN_BACK), "{given}");
    let kept = lease(&setting)?.ok_or("no planning lease")?;
    assert_eq!((kept.owner.as_str(), kept.until, kept.seq), (HUMAN, NOW + 60, seen));
    Ok(())
}

#[test]
fn conclude_of_a_planning_turn_with_a_result_is_refused_with_the_fix_and_keeps_the_turn() -> Result<(), Box<dyn Error>>
{
    let setting = project("planning-nothing")?;
    goal(&setting)?;
    let human = named(&setting, HUMAN, NOW);
    act(&NEXT, &human, planning())?;
    for given in [
        Arguments::default().with("nothing", "x"),
        Arguments::default().with("finding", vec!["x".to_owned()]),
    ] {
        let refused = act(&CONCLUDE, &human, given).err().ok_or("conclude took a result")?;
        assert_eq!(
            (refused.code, refused.message.lines().next().unwrap_or_default()),
            (
                Code::Refused,
                "you hold the planning turn, not a task: end it with hypha conclude and nothing else, after you \
                 record what you found with hypha add finding"
            )
        );
    }
    assert_eq!(lease(&setting)?.map(|held| held.owner), Some(HUMAN.to_owned()));
    Ok(())
}

#[test]
fn conclude_without_a_claim_gives_back_no_planning_turn_of_another_or_one_that_lapsed() -> Result<(), Box<dyn Error>> {
    let setting = project("planning-not-mine")?;
    goal(&setting)?;
    act(&NEXT, &named(&setting, "a", NOW), planning())?;
    let unclaimed = "you hold no claim: pass --task <id>, or claim a task with hypha next --claim";
    for (actor, now) in [(HUMAN, NOW + 1), ("a", NOW + PLAN_SECONDS)] {
        let refused = act(&CONCLUDE, &named(&setting, actor, now), Arguments::default())
            .err()
            .ok_or("conclude gave back a turn not held")?;
        assert!(refused.message.starts_with(unclaimed), "{}", refused.message);
    }
    assert_eq!(lease(&setting)?.map(|held| held.owner), Some("a".to_owned()));
    Ok(())
}
