//! Chapter 9: Time.
//!
//! Durations, timestamps and an injectable clock, then the FSRS scheduler,
//! which needs to know how long it has been since the last review.

use std::cell::Cell;

use jiff::{SignedDuration, Timestamp};

pub const SECONDS_PER_DAY: f64 = 86_400.0;

// ---- time -------------------------------------------------------------

/// Days from `from` to `to`, as a fraction. Negative if `to` is earlier.
pub fn days_between(from: Timestamp, to: Timestamp) -> f64 {
    // ✂ to.duration_since(from), then as_secs_f64()
    to.duration_since(from).as_secs_f64() / SECONDS_PER_DAY
    // ✂ end
}

/// `at` plus a whole number of days.
pub fn add_days(at: Timestamp, days: i64) -> Timestamp {
    // ✂ add a SignedDuration
    at + SignedDuration::from_hours(24 * days)
    // ✂ end
}

pub trait Clock {
    fn now(&self) -> Timestamp;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

/// A clock for tests. `now` takes `&self`, so moving the clock needs
/// interior mutability: a `Cell`.
pub struct FixedClock(Cell<Timestamp>);

impl FixedClock {
    pub fn new(at: Timestamp) -> FixedClock {
        FixedClock(Cell::new(at))
    }

    pub fn advance_days(&self, days: i64) {
        // ✂ get, add_days, set
        self.0.set(add_days(self.0.get(), days));
        // ✂ end
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        self.0.get()
    }
}

// ---- FSRS ---------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl Rating {
    pub fn grade(self) -> f64 {
        f64::from(self as u8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub stability: f64,
    pub difficulty: f64,
}

pub const WEIGHTS: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925,
    1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];
pub const DECAY: f64 = -0.5;
pub const FACTOR: f64 = 19.0 / 81.0;
const W: [f64; 19] = WEIGHTS;

/// R(t, S) = (1 + FACTOR * t / S) ^ DECAY
pub fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    // ✂ powf
    (1.0 + FACTOR * elapsed_days / stability).powf(DECAY)
    // ✂ end
}

/// S0(G) = w[G - 1], at least 0.1
pub fn initial_stability(rating: Rating) -> f64 {
    W[rating as usize - 1].max(0.1)
}

