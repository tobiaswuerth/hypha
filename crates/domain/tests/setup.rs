use hypha_domain::setup::{AGENTS, END, START, Written, agents_file, report, section};

const STEPS: &str = "Hypha holds this project's tasks.\n1. Call orient first.";

#[test]
fn a_new_agents_file_holds_the_hypha_section_alone() {
    let expected = format!("{START}\n## Hypha\n\n{STEPS}\n{END}\n");
    assert_eq!(section(STEPS), expected);
    assert_eq!(agents_file(None, STEPS), Some(expected));
}

#[test]
fn an_agents_file_keeps_its_text_and_gains_the_section_once() {
    assert_eq!(
        agents_file(Some("# Rules\n\nBe kind.\n"), STEPS),
        Some(format!("# Rules\n\nBe kind.\n\n{}", section(STEPS)))
    );
    assert_eq!(
        agents_file(Some("# Rules"), STEPS),
        Some(format!("# Rules\n\n{}", section(STEPS)))
    );
    let again = format!("# Rules\n\n{}", section(STEPS));
    assert_eq!(agents_file(Some(&again), STEPS), None);
}

#[test]
fn the_report_says_whether_init_made_the_agents_file_added_to_it_or_kept_it() {
    assert_eq!(AGENTS, "AGENTS.md");
    assert_eq!(
        report(Written::Created),
        "AGENTS.md  created with the Hypha section every agent reads\n"
    );
    assert_eq!(
        report(Written::Appended),
        "AGENTS.md  gained the Hypha section every agent reads; the rest is as it was\n"
    );
    assert_eq!(report(Written::Kept), "AGENTS.md  has the Hypha section already\n");
}
