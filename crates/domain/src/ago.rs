pub const MINUTE: i64 = 60;
pub const HOUR: i64 = 3_600;
pub const DAY: i64 = 86_400;

#[must_use]
pub fn span(seconds: i64) -> String {
    let seconds = seconds.max(0);
    if seconds < MINUTE {
        "under 1 min".to_owned()
    } else if seconds < HOUR {
        format!("{} min", seconds / MINUTE)
    } else if seconds < DAY {
        format!("{} h", seconds / HOUR)
    } else {
        format!("{} d", seconds / DAY)
    }
}

#[must_use]
pub fn elapsed(seconds: i64) -> String {
    if seconds < MINUTE {
        "just now".to_owned()
    } else {
        format!("{} ago", span(seconds))
    }
}

#[must_use]
pub fn since(at: i64, now: i64) -> String {
    elapsed(now.saturating_sub(at))
}

#[must_use]
pub fn lease(until: i64, now: i64) -> String {
    let left = until.saturating_sub(now);
    if left > 0 {
        format!("{} left", span(left))
    } else {
        format!("expired {}", elapsed(left.saturating_neg()))
    }
}
