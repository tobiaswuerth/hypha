use crate::answers::{Code, Failure};

pub const RUN_GRACE_SECONDS: i64 = 60;

#[must_use]
pub const fn lease_until(now: i64, lease: i64, run_end: Option<i64>) -> i64 {
    match run_end {
        Some(end) => end.saturating_add(RUN_GRACE_SECONDS),
        None => now.saturating_add(lease),
    }
}

pub fn run_end(given: Option<&str>) -> Result<Option<i64>, Failure> {
    let Some(text) = given.filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    match text.parse::<i64>() {
        Ok(end) if end > 0 => Ok(Some(end)),
        _ => Err(Failure::new(
            Code::Argument,
            format!(
                "HYPHA_RUN_END is {text:?}, which is no time: leave it unset, or set it to the second a run ends at, as \
                 hypha work does"
            ),
        )),
    }
}
