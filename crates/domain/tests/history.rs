use hypha_domain::history::{Finish, Follow, RoleStats, history};
use hypha_domain::values::Job;

fn job(n: i64, name: &str, role: &str, started: i64, ended: i64, result: &str) -> Job {
    Job {
        n,
        ended_at: ended,
        result: result.to_owned(),
        ..Job::new(name, role, "", started)
    }
}

fn log() -> Vec<Job> {
    vec![
        job(1, "a1", "plan", 100, 130, "planned"),
        job(2, "a2", "work", 140, 200, "concluded"),
        job(3, "a1", "work", 150, 190, "returned"),
        job(4, "a3", "review", 210, 220, "reviewed"),
        job(5, "a2", "work", 230, 300, "concluded"),
        job(6, "a1", "work", 240, 0, ""),
        job(7, "a4", "plan", 250, 0, ""),
    ]
}

fn role<'a>(found: &'a [RoleStats], name: &str) -> Option<&'a RoleStats> {
    found.iter().find(|stats| stats.role == name)
}

#[test]
fn each_role_counts_its_runs_how_they_ended_and_how_long_they_took() {
    let stats = history(&log(), &["a1".to_owned(), "a4".to_owned()]);
    assert_eq!(stats.jobs, 7);
    let names: Vec<&str> = stats.roles.iter().map(|each| each.role.as_str()).collect();
    assert_eq!(names, ["plan", "work", "review", "tidy"]);
    let ending = |result: &str, count| Finish {
        result: result.to_owned(),
        count,
    };
    assert_eq!(
        role(&stats.roles, "work"),
        Some(&RoleStats {
            role: "work".to_owned(),
            runs: 4,
            live: 1,
            endings: vec![ending("concluded", 2), ending("returned", 1)],
            mean_seconds: 57,
            median_seconds: 60,
        })
    );
    assert_eq!(
        role(&stats.roles, "plan"),
        Some(&RoleStats {
            role: "plan".to_owned(),
            runs: 2,
            live: 1,
            endings: vec![ending("planned", 1)],
            mean_seconds: 30,
            median_seconds: 30,
        })
    );
    assert_eq!(
        role(&stats.roles, "review").map(|each| (each.mean_seconds, each.median_seconds)),
        Some((10, 10))
    );
}

#[test]
fn a_role_that_never_ran_has_zeros() {
    let stats = history(&log(), &[]);
    assert_eq!(
        role(&stats.roles, "tidy"),
        Some(&RoleStats {
            role: "tidy".to_owned(),
            runs: 0,
            live: 0,
            endings: Vec::new(),
            mean_seconds: 0,
            median_seconds: 0,
        })
    );
    assert_eq!(role(&stats.roles, "work").map(|each| each.live), Some(0));
}

#[test]
fn the_median_of_an_even_count_is_the_mean_of_the_middle_two_rounded_up() {
    let jobs = vec![
        job(1, "a", "work", 0, 10, "concluded"),
        job(2, "a", "work", 0, 21, "concluded"),
        job(3, "a", "work", 0, 100, "concluded"),
        job(4, "a", "work", 0, 400, "concluded"),
    ];
    let work = history(&jobs, &[]);
    let found = role(&work.roles, "work").map(|each| (each.mean_seconds, each.median_seconds));
    assert_eq!(found, Some((133, 61)));
}

#[test]
fn a_job_that_ended_before_it_started_does_not_count_toward_the_times() {
    let jobs = vec![
        job(1, "a", "work", 50, 40, "concluded"),
        job(2, "a", "work", 60, 70, "concluded"),
    ];
    let work = history(&jobs, &[]);
    assert_eq!(
        role(&work.roles, "work").map(|each| (each.runs, each.mean_seconds)),
        Some((2, 10))
    );
}

#[test]
fn a_run_the_scheduler_reclaimed_counts_among_its_roles_endings_as_lost() {
    let jobs = vec![
        job(1, "a", "work", 0, 10, "concluded"),
        job(2, "b", "work", 20, 95, "lost"),
        job(3, "c", "work", 30, 100, "lost"),
    ];
    let work = history(&jobs, &[]);
    let endings = role(&work.roles, "work").map(|each| each.endings.clone());
    assert_eq!(
        endings,
        Some(vec![
            Finish {
                result: "lost".to_owned(),
                count: 2
            },
            Finish {
                result: "concluded".to_owned(),
                count: 1
            },
        ])
    );
}

#[test]
fn consecutive_jobs_by_start_make_the_directly_follows_transitions_with_their_mean_gap() {
    let mut jobs = log();
    jobs.reverse();
    let stats = history(&jobs, &[]);
    let found: Vec<(&str, &str, usize, i64)> = stats
        .transitions
        .iter()
        .map(|each| (each.from.as_str(), each.to.as_str(), each.count, each.mean_gap_seconds))
        .collect();
    assert_eq!(
        found,
        [
            ("work", "work", 2, 0),
            ("plan", "work", 1, 10),
            ("review", "work", 1, 10),
            ("work", "plan", 1, 0),
            ("work", "review", 1, 20),
        ]
    );
}

#[test]
fn a_transition_names_its_roles_its_count_and_its_gap() {
    let jobs = vec![job(1, "a", "plan", 10, 20, "planned"), job(2, "b", "work", 25, 0, "")];
    assert_eq!(
        history(&jobs, &[]).transitions,
        [Follow {
            from: "plan".to_owned(),
            to: "work".to_owned(),
            count: 1,
            mean_gap_seconds: 5,
        }]
    );
}

#[test]
fn an_empty_log_has_no_transitions_and_every_role_at_zero() {
    let stats = history(&[], &[]);
    assert_eq!((stats.jobs, stats.transitions.len(), stats.roles.len()), (0, 0, 4));
    assert!(stats.roles.iter().all(|each| each.runs == 0));
}

#[test]
fn a_run_of_a_role_that_was_taken_out_is_counted_as_a_job_but_follows_and_is_followed_by_no_role() {
    let jobs = [
        job(1, "a1", "work", 100, 130, "concluded"),
        job(2, "a2", "decide", 140, 150, "decided"),
        job(3, "a3", "rethink", 160, 170, "planned"),
        job(4, "a4", "work", 180, 190, "concluded"),
    ];
    let stats = history(&jobs, &[]);
    assert_eq!(stats.jobs, 4);
    assert_eq!(stats.roles.iter().map(|each| each.runs).sum::<usize>(), 2);
    let pairs: Vec<(&str, &str, usize)> = stats
        .transitions
        .iter()
        .map(|each| (each.from.as_str(), each.to.as_str(), each.count))
        .collect();
    assert_eq!(pairs, [("work", "work", 1)]);
}
