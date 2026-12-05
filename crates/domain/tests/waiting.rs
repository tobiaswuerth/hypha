use std::error::Error;

use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::{Relation, admit};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Lease, Link, Node};
use hypha_domain::waiting::{Deadlock, closing, deadlocks, left_in_place, unlinking, unseen};

fn node(id: &str, kind: Kind) -> Node {
    Node::new(id, kind, "a node")
}

fn at(id: &str, kind: Kind, status: Status) -> Node {
    Node {
        status,
        ..node(id, kind)
    }
}

fn linked(source: &str, relation: Relation, target: &str, seq: i64) -> Link {
    Link {
        seq,
        ..Link::new(source, relation, target)
    }
}

const KEPT: i64 = i64::MAX;

fn refusal(nodes: &[Node], links: &[Link], new: &Link) -> Option<(Code, String)> {
    closing(nodes, links, new, KEPT)
        .err()
        .map(|failure| (failure.code, failure.message))
}

fn world() -> Vec<Node> {
    vec![
        node("t-1", Kind::Task),
        node("t-2", Kind::Task),
        node("t-3", Kind::Task),
        node("g-1", Kind::Goal),
        node("q-1", Kind::Question),
    ]
}

#[test]
fn a_whole_that_blocks_its_own_part_is_refused_with_the_cycle_and_the_command_that_breaks_it() {
    let links = [linked("t-1", Relation::Blocks, "t-2", 4)];
    let new = Link::new("t-2", Relation::PartOf, "t-1");
    let message = "t-2 part_of t-1 would close a cycle of waiting, since t-1 blocks t-2: a task waits for what blocks \
                   it and a whole for its parts, so unlink one of these first, the newest with hypha update t-1 \
                   --unlink blocks:t-2, or leave the new link out";
    assert_eq!(
        refusal(&world(), &links, &new),
        Some((Code::Refused, message.to_owned()))
    );
}

#[test]
fn a_goal_that_blocks_a_task_that_is_part_of_it_is_refused() {
    let links = [linked("t-1", Relation::PartOf, "g-1", 2)];
    let new = Link::new("g-1", Relation::Blocks, "t-1");
    let refused = refusal(&world(), &links, &new).map(|(_, message)| message);
    assert!(refused.is_some_and(|message| {
        message.starts_with("g-1 blocks t-1 would close a cycle of waiting, since t-1 part_of g-1:")
    }));
}

#[test]
fn a_long_cycle_through_blocks_a_part_and_a_goal_is_refused_and_names_every_step() {
    let links = [
        linked("t-1", Relation::Blocks, "t-2", 3),
        linked("t-2", Relation::PartOf, "g-1", 9),
    ];
    let new = Link::new("g-1", Relation::Blocks, "t-1");
    let refused = refusal(&world(), &links, &new).map(|(_, message)| message);
    let message = refused.unwrap_or_default();
    assert!(message.contains("since t-1 blocks t-2, t-2 part_of g-1:"), "{message}");
    assert!(
        message.contains("the newest with hypha update t-2 --unlink part_of:g-1,"),
        "{message}"
    );
}

#[test]
fn a_refusal_names_only_a_link_kept_before_this_call_and_else_asks_to_leave_a_new_one_out() {
    let links = [
        linked("t-1", Relation::Blocks, "t-2", 5),
        linked("t-3", Relation::PartOf, "t-1", 7),
    ];
    let new = Link::new("t-2", Relation::Blocks, "t-3");
    let told = |kept| {
        closing(&world(), &links, &new, kept)
            .err()
            .map(|failure| failure.message)
    };
    let kept = told(5).unwrap_or_default();
    assert!(
        kept.contains("the newest with hypha update t-1 --unlink blocks:t-2, or leave the new link out"),
        "{kept}"
    );
    let own = told(4).unwrap_or_default();
    assert!(
        own.ends_with("parts, so leave out one of the links this call adds"),
        "{own}"
    );
}

#[test]
fn a_long_cycle_names_its_first_and_last_steps_and_counts_the_rest() {
    let name = |at: i64| format!("t-{at}");
    let nodes: Vec<Node> = (0..30).map(|at| node(&name(at), Kind::Task)).collect();
    let links: Vec<Link> = (0..29)
        .map(|at| linked(&name(at), Relation::Blocks, &name(at + 1), at))
        .collect();
    let message =
        refusal(&nodes, &links, &Link::new("t-29", Relation::Blocks, "t-0")).map_or_default(|(_, message)| message);
    let steps = "since t-0 blocks t-1, t-1 blocks t-2, t-2 blocks t-3, 23 more, t-26 blocks t-27, t-27 blocks t-28, \
                 t-28 blocks t-29:";
    assert!(message.contains(steps), "{message}");
}

