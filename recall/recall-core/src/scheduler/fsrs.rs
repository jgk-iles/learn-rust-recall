//! FSRS, the Free Spaced Repetition Scheduler, version 5.
//!
//! FSRS models each card's memory with two numbers. **Stability** is how many
//! days it takes for the chance of recalling the card to fall to 90%.
//! **Difficulty**, from 1 to 10, is how hard the card is to make stick. Each
//! review updates both, using 19 weights fitted to millions of real reviews.
//!
//! This is the scheduler's core formulas, matching the reference Python
//! implementation (`py-fsrs` 5.x) with no learning steps and no fuzz.

use super::{Memory, Scheduler};
use crate::card::Rating;

/// The default FSRS-5 weights.
pub const DEFAULT_WEIGHTS: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925,
    1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];

/// How quickly recall decays. Together with [`FACTOR`] this makes the
/// chance of recall exactly 90% when `elapsed_days == stability`.
pub const DECAY: f64 = -0.5;
pub const FACTOR: f64 = 19.0 / 81.0;

#[derive(Debug, Clone)]
pub struct Fsrs {
    pub weights: [f64; 19],
    /// The chance of recall to schedule for: 0.9 means "show me the card
    /// when I am 90% likely to still remember it".
    pub desired_retention: f64,
    pub maximum_interval: u32,
}

impl Default for Fsrs {
    fn default() -> Fsrs {
        Fsrs {
            weights: DEFAULT_WEIGHTS,
            desired_retention: 0.9,
            maximum_interval: 36_500,
        }
    }
}

/// The chance of recalling a card `elapsed_days` after a review.
pub fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    (1.0 + FACTOR * elapsed_days / stability).powf(DECAY)
}

impl Fsrs {
    fn w(&self, i: usize) -> f64 {
        self.weights[i]
    }

    pub fn initial_stability(&self, rating: Rating) -> f64 {
        self.w(rating.grade() as usize - 1).max(0.1)
    }

    pub fn initial_difficulty(&self, rating: Rating) -> f64 {
        let g = f64::from(rating.grade());
        clamp_difficulty(self.w(4) - (self.w(5) * (g - 1.0)).exp() + 1.0)
    }

    pub fn next_difficulty(&self, difficulty: f64, rating: Rating) -> f64 {
        let g = f64::from(rating.grade());
        let delta = -self.w(6) * (g - 3.0);
        // Linear damping: changes shrink as difficulty approaches 10.
        let damped = difficulty + delta * (10.0 - difficulty) / 9.0;
        // Mean reversion: drift a little towards the difficulty of an Easy card.
        let target = self.initial_difficulty(Rating::Easy);
        clamp_difficulty(self.w(7) * target + (1.0 - self.w(7)) * damped)
    }

    /// Stability after a successful review (Hard, Good or Easy).
    pub fn recall_stability(&self, m: Memory, r: f64, rating: Rating) -> f64 {
        let hard_penalty = if rating == Rating::Hard {
            self.w(15)
        } else {
            1.0
        };
        let easy_bonus = if rating == Rating::Easy {
            self.w(16)
        } else {
            1.0
        };
        m.stability
            * (1.0
                + self.w(8).exp()
                    * (11.0 - m.difficulty)
                    * m.stability.powf(-self.w(9))
                    * (((1.0 - r) * self.w(10)).exp() - 1.0)
                    * hard_penalty
                    * easy_bonus)
    }

    /// Stability after a lapse (Again). Never more than before.
    pub fn forget_stability(&self, m: Memory, r: f64) -> f64 {
        let long_term = self.w(11)
            * m.difficulty.powf(-self.w(12))
            * ((m.stability + 1.0).powf(self.w(13)) - 1.0)
            * ((1.0 - r) * self.w(14)).exp();
        let short_term = m.stability / (self.w(17) * self.w(18)).exp();
        long_term.min(short_term)
    }

    /// Stability after a second review on the same day.
    pub fn short_term_stability(&self, stability: f64, rating: Rating) -> f64 {
        let g = f64::from(rating.grade());
        stability * (self.w(17) * (g - 3.0 + self.w(18))).exp()
    }
}

fn clamp_difficulty(d: f64) -> f64 {
    d.clamp(1.0, 10.0)
}

impl Scheduler for Fsrs {
    fn name(&self) -> &'static str {
        "fsrs"
    }

    fn review(&self, memory: Option<Memory>, elapsed_days: f64, rating: Rating) -> Memory {
        let Some(m) = memory else {
            return Memory {
                stability: self.initial_stability(rating),
                difficulty: self.initial_difficulty(rating),
            };
        };
        // FSRS counts whole days since the last review.
        let days = elapsed_days.max(0.0).floor();
        let stability = if days < 1.0 {
            self.short_term_stability(m.stability, rating)
        } else {
            let r = retrievability(days, m.stability);
            match rating {
                Rating::Again => self.forget_stability(m, r),
                _ => self.recall_stability(m, r, rating),
            }
        };
        Memory {
            stability,
            difficulty: self.next_difficulty(m.difficulty, rating),
        }
    }

    fn interval_days(&self, memory: Memory) -> u32 {
        let days = memory.stability / FACTOR * (self.desired_retention.powf(1.0 / DECAY) - 1.0);
        (days.round() as u32).clamp(1, self.maximum_interval)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Rating::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn ninety_percent_at_stability() {
        assert!(close(retrievability(10.0, 10.0), 0.9));
        assert!(close(retrievability(0.0, 10.0), 1.0));
        assert!(retrievability(30.0, 10.0) < retrievability(20.0, 10.0));
    }

    #[test]
    fn first_reviews() {
        let f = Fsrs::default();
        assert!(close(f.initial_stability(Good), 3.173));
        assert!(close(f.initial_difficulty(Again), 7.1949));
        assert!(f.initial_difficulty(Easy) < f.initial_difficulty(Hard));
    }

    #[test]
    fn interval_equals_stability_at_ninety_percent() {
        let f = Fsrs::default();
        let m = Memory {
            stability: 12.4,
            difficulty: 5.0,
        };
        assert_eq!(f.interval_days(m), 12);
    }

    /// Intervals from py-fsrs 5.1.3 (no learning steps, no fuzz), reviewing
    /// each card exactly when it falls due.
    #[test]
    fn matches_the_reference() {
        let f = Fsrs::default();
        let cases: [(&[Rating], &[u32]); 3] = [
            (&[Good, Good, Good, Good], &REFERENCE_GOOD),
            (&[Good, Good, Again, Good, Good], &REFERENCE_LAPSE),
            (&[Easy, Hard, Easy], &REFERENCE_MIXED),
        ];
        for (ratings, expected) in cases {
            let mut memory = None;
            let mut elapsed = 0.0;
            let mut got = Vec::new();
            for &rating in ratings {
                let m = f.review(memory, elapsed, rating);
                let interval = f.interval_days(m);
                got.push(interval);
                memory = Some(m);
                elapsed = f64::from(interval);
            }
            assert_eq!(got, expected, "ratings {ratings:?}");
        }
    }

    const REFERENCE_GOOD: [u32; 4] = [3, 11, 35, 101];
    const REFERENCE_LAPSE: [u32; 5] = [3, 11, 2, 6, 16];
    const REFERENCE_MIXED: [u32; 3] = [16, 26, 203];
}
