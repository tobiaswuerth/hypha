use hypha_domain::audit::{Concern, Trouble};
use hypha_domain::render::review::{AGAIN, MOST_REVIEW, NOTHING_TO_REVIEW, attention, review};

fn concern(trouble: Trouble, subject: &str, command: &str) -> Concern {
    Concern {
        trouble,
        subject: subject.to_owned(),
        command: command.to_owned(),
        asking: true,
    }
}

#[test]
fn nothing_to_review_says_so_and_raises_no_attention() {
    assert_eq!(review(&[]), format!("{NOTHING_TO_REVIEW}\n"));
    assert_eq!(attention(&[]), None);
}

#[test]
fn each_list_has_its_total_its_items_with_their_command_and_is_cut() {
    let mut concerns = vec![concern(
        Trouble::Marked,
        "t-1 task open \"Parse\"",
        "hypha update t-1 --reviewed",
    )];
    concerns.extend((0..=MOST_REVIEW).map(|place| {
        concern(
            Trouble::Stale,
            &format!("b on t-{place}, no checkpoint for 2 h"),
            &format!("hypha next --task t-{place}"),
        )
    }));
    let text = review(&concerns);
    let expected = "review: 7 things to look at, most urgent first\n\
                    MARKED     1 node marked for review\n\
                    \x20          t-1 task open \"Parse\": hypha update t-1 --reviewed\n\
                    STALE      6 stale claims\n\
                    \x20          b on t-0, no checkpoint for 2 h: hypha next --task t-0\n";
    assert!(text.starts_with(expected), "{text}");
    assert!(text.ends_with(&format!("\n           1 more: {AGAIN}\n")), "{text}");
}

#[test]
fn attention_counts_each_trouble_and_names_the_stale_claims() {
    let concerns = [
        concern(Trouble::Unproven, "f-1 finding stated \"Spans\"", "x"),
        concern(Trouble::Unproven, "f-2 finding stated \"Fonts\"", "x"),
        concern(Trouble::Stale, "c on t-5, no checkpoint for 3 h", "x"),
    ];
    assert_eq!(
        attention(&concerns),
        Some(
            "ATTENTION  2 findings without evidence · 1 stale claim (c on t-5, no checkpoint for 3 h): hypha review \
             lists them\n"
                .to_owned()
        )
    );
}