/// D0(G) = w4 - e^(w5 * (G - 1)) + 1, clamped to 1..=10
pub fn initial_difficulty(rating: Rating) -> f64 {
    // ✂ exp() and clamp()
    (W[4] - (W[5] * (rating.grade() - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
    // ✂ end
}

/// D' = D - w6 * (G - 3) * (10 - D) / 9, then mean reversion towards D0(Easy)
/// by a factor w7, clamped to 1..=10.
pub fn next_difficulty(difficulty: f64, rating: Rating) -> f64 {
    // ✂ three steps: delta, damped, reverted
    let delta = -W[6] * (rating.grade() - 3.0);
    let damped = difficulty + delta * (10.0 - difficulty) / 9.0;
    let reverted = W[7] * initial_difficulty(Rating::Easy) + (1.0 - W[7]) * damped;
    reverted.clamp(1.0, 10.0)
    // ✂ end
}

pub fn recall_stability(m: Memory, r: f64, rating: Rating) -> f64 {
    let hard = if rating == Rating::Hard { W[15] } else { 1.0 };
    let easy = if rating == Rating::Easy { W[16] } else { 1.0 };
    m.stability
        * (1.0
            + W[8].exp()
                * (11.0 - m.difficulty)
                * m.stability.powf(-W[9])
                * (((1.0 - r) * W[10]).exp() - 1.0)
                * hard
                * easy)
}

pub fn forget_stability(m: Memory, r: f64) -> f64 {
    let long_term = W[11]
        * m.difficulty.powf(-W[12])
        * ((m.stability + 1.0).powf(W[13]) - 1.0)
        * ((1.0 - r) * W[14]).exp();
    long_term.min(m.stability / (W[17] * W[18]).exp())
}

pub fn short_term_stability(stability: f64, rating: Rating) -> f64 {
    stability * (W[17] * (rating.grade() - 3.0 + W[18])).exp()
}

/// One FSRS review. A first review uses the initial formulas; a review
/// less than a whole day after the last uses short-term stability; anything
/// else uses recall or forget stability depending on the rating. Elapsed
/// time is counted in whole days (floor).
pub fn fsrs_review(memory: Option<Memory>, elapsed_days: f64, rating: Rating) -> Memory {
    // ✂ a let-else for a first review, then the two cases
    let Some(m) = memory else {
        return Memory {
            stability: initial_stability(rating),
            difficulty: initial_difficulty(rating),
        };
    };
    let days = elapsed_days.max(0.0).floor();
    let stability = if days < 1.0 {
        short_term_stability(m.stability, rating)
    } else {
        let r = retrievability(days, m.stability);
        match rating {
            Rating::Again => forget_stability(m, r),
            _ => recall_stability(m, r, rating),
        }
    };
    Memory {
        stability,
        difficulty: next_difficulty(m.difficulty, rating),
    }
    // ✂ end
}

/// At 90% desired retention the interval is the stability, rounded, and at
/// least one day.
pub fn interval_days(memory: Memory) -> u32 {
    (memory.stability.round() as u32).max(1)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviewState {
    pub memory: Memory,
    pub last_review: Timestamp,
    pub due: Timestamp,
}

/// Review a card at `now`: work out the elapsed days from the previous
/// state, run FSRS, and set the due date.
pub fn review(previous: Option<&ReviewState>, rating: Rating, now: Timestamp) -> ReviewState {
    // ✂ elapsed via days_between, then fsrs_review, interval_days and add_days
    let elapsed = previous.map_or(0.0, |p| days_between(p.last_review, now));
    let memory = fsrs_review(previous.map(|p| p.memory), elapsed, rating);
    ReviewState {
        memory,
        last_review: now,
        due: add_days(now, i64::from(interval_days(memory))),
    }
    // ✂ end
}

#[cfg(test)]
mod tests {
    use super::*;
    use Rating::*;

    fn t0() -> Timestamp {
        "2026-01-01T09:00:00Z".parse().unwrap()
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn days() {
        assert_eq!(days_between(t0(), add_days(t0(), 3)), 3.0);
        assert_eq!(days_between(add_days(t0(), 1), t0()), -1.0);
        let evening: Timestamp = "2026-01-01T21:00:00Z".parse().unwrap();
        assert_eq!(days_between(t0(), evening), 0.5);
    }

    #[test]
    fn clocks() {
        let clock = FixedClock::new(t0());
        clock.advance_days(2);
        clock.advance_days(1);
        assert_eq!(clock.now(), add_days(t0(), 3));
        assert!(SystemClock.now() > t0());
    }

    #[test]
    fn formulas() {
        assert!(close(retrievability(10.0, 10.0), 0.9));
        assert!(close(retrievability(0.0, 3.0), 1.0));
        assert!(close(initial_difficulty(Again), 7.1949));
        assert!(close(
            initial_difficulty(Good),
            7.1949 - 1.069_f64.exp() + 1.0
        ));
        assert!(initial_difficulty(Easy) < initial_difficulty(Hard));
        // Again makes a card harder, Easy makes it easier.
        assert!(next_difficulty(5.0, Again) > 5.0);
        assert!(next_difficulty(5.0, Easy) < 5.0);
        assert!(next_difficulty(10.0, Again) <= 10.0);
    }

    /// Intervals from the reference implementation, py-fsrs 5.1.3.
    #[test]
    fn matches_the_reference() {
        let cases: [(&[Rating], &[u32]); 3] = [
            (&[Good, Good, Good, Good], &[3, 11, 35, 101]),
            (&[Good, Good, Again, Good, Good], &[3, 11, 2, 6, 16]),
            (&[Easy, Hard, Easy], &[16, 26, 203]),
        ];
        for (ratings, expected) in cases {
            let clock = FixedClock::new(t0());
            let mut state: Option<ReviewState> = None;
            let mut got = Vec::new();
            for &rating in ratings {
                let next = review(state.as_ref(), rating, clock.now());
                let days = days_between(next.last_review, next.due).round() as i64;
                got.push(days as u32);
                clock.advance_days(days);
                state = Some(next);
            }
            assert_eq!(got, expected, "ratings {ratings:?}");
        }
    }

    #[test]
    fn same_day_reviews() {
        let first = review(None, Again, t0());
        let again = review(Some(&first), Good, t0() + SignedDuration::from_mins(10));
        assert!(again.memory.stability > first.memory.stability);
    }
}
