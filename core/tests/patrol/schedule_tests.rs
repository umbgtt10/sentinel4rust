// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use sentinel4rust::model::onboarding::onboarded_repo::OnboardedRepo;
use sentinel4rust::model::round_step::RoundStep;
use sentinel4rust::model::run_outcome::RunOutcome;
use sentinel4rust::model::skip_reason::SkipReason;
use sentinel4rust::model::value::commit_hash::CommitHash;
use sentinel4rust::model::value::counts::MutantCounts;
use sentinel4rust::model::value::timestamp::Timestamp;
use sentinel4rust::patrol::next::Next;
use sentinel4rust::patrol::patrol_constants::MAX_BACKOFF;
use sentinel4rust::patrol::schedule::Schedule;
use std::time::Duration;

const PAUSE: Duration = Duration::from_secs(300);

fn head(c: char) -> CommitHash {
    CommitHash::parse(&c.to_string().repeat(40)).unwrap()
}

fn repos(names: &[&str]) -> Vec<OnboardedRepo> {
    names
        .iter()
        .map(|n| OnboardedRepo {
            name: (*n).to_string(),
            url: String::new(),
            branch: "main".to_string(),
            jobs: 1,
            run_timeout: Duration::from_secs(3600),
        })
        .collect()
}

fn t(seconds: i64) -> Timestamp {
    Timestamp::from_unix(seconds)
}

#[test]
fn failed_repeatedly_doubles_the_back_off_to_the_cap_and_resets() {
    // Arrange
    let r = repos(&["a"]);
    let mut s = Schedule::new(PAUSE);
    let mut expected = PAUSE;

    // Act & Assert
    for _ in 0..12 {
        s.failed("a", t(0));
        s.visited("a", t(0));
        let wait = expected.max(PAUSE).min(MAX_BACKOFF);
        assert_eq!(s.next(&r, t(0)), Next::SleepUntil(t(0).plus(wait)));
        expected *= 2;
    }
    s.succeeded("a");
    assert_eq!(s.next(&r, t(0)), Next::SleepUntil(t(300)));
}

#[test]
fn next_at_start_visits_in_roster_order() {
    // Arrange
    let s = Schedule::new(PAUSE);

    // Act
    let next = s.next(&repos(&["a", "b"]), t(0));

    // Assert
    assert_eq!(next, Next::Visit(0));
}

#[test]
fn next_with_several_due_picks_the_longest_waiting() {
    // Arrange
    let r = repos(&["a", "b", "c"]);
    let mut s = Schedule::new(PAUSE);
    s.visited("c", t(0));
    s.visited("b", t(100));
    s.visited("a", t(200));

    // Act
    let next = s.next(&r, t(10_000));

    // Assert
    assert_eq!(next, Next::Visit(2));
}

#[test]
fn next_within_the_pause_skips_a_visited_repository() {
    // Arrange
    let r = repos(&["a", "b"]);
    let mut s = Schedule::new(PAUSE);

    // Act & Assert
    s.visited("a", t(0));
    assert_eq!(s.next(&r, t(1)), Next::Visit(1));
    s.visited("b", t(10));
    assert_eq!(s.next(&r, t(20)), Next::SleepUntil(t(300)));
    assert_eq!(s.next(&r, t(300)), Next::Visit(0));
}

#[test]
fn tool_failure_counts_per_commit() {
    // Arrange
    let h1 = CommitHash::parse(&"1".repeat(40)).unwrap();
    let h2 = CommitHash::parse(&"2".repeat(40)).unwrap();
    let mut s = Schedule::new(PAUSE);

    // Act & Assert
    assert_eq!(s.tool_failure("a", &h1), 1);
    assert_eq!(s.tool_failure("a", &h1), 2);
    assert_eq!(s.tool_failure("a", &h2), 1);
    s.clear_tool_failures("a");
    assert_eq!(s.tool_failure("a", &h2), 1);
}

