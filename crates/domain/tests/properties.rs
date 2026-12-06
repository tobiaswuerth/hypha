use std::collections::BTreeSet;
use std::error::Error;

use hypha_domain::ids::{ALPHABET, ID_CHARS, MOST_ID_ATTEMPTS, mint, nickname, splitmix64};
use hypha_domain::kinds::Kind;
use hypha_domain::playbook::{Playbook, parse, written};
use hypha_domain::policy::{KEYS, assignment, policy};
use hypha_domain::states::{Facts, TaskState, state};
use hypha_domain::statuses::{STATUSES, Status};
use hypha_domain::values::{Claim, Node};

const SEED: u64 = 20_261_206;
const ROUNDS: u64 = 300;
const NOW: i64 = 1_000_000;

struct Dice(u64);

impl Dice {
    fn new(round: u64) -> Self {
        Self(splitmix64(SEED ^ round))
    }

    fn next(&mut self) -> u64 {
        self.0 = splitmix64(self.0);
        self.0
    }

    fn below(&mut self, count: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(count.max(1)).unwrap_or(1)).unwrap_or_default()
    }

    fn between(&mut self, least: usize, most: usize) -> usize {
        least + self.below(most - least + 1)
    }

    fn chance(&mut self) -> bool {
        self.below(2) == 0
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> Result<&'a T, Box<dyn Error>> {
        let at = self.below(items.len());
        items.get(at).ok_or_else(|| "nothing to pick from".into())
    }

    fn text(&mut self, alphabet: &str, longest: usize) -> String {
        let letters: Vec<char> = alphabet.chars().collect();
        let length = self.below(longest + 1);
        (0..length)
            .filter_map(|_| letters.get(self.below(letters.len())).copied())
            .collect()
    }
}

fn some_playbook(dice: &mut Dice) -> Playbook {
    let mut book = Playbook::default();
    let mut keys = KEYS.to_vec();
    for _ in 0..dice.below(keys.len() + 1) {
        let key = keys.remove(dice.below(keys.len()));
        let limit = key.limit();
        book.policy.push((key, dice.between(limit.least, limit.most)));
    }
    book.agents = dice.chance().then(|| dice.between(1, 16));
    book.runs = dice.chance().then(|| dice.between(1, 500));
    book.check_seconds = dice.chance().then(|| dice.between(1, 3_600));
    book.model = if dice.chance() {
        Some(dice.text("abcXYZ019-_.:/=# ", 12).trim().to_owned())
    } else {
        None
    };
    book
}

#[test]
fn a_written_playbook_reads_back_as_the_same_playbook() -> Result<(), Box<dyn Error>> {
    for round in 0..ROUNDS {
        let book = some_playbook(&mut Dice::new(round));
        let text = written(&book);
        let read = parse("p.txt", &text).map_err(|failure| format!("round {round}: {failure}\n{text}"))?;
        assert_eq!(read, book, "round {round}\n{text}");
        assert_eq!(written(&read), text, "round {round}");
    }
    Ok(())
}

#[test]
fn any_text_either_reads_as_a_playbook_or_is_refused_with_a_message_that_names_the_file() -> Result<(), Box<dyn Error>>
{
    let pieces = [
        "[policy]",
        "[drive]",
        "[role work]",
        "[role nobody]",
        "[",
        "]",
        "reviews = 3",
        "reviews = 99",
        "agents = 2",
        "agents = x",
        "model = m",
        "  indented",
        "# note",
        "=",
        "",
        "\u{feff}",
        "\u{2028}",
        "é = ü",
    ];
    for round in 0..ROUNDS {
        let mut dice = Dice::new(round);
        let lines: Vec<&str> = (0..dice.below(12))
            .map(|_| dice.pick(&pieces).copied())
            .collect::<Result<_, _>>()?;
        let text = lines.join(if dice.chance() { "\n" } else { "\r\n" });
        match parse("p.txt", &text) {
            Ok(book) => assert_eq!(parse("p.txt", &written(&book)).as_ref(), Ok(&book), "{text:?}"),
            Err(failure) => assert!(failure.message.contains("p.txt"), "{text:?}: {}", failure.message),
        }
    }
    Ok(())
}

#[test]
fn a_limit_is_assigned_exactly_when_its_value_lies_within_its_bounds() -> Result<(), Box<dyn Error>> {
    for round in 0..ROUNDS {
        let mut dice = Dice::new(round);
        let limit = dice.pick(&KEYS)?.limit();
        let value = dice.between(0, limit.most + 5);
        let spaced = if dice.chance() { " " } else { "" };
        let inside = (limit.least..=limit.most).contains(&value);
        let set = assignment(&format!("{}{spaced}={spaced}{value}", limit.name));
        match set {
            Ok(done) => assert!(inside && done == (limit.key, value), "{} {value}", limit.name),
            Err(failure) => assert!(!inside && !failure.message.is_empty(), "{} {value}", limit.name),
        }
        let stored = [(limit.stored(), value.to_string())];
        let kept = policy(&stored).get(limit.key);
        assert_eq!(kept, if inside { value } else { limit.usual() });
    }
    Ok(())
}

