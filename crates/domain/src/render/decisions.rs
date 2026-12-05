use crate::decisions::yours;
use crate::render::line::line;
use crate::values::Node;

const OPEN: &str = "Nobody answered this question: decide it, as the rules below say.";
const LEFT: &str = "The human left this question to you: choose, and do not leave it open.";

#[must_use]
pub fn matter(question: &Node, shown: &str, answer: Option<&Node>, recent: &[&Node]) -> String {
    let mut parts = vec![shown.trim_end().to_owned(), says(question, answer)];
    if !recent.is_empty() {
        let rows: Vec<String> = recent.iter().map(|node| format!("- {}", line(node, &[]))).collect();
        let area = if question.area.is_empty() {
            "the project without an area"
        } else {
            question.area.as_str()
        };
        parts.push(format!("NEWEST DECISIONS AND FINDINGS OF {area}\n{}", rows.join("\n")));
    }
    parts.join("\n\n") + "\n"
}

fn says(question: &Node, answer: Option<&Node>) -> String {
    match answer {
        Some(answer) => {
            let said = format!(
                "The human answered it with {}: do not decide again, turn the answer into work.\n{}",
                line(answer, &[]),
                answer.body.trim_end()
            );
            said.trim_end().to_owned()
        }
        None if yours(question) => LEFT.to_owned(),
        None => OPEN.to_owned(),
    }
}
