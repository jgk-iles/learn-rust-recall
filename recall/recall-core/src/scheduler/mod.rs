//! Schedulers decide when you next see a card.
//!
//! A scheduler is pure arithmetic on days: given what it remembered about a
//! card, how long ago it was last reviewed and how well you did, it returns
//! the new memory and an interval. Dates and clocks live in
//! [`crate::review`], so these stay easy to test.

mod fsrs;
mod leitner;

use serde::{Deserialize, Serialize};

pub use fsrs::Fsrs;
pub use leitner::Leitner;

use crate::card::Rating;

/// What a scheduler remembers about one card.
///
/// Every scheduler reads and writes the same two numbers, which is what lets
/// you switch schedulers on a deck you have already studied.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    /// How many days until the chance of remembering drops to 90%.
    /// Leitner uses it as the plain interval.
    pub stability: f64,
    /// How hard the card is, from 1 (easy) to 10 (hard). Leitner ignores it.
    pub difficulty: f64,
}

pub trait Scheduler {
    /// A short name for menus and logs.
    fn name(&self) -> &'static str;

    /// The new memory after a review. `memory` is `None` the first time a
    /// card is seen; `elapsed_days` is the time since the previous review.
    fn review(&self, memory: Option<Memory>, elapsed_days: f64, rating: Rating) -> Memory;

    /// Whole days until the next review, at least 1.
    fn interval_days(&self, memory: Memory) -> u32;
}

/// The schedulers Recall ships with, by name.
pub fn by_name(name: &str) -> Option<Box<dyn Scheduler>> {
    match name {
        "leitner" => Some(Box::new(Leitner)),
        "fsrs" => Some(Box::new(Fsrs::default())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_name() {
        assert_eq!(by_name("fsrs").unwrap().name(), "fsrs");
        assert_eq!(by_name("leitner").unwrap().name(), "leitner");
        assert!(by_name("sm2").is_none());
    }

    #[test]
    fn schedulers_are_interchangeable() {
        let all: Vec<Box<dyn Scheduler>> = vec![Box::new(Leitner), Box::new(Fsrs::default())];
        for s in &all {
            let first = s.review(None, 0.0, Rating::Good);
            let second = s.review(Some(first), s.interval_days(first) as f64, Rating::Good);
            assert!(
                s.interval_days(second) > s.interval_days(first),
                "{} should space out a card you keep remembering",
                s.name()
            );
        }
    }
}
