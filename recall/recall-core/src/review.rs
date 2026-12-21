//! Time: when a card was reviewed, and when it is due.

use std::cell::Cell;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::card::Rating;
use crate::scheduler::{Memory, Scheduler};

const SECONDS_PER_DAY: f64 = 86_400.0;

/// Where the current time comes from. Code that needs "now" takes a
/// `&dyn Clock` instead of asking the system, so tests can pick the time.
pub trait Clock {
    fn now(&self) -> Timestamp;
}

/// The real clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

/// A clock that only moves when you tell it to.
#[derive(Debug)]
pub struct FixedClock(Cell<Timestamp>);

impl FixedClock {
    pub fn new(at: Timestamp) -> FixedClock {
        FixedClock(Cell::new(at))
    }

    pub fn advance_days(&self, days: i64) {
        self.0.set(add_days(self.0.get(), days));
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        self.0.get()
    }
}

/// Everything Recall knows about a card's reviews.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ReviewState {
    pub memory: Memory,
    pub last_review: Timestamp,
    pub due: Timestamp,
    pub reps: u32,
    pub lapses: u32,
}

impl ReviewState {
    pub fn is_due(&self, now: Timestamp) -> bool {
        self.due <= now
    }
}

/// Days from `from` to `to`, as a fraction. Negative if `to` is earlier.
pub fn days_between(from: Timestamp, to: Timestamp) -> f64 {
    to.duration_since(from).as_secs_f64() / SECONDS_PER_DAY
}

pub fn add_days(at: Timestamp, days: i64) -> Timestamp {
    at + SignedDuration::from_hours(24 * days)
}

/// Review a card at `now`, returning its new state.
pub fn review(
    scheduler: &dyn Scheduler,
    previous: Option<&ReviewState>,
    rating: Rating,
    now: Timestamp,
) -> ReviewState {
    let elapsed = previous.map_or(0.0, |p| days_between(p.last_review, now));
    let memory = scheduler.review(previous.map(|p| p.memory), elapsed, rating);
    let interval = scheduler.interval_days(memory);
    let lapsed = previous.is_some() && rating == Rating::Again;
    ReviewState {
        memory,
        last_review: now,
        due: add_days(now, i64::from(interval)),
        reps: previous.map_or(0, |p| p.reps) + 1,
        lapses: previous.map_or(0, |p| p.lapses) + u32::from(lapsed),
    }
}

/// A short, human description of when a card is due: `new`, `now`, `in 3d`.
pub fn describe_due(state: Option<&ReviewState>, now: Timestamp) -> String {
    match state {
        None => "new".to_string(),
        Some(s) if s.is_due(now) => "now".to_string(),
        Some(s) => {
            let days = days_between(now, s.due);
            let hours = (days * 24.0).ceil() as i64;
            if hours < 24 {
                format!("in {hours}h")
            } else {
                format!("in {}d", days.ceil() as i64)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scheduler::{Fsrs, Leitner};

    fn start() -> Timestamp {
        "2026-01-01T09:00:00Z".parse().unwrap()
    }

    #[test]
    fn counts_days() {
        let t = start();
        assert_eq!(days_between(t, add_days(t, 3)), 3.0);
        assert_eq!(days_between(add_days(t, 1), t), -1.0);
        let noon: Timestamp = "2026-01-01T21:00:00Z".parse().unwrap();
        assert_eq!(days_between(t, noon), 0.5);
    }

    #[test]
    fn a_clock_you_control() {
        let clock = FixedClock::new(start());
        clock.advance_days(2);
        assert_eq!(clock.now(), add_days(start(), 2));
    }

    #[test]
    fn due_dates_follow_the_scheduler() {
        let clock = FixedClock::new(start());
        let first = review(&Leitner, None, Rating::Good, clock.now());
        assert_eq!(first.due, add_days(start(), 1));
        assert!(!first.is_due(clock.now()));

        clock.advance_days(1);
        assert!(first.is_due(clock.now()));
        let second = review(&Leitner, Some(&first), Rating::Again, clock.now());
        assert_eq!((second.reps, second.lapses), (2, 1));
    }

    #[test]
    fn fsrs_uses_the_elapsed_time() {
        let fsrs = Fsrs::default();
        let first = review(&fsrs, None, Rating::Good, start());
        // Reviewing on time and reviewing very late give different results.
        let on_time = review(&fsrs, Some(&first), Rating::Good, first.due);
        let late = review(&fsrs, Some(&first), Rating::Good, add_days(first.due, 30));
        assert!(late.memory.stability > on_time.memory.stability);
    }

    #[test]
    fn describes() {
        let t = start();
        let state = review(&Leitner, None, Rating::Easy, t);
        assert_eq!(describe_due(None, t), "new");
        assert_eq!(describe_due(Some(&state), t), "in 2d");
        assert_eq!(describe_due(Some(&state), add_days(t, 2)), "now");
        let soon = t + SignedDuration::from_mins(90);
        assert_eq!(describe_due(Some(&state), add_days(soon, 1)), "in 23h");
    }
}