// What a missing dependency says is not about the commit, so it waits however
// often it happens, and is not counted as the tool failing.
#[test]
fn unpublished_of_a_missing_dependency_always_backs_off_and_counts_nothing() {
    // Arrange
    let mut schedule = Schedule::new(PAUSE);
    let missing = RunOutcome::DependencyMissing {
        reason: "failed to get `dependency`".to_string(),
    };

    // Act
    let steps: Vec<Option<RoundStep>> = (0..4)
        .map(|_| schedule.unpublished("a", &head('a'), &missing, t(0)))
        .collect();
    let counted = schedule.tool_failure("a", &head('a'));

    // Assert
    let backed_off = Some(RoundStep::BackedOff {
        reason: "failed to get `dependency`".to_string(),
    });
    assert_eq!(steps, vec![backed_off; 4]);
    assert_eq!(counted, 1);
}

#[test]
fn unpublished_of_a_missing_toolchain_skips_and_clears_the_back_off() {
    // Arrange
    let mut schedule = Schedule::new(PAUSE);
    let now = t(0);
    schedule.failed("a", now);
    let missing = RunOutcome::ToolchainMissing {
        message: "toolchain is not installed".to_string(),
    };

    // Act
    let step = schedule.unpublished("a", &head('a'), &missing, now);

    // Assert
    assert_eq!(
        step,
        Some(RoundStep::Skipped {
            reason: SkipReason::ToolchainMissing {
                message: "toolchain is not installed".to_string()
            }
        })
    );
    assert_eq!(schedule.next(&repos(&["a"]), now), Next::Visit(0));
}

// The third on one commit is for publishing, and adds no back-off of its own.
#[test]
fn unpublished_of_a_tool_failure_backs_off_until_the_third_on_a_commit() {
    // Arrange
    let mut schedule = Schedule::new(PAUSE);
    let failed = RunOutcome::ToolFailed {
        reason: "exited with 70".to_string(),
        log_tail: String::new(),
    };

    // Act
    let steps: Vec<Option<RoundStep>> = ['a', 'a', 'a', 'b']
        .map(|commit| schedule.unpublished("a", &head(commit), &failed, t(0)))
        .to_vec();

    // Assert
    let backed_off = Some(RoundStep::BackedOff {
        reason: "exited with 70".to_string(),
    });
    assert_eq!(
        steps,
        [backed_off.clone(), backed_off.clone(), None, backed_off]
    );
}

#[test]
fn unpublished_of_what_is_to_be_published_is_none() {
    // Arrange
    let mut schedule = Schedule::new(PAUSE);
    let now = t(0);
    let outcomes = [
        RunOutcome::BaselineFailed {
            log_tail: String::new(),
        },
        RunOutcome::Completed {
            counts: MutantCounts::default(),
            missed: vec![],
            timed_out: vec![],
            test_timeout_seconds: None,
        },
    ];

    // Act
    let steps = outcomes.map(|outcome| schedule.unpublished("a", &head('a'), &outcome, now));

    // Assert
    assert_eq!(steps, [None, None]);
    assert_eq!(schedule.next(&repos(&["a"]), now), Next::Visit(0));
}

#[test]
fn unreachable_waits_the_cap_and_is_news_once() {
    // Arrange
    let r = repos(&["a"]);
    let mut s = Schedule::new(PAUSE);

    // Act & Assert
    assert!(s.unreachable("a", t(0)));
    assert!(!s.unreachable("a", t(0)));
    assert!(s.is_unreachable("a"));
    assert_eq!(s.next(&r, t(0)), Next::SleepUntil(t(0).plus(MAX_BACKOFF)));
    s.succeeded("a");
    assert!(!s.is_unreachable("a"));
}

#[test]
fn unreadable_waits_the_cap_and_is_news_once() {
    // Arrange
    let r = repos(&["a"]);
    let mut s = Schedule::new(PAUSE);

    // Act & Assert
    assert!(s.unreadable("a", t(0)));
    assert!(!s.unreadable("a", t(0)));
    assert!(s.is_unreadable("a"));
    assert_eq!(s.next(&r, t(0)), Next::SleepUntil(t(0).plus(MAX_BACKOFF)));
    s.succeeded("a");
    assert!(!s.is_unreadable("a"));
}