#[test]
fn the_shortest_way_back_names_the_cycle() {
    let links = [
        linked("t-1", Relation::Blocks, "t-2", 1),
        linked("t-2", Relation::Blocks, "t-3", 2),
        linked("t-1", Relation::Blocks, "t-3", 3),
    ];
    let new = Link::new("t-3", Relation::Blocks, "t-1");
    let message = refusal(&world(), &links, &new).map(|(_, message)| message);
    assert!(message.is_some_and(|text| text.contains("since t-1 blocks t-3:")));
}

#[test]
fn a_chain_a_diamond_and_parts_that_block_in_order_pass() {
    let nodes = world();
    let chain = [
        linked("t-1", Relation::Blocks, "t-2", 1),
        linked("t-2", Relation::Blocks, "t-3", 2),
    ];
    assert_eq!(
        closing(&nodes, &chain, &Link::new("t-1", Relation::Blocks, "t-3"), KEPT),
        Ok(())
    );
    let diamond = [
        linked("t-1", Relation::Blocks, "t-2", 1),
        linked("t-1", Relation::Blocks, "t-3", 2),
        linked("t-2", Relation::PartOf, "g-1", 3),
    ];
    assert_eq!(
        closing(&nodes, &diamond, &Link::new("t-3", Relation::PartOf, "g-1"), KEPT),
        Ok(())
    );
    let ordered = [
        linked("t-2", Relation::PartOf, "t-1", 1),
        linked("t-3", Relation::PartOf, "t-1", 2),
    ];
    assert_eq!(
        closing(&nodes, &ordered, &Link::new("t-2", Relation::Blocks, "t-3"), KEPT),
        Ok(())
    );
    assert_eq!(
        closing(&nodes, &[], &Link::new("t-1", Relation::Blocks, "t-2"), KEPT),
        Ok(())
    );
}

#[test]
fn a_link_that_makes_nothing_wait_is_never_refused() {
    let nodes = world();
    let links = [
        linked("t-1", Relation::PartOf, "g-1", 1),
        linked("g-1", Relation::Blocks, "t-2", 2),
    ];
    for new in [
        Link::new("g-1", Relation::PartOf, "t-1"),
        Link::new("t-1", Relation::PartOf, "q-1"),
        Link::new("t-2", Relation::Relates, "t-1"),
        Link::new("g-1", Relation::Blocks, "ghost"),
    ] {
        assert_eq!(closing(&nodes, &links, &new, KEPT), Ok(()), "{new:?}");
    }
}

#[test]
fn a_goal_that_is_part_of_a_goal_does_not_wait_on_it() {
    let nodes = [
        node("g-1", Kind::Goal),
        node("g-2", Kind::Goal),
        node("t-1", Kind::Task),
    ];
    let links = [
        linked("g-2", Relation::PartOf, "g-1", 1),
        linked("g-1", Relation::Blocks, "t-1", 2),
    ];
    assert_eq!(
        closing(&nodes, &links, &Link::new("t-1", Relation::PartOf, "g-2"), KEPT),
        Ok(())
    );
    assert_eq!(deadlocks(&nodes, &links), Vec::new());
}

#[test]
fn a_cycle_that_an_older_store_holds_is_a_deadlock_with_its_newest_link_to_unlink() {
    let nodes = world();
    let links = [
        linked("t-1", Relation::Blocks, "t-2", 3),
        linked("t-2", Relation::PartOf, "g-1", 5),
        linked("g-1", Relation::Blocks, "t-1", 8),
        linked("t-3", Relation::Blocks, "t-1", 9),
    ];
    let found = deadlocks(&nodes, &links);
    assert_eq!(
        found,
        [Deadlock {
            members: vec!["g-1".to_owned(), "t-1".to_owned(), "t-2".to_owned()],
            unlink: linked("g-1", Relation::Blocks, "t-1", 8),
        }]
    );
    assert_eq!(
        found.first().map(Deadlock::command).as_deref(),
        Some("hypha update g-1 --unlink blocks:t-1")
    );
    assert_eq!(
        unlinking(&Link::new("t-2", Relation::PartOf, "g-1")),
        "hypha update t-2 --unlink part_of:g-1"
    );
}

#[test]
fn a_settled_member_or_a_way_in_without_a_way_out_is_no_deadlock() {
    let links = [
        linked("t-1", Relation::Blocks, "t-2", 1),
        linked("t-2", Relation::Blocks, "t-3", 2),
        linked("t-3", Relation::Blocks, "t-1", 3),
    ];
    assert_eq!(deadlocks(&world(), &links).len(), 1);
    let nodes: Vec<Node> = world()
        .into_iter()
        .map(|each| {
            if each.id == "t-2" {
                at("t-2", Kind::Task, Status::Done)
            } else {
                each
            }
        })
        .collect();
    assert_eq!(deadlocks(&nodes, &links), Vec::new());
    assert_eq!(
        deadlocks(&world(), &links.iter().take(2).cloned().collect::<Vec<_>>()),
        Vec::new()
    );
    assert_eq!(deadlocks(&[], &links), Vec::new());
}