#[test]
fn minted_ids_are_well_formed_and_a_retry_never_repeats_an_id() -> Result<(), Box<dyn Error>> {
    let mut seen = BTreeSet::new();
    for round in 0..ROUNDS {
        let mut dice = Dice::new(round);
        let (entropy, ordinal) = (dice.next(), dice.below(10_000));
        let kind = *dice.pick(&[Kind::Task, Kind::Goal, Kind::Finding, Kind::Question])?;
        let tries: Vec<String> = (0..MOST_ID_ATTEMPTS)
            .map(|attempt| mint(kind, entropy, ordinal, attempt))
            .collect::<Result<_, _>>()?;
        let different: BTreeSet<&String> = tries.iter().collect();
        assert_eq!(different.len(), tries.len(), "round {round}");
        for id in &tries {
            let (prefix, tail) = id.split_once('-').ok_or("an id without a dash")?;
            assert_eq!(prefix, kind.prefix());
            assert!(
                tail.chars().count() == ID_CHARS && tail.chars().all(|ch| ALPHABET.contains(ch)),
                "{id}"
            );
        }
        assert!(mint(kind, entropy, ordinal, MOST_ID_ATTEMPTS).is_err());
        assert_eq!(tries.first(), mint(kind, entropy, ordinal, 0).ok().as_ref());
        assert!(
            seen.insert(nickname(entropy)),
            "two entropies share a nickname in round {round}"
        );
    }
    Ok(())
}

fn some_node(dice: &mut Dice, id: &str) -> Result<Node, Box<dyn Error>> {
    Ok(Node {
        status: *dice.pick(&STATUSES)?,
        ..Node::new(id, Kind::Task, "a task")
    })
}

#[test]
fn a_task_is_in_the_one_state_its_status_and_facts_call_for() -> Result<(), Box<dyn Error>> {
    for round in 0..ROUNDS {
        let mut dice = Dice::new(round);
        let mut task = some_node(&mut dice, "t-0")?;
        let lease = i64::try_from(dice.between(0, 4_000))?;
        task.claim = dice.chance().then(|| Claim {
            owner: "a".to_owned(),
            session: 1,
            lease_until: NOW - 2_000 + lease,
            taken_at: NOW - 2_000,
        });
        let blockers = (0..dice.below(4))
            .map(|at| some_node(&mut dice, &format!("t-{}", at + 1)))
            .collect::<Result<Vec<Node>, _>>()?;
        let circle = if dice.chance() {
            vec!["t-9".to_owned()]
        } else {
            Vec::new()
        };
        let facts = Facts {
            blockers: &blockers,
            circle: &circle,
            run: dice.chance().then_some("b"),
            moot: dice.chance(),
            parked: dice.chance(),
            unfinished: dice.chance(),
            stuck: dice.below(3),
            findings: dice.below(3),
        };
        let got = state(&task, &facts, NOW);
        assert_eq!(got, state(&task, &facts, NOW));
        let waiting = blockers.iter().filter(|blocker| !blocker.status.settled()).count();
        match task.status {
            Status::Done if facts.findings > 0 => assert_eq!(got, TaskState::Review(facts.findings)),
            Status::Done => assert_eq!(got, TaskState::Done),
            Status::Dropped => assert_eq!(got, TaskState::Dropped),
            Status::Later => assert_eq!(got, TaskState::Later),
            _ => {
                assert!(!matches!(
                    got,
                    TaskState::Done | TaskState::Dropped | TaskState::Review(_)
                ));
                let running = facts.run.is_some() || matches!(got, TaskState::Running(_));
                assert_eq!(matches!(got, TaskState::Running(_)), running, "round {round}");
                let free = !running && !facts.parked && !facts.moot && circle.is_empty() && waiting == 0;
                let stuck = free && facts.stuck > 0;
                assert_eq!(got == TaskState::Stuck(facts.stuck), stuck, "round {round}");
                assert_eq!(
                    got == TaskState::Ready,
                    free && !stuck && !facts.unfinished,
                    "round {round}"
                );
                assert_eq!(
                    got == TaskState::Planning,
                    free && !stuck && facts.unfinished,
                    "round {round}"
                );
            }
        }
    }
    Ok(())
}
