use core::cmp::Reverse;
use std::collections::BTreeMap;

use crate::profiles::PROFILES;
use crate::values::Job;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finish {
    pub result: String,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleStats {
    pub role: String,
    pub runs: usize,
    pub live: usize,
    pub endings: Vec<Finish>,
    pub mean_seconds: i64,
    pub median_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Follow {
    pub from: String,
    pub to: String,
    pub count: usize,
    pub mean_gap_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    pub jobs: usize,
    pub roles: Vec<RoleStats>,
    pub transitions: Vec<Follow>,
}

fn rounded(total: i64, count: usize) -> i64 {
    let count = i64::try_from(count).unwrap_or(i64::MAX).max(1);
    total.saturating_add(count / 2) / count
}

fn durations(jobs: &[&Job]) -> Vec<i64> {
    let mut lasted: Vec<i64> = jobs
        .iter()
        .filter(|job| job.ended_at > 0 && job.ended_at >= job.started_at)
        .map(|job| job.ended_at - job.started_at)
        .collect();
    lasted.sort_unstable();
    lasted
}

fn median(sorted: &[i64]) -> i64 {
    let middle = sorted.len() / 2;
    let high = sorted.get(middle).copied().unwrap_or_default();
    let low = sorted.get(middle.saturating_sub(1)).copied().unwrap_or_default();
    if sorted.len().is_multiple_of(2) {
        return rounded(low.saturating_add(high), 2);
    }
    high
}

fn endings(jobs: &[&Job]) -> Vec<Finish> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for job in jobs.iter().filter(|job| job.ended_at > 0) {
        *counts.entry(job.result.as_str()).or_default() += 1;
    }
    let mut found: Vec<Finish> = counts
        .into_iter()
        .map(|(result, count)| Finish {
            result: result.to_owned(),
            count,
        })
        .collect();
    found.sort_by_key(|each| Reverse(each.count));
    found
}

fn of_role(role: &str, jobs: &[Job], live: &[String]) -> RoleStats {
    let mine: Vec<&Job> = jobs.iter().filter(|job| job.profile == role).collect();
    let lasted = durations(&mine);
    RoleStats {
        role: role.to_owned(),
        runs: mine.len(),
        live: mine
            .iter()
            .filter(|job| job.ended_at == 0 && live.contains(&job.name))
            .count(),
        endings: endings(&mine),
        mean_seconds: rounded(lasted.iter().sum(), lasted.len()),
        median_seconds: median(&lasted),
    }
}

fn gap(earlier: &Job, later: &Job) -> i64 {
    if earlier.ended_at > 0 && later.started_at >= earlier.ended_at {
        later.started_at - earlier.ended_at
    } else {
        0
    }
}

fn transitions(jobs: &[Job]) -> Vec<Follow> {
    let mut ordered: Vec<&Job> = jobs
        .iter()
        .filter(|job| PROFILES.iter().any(|profile| profile.name == job.profile))
        .collect();
    ordered.sort_by_key(|job| (job.started_at, job.n));
    let mut pairs: BTreeMap<(&str, &str), (usize, i64)> = BTreeMap::new();
    for (earlier, later) in ordered.iter().zip(ordered.iter().skip(1)) {
        let seen = pairs
            .entry((earlier.profile.as_str(), later.profile.as_str()))
            .or_default();
        seen.0 += 1;
        seen.1 = seen.1.saturating_add(gap(earlier, later));
    }
    let mut found: Vec<Follow> = pairs
        .into_iter()
        .map(|((from, to), (count, total))| Follow {
            from: from.to_owned(),
            to: to.to_owned(),
            count,
            mean_gap_seconds: rounded(total, count),
        })
        .collect();
    found.sort_by_key(|each| Reverse(each.count));
    found
}

#[must_use]
pub fn history(jobs: &[Job], live: &[String]) -> Stats {
    Stats {
        jobs: jobs.len(),
        roles: PROFILES
            .iter()
            .map(|profile| of_role(profile.name, jobs, live))
            .collect(),
        transitions: transitions(jobs),
    }
}
