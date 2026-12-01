use crate::values::{Marker, Node};

#[must_use]
pub fn markers(node: &Node, now: i64) -> Vec<Marker> {
    let review = node.review.then_some(Marker::Review);
    let claimed = node.claim.as_ref().map(|claim| {
        let left = claim.lease_until.saturating_sub(now);
        if left > 0 {
            Marker::Claimed {
                owner: claim.owner.clone(),
                left,
            }
        } else {
            Marker::LeaseExpired
        }
    });
    review.into_iter().chain(claimed).collect()
}

#[must_use]
pub fn line(node: &Node, markers: &[Marker]) -> String {
    let mut words = vec![node.id.clone(), node.kind.to_string(), node.status.to_string()];
    if !node.area.is_empty() {
        words.push(node.area.clone());
    }
    words.push(format!("\"{}\"", node.title));
    words.extend(markers.iter().map(ToString::to_string));
    words.join(" ")
}

#[must_use]
pub fn header(node: &Node) -> String {
    format!(
        "{} {} {} v{} p{} \"{}\"",
        node.id, node.kind, node.status, node.version, node.priority, node.title
    )
}