#[test]
fn two_cycles_joined_by_a_link_are_two_deadlocks_in_order() {
    let nodes = [
        node("t-1", Kind::Task),
        node("t-2", Kind::Task),
        node("t-3", Kind::Task),
        node("t-4", Kind::Task),
        node("t-5", Kind::Task),
    ];
    let links = [
        linked("t-4", Relation::Blocks, "t-5", 1),
        linked("t-5", Relation::Blocks, "t-4", 2),
        linked("t-1", Relation::Blocks, "t-2", 3),
        linked("t-2", Relation::Blocks, "t-1", 4),
        linked("t-2", Relation::Blocks, "t-3", 5),
        linked("t-3", Relation::Blocks, "t-4", 6),
    ];
    let found = deadlocks(&nodes, &links);
    let members: Vec<Vec<&str>> = found
        .iter()
        .map(|each| each.members.iter().map(String::as_str).collect())
        .collect();
    assert_eq!(members, [["t-1", "t-2"], ["t-4", "t-5"]]);
    assert_eq!(found.iter().map(|each| each.unlink.seq).collect::<Vec<_>>(), [4, 2]);
}

#[test]
fn a_link_from_a_node_to_itself_is_a_deadlock_of_one() {
    let nodes = [node("t-1", Kind::Task)];
    let found = deadlocks(&nodes, &[linked("t-1", Relation::Blocks, "t-1", 1)]);
    assert_eq!(
        found.first().map(|each| each.members.clone()),
        Some(vec!["t-1".to_owned()])
    );
}

#[test]
fn a_deadlock_is_news_to_a_round_that_began_before_its_newest_link() {
    let found = deadlocks(
        &world(),
        &[
            linked("t-1", Relation::Blocks, "t-2", 3),
            linked("t-2", Relation::Blocks, "t-1", 7),
        ],
    );
    assert!(unseen(&found, 6));
    assert!(!unseen(&found, 7));
    assert!(!unseen(&[], 0));
}

#[test]
fn a_round_that_ended_after_the_cycle_left_it_in_place() -> Result<(), Box<dyn Error>> {
    let found = deadlocks(
        &world(),
        &[
            linked("t-1", Relation::Blocks, "t-2", 3),
            linked("t-2", Relation::Blocks, "t-1", 7),
        ],
    );
    let deadlock = found.first().ok_or("no deadlock")?;
    let round = |until: i64, seq: i64| Lease {
        name: "plan".to_owned(),
        owner: "a".to_owned(),
        until,
        seq,
    };
    assert!(!left_in_place(deadlock, None, 100));
    assert!(left_in_place(deadlock, Some(&round(100, 7)), 100));
    assert!(!left_in_place(deadlock, Some(&round(101, 7)), 100), "still running");
    assert!(
        !left_in_place(deadlock, Some(&round(100, 6)), 100),
        "began before the link"
    );
    Ok(())
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        usize::try_from(mixed % u64::try_from(sides).unwrap_or(1)).unwrap_or_default()
    }
}

#[test]
fn random_requests_for_links_never_leave_a_cycle_and_refuse_exactly_the_ones_that_would() -> Result<(), Box<dyn Error>>
{
    let nodes = vec![
        node("g-1", Kind::Goal),
        node("g-2", Kind::Goal),
        node("t-1", Kind::Task),
        node("t-2", Kind::Task),
        node("t-3", Kind::Task),
        node("t-4", Kind::Task),
        node("t-5", Kind::Task),
        node("q-1", Kind::Question),
    ];
    let relations = [Relation::Blocks, Relation::PartOf];
    for seed in 0..40 {
        let mut dice = Dice(seed);
        let mut links: Vec<Link> = Vec::new();
        for step in 0..300 {
            let source = nodes.get(dice.roll(nodes.len())).ok_or("no source")?;
            let target = nodes.get(dice.roll(nodes.len())).ok_or("no target")?;
            let relation = *relations.get(dice.roll(relations.len())).ok_or("no relation")?;
            let new = linked(&source.id, relation, &target.id, step + 1);
            if admit(source, target, relation, None).is_err()
                || links
                    .iter()
                    .any(|link| link.source == new.source && link.target == new.target && link.relation == new.relation)
            {
                continue;
            }
            let refused = closing(&nodes, &links, &new, KEPT).is_err();
            let mut grown = links.clone();
            grown.push(new.clone());
            assert_eq!(
                refused,
                !deadlocks(&nodes, &grown).is_empty(),
                "seed {seed} step {step}: {new:?}"
            );
            if !refused {
                links = grown;
            }
            assert_eq!(deadlocks(&nodes, &links), Vec::new(), "seed {seed} step {step}");
        }
    }
    Ok(())
}
