//! Chapter 8: Traits and generics.
//!
//! A `Scheduler` trait with two implementations, standard traits for `Card`
//! and `Rating`, and a couple of generic helpers.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub front: String,
    pub back: String,
}

impl Card {
    pub fn new(front: &str, back: &str) -> Card {
        Card {
            front: front.to_string(),
            back: back.to_string(),
        }
    }
}

/// Printing a card with `{}` shows `front  ->  back`.
impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // ✂ use write!(f, ...)
        write!(f, "{}  ->  {}", self.front, self.back)
        // ✂ end
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rating {
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, PartialEq)]
pub struct BadKey(pub char);

/// '1' to '4' become ratings; anything else is an error.
impl TryFrom<char> for Rating {
    type Error = BadKey;

    fn try_from(key: char) -> Result<Rating, BadKey> {
        // ✂ match on the key
        match key {
            '1' => Ok(Rating::Again),
            '2' => Ok(Rating::Hard),
            '3' => Ok(Rating::Good),
            '4' => Ok(Rating::Easy),
            other => Err(BadKey(other)),
        }
        // ✂ end
    }
}

/// What a scheduler remembers about a card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    /// The interval, in days, that the scheduler settled on.
    pub stability: f64,
    pub difficulty: f64,
}

pub trait Scheduler {
    fn name(&self) -> &'static str;

    /// The new memory after a review. `None` means "first time seen".
    fn review(&self, memory: Option<Memory>, rating: Rating) -> Memory;

    /// Whole days until the next review.
    fn interval_days(&self, memory: Memory) -> u32 {
        // A default method: implementors get this unless they write their own.
        memory.stability.round().max(1.0) as u32
    }
}

/// The simplest possible scheduler: always the same gap. (Done for you, as
/// an example of implementing the trait.)
pub struct Fixed(pub u32);

impl Scheduler for Fixed {
    fn name(&self) -> &'static str {
        "fixed"
    }

    fn review(&self, _memory: Option<Memory>, _rating: Rating) -> Memory {
        Memory {
            stability: f64::from(self.0),
            difficulty: 5.0,
        }
    }
}

/// The interval of each Leitner box, in days.
pub const BOXES: [u32; 7] = [1, 2, 4, 8, 16, 32, 64];

/// The Leitner system. Good moves a card up one box, Easy up two, Hard
/// stays, Again goes back to the first box. A new card starts in the first
/// box (or the second, if Easy). It can never go past the last box.
pub struct Leitner;

impl Leitner {
    /// Which box a memory is in: the first whose interval is at least the
    /// memory's stability.
    pub fn box_of(memory: Memory) -> usize {
        BOXES
            .iter()
            .position(|&days| f64::from(days) >= memory.stability)
            .unwrap_or(BOXES.len() - 1)
    }
}

impl Scheduler for Leitner {
    fn name(&self) -> &'static str {
        "leitner"
    }

    fn review(&self, memory: Option<Memory>, rating: Rating) -> Memory {
        // ✂ work out the next box with a match on (current box, rating)
        let current = memory.map(Leitner::box_of);
        let next = match (current, rating) {
            (_, Rating::Again) => 0,
            (None, Rating::Hard | Rating::Good) => 0,
            (None, Rating::Easy) => 1,
            (Some(b), Rating::Hard) => b,
            (Some(b), Rating::Good) => b + 1,
            (Some(b), Rating::Easy) => b + 2,
        }
        .min(BOXES.len() - 1);
        Memory {
            stability: f64::from(BOXES[next]),
            difficulty: 5.0,
        }
        // ✂ end
    }
}

/// Review one card with each rating in turn and collect the intervals.
/// Takes a trait object, so it works with any scheduler.
pub fn simulate(scheduler: &dyn Scheduler, ratings: &[Rating]) -> Vec<u32> {
    // ✂ keep an Option<Memory>, update it each time, push interval_days
    let mut memory = None;
    let mut intervals = Vec::new();
    for &rating in ratings {
        let m = scheduler.review(memory, rating);
        intervals.push(scheduler.interval_days(m));
        memory = Some(m);
    }
    intervals
    // ✂ end
}

/// The item that appears most often, or `None` for an empty slice. Works
/// for any type that can be hashed, compared and copied.
pub fn most_common<T: Eq + Hash + Copy>(items: &[T]) -> Option<T> {
    // ✂ count into a HashMap, then max_by_key
    let mut counts = HashMap::new();
    for &item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|&(_, n)| n)
        .map(|(item, _)| item)
    // ✂ end
}

/// Print anything displayable as a numbered list, one per line.
pub fn numbered<T: fmt::Display>(items: &[T]) -> String {
    // ✂ enumerate, then format each line and collect into a String
    items
        .iter()
        .enumerate()
        .map(|(i, item)| format!("{}. {item}\n", i + 1))
        .collect()
    // ✂ end
}

#[cfg(test)]
mod tests {
    use super::*;
    use Rating::*;

    #[test]
    fn display() {
        assert_eq!(Card::new("hola", "hello").to_string(), "hola  ->  hello");
    }

    #[test]
    fn keys() {
        assert_eq!(Rating::try_from('3'), Ok(Good));
        assert_eq!(Rating::try_from('x'), Err(BadKey('x')));
        // TryFrom gives you try_into for free.
        let r: Result<Rating, _> = '1'.try_into();
        assert_eq!(r, Ok(Again));
    }

    #[test]
    fn fixed_uses_the_default_method() {
        assert_eq!(simulate(&Fixed(3), &[Good, Again]), [3, 3]);
    }

    #[test]
    fn leitner() {
        assert_eq!(
            simulate(&Leitner, &[Good, Good, Good, Hard, Easy]),
            [1, 2, 4, 4, 16]
        );
        assert_eq!(simulate(&Leitner, &[Easy, Good, Again, Good]), [2, 4, 1, 2]);
        assert_eq!(*simulate(&Leitner, &[Easy; 10]).last().unwrap(), 64);
    }

    #[test]
    fn trait_objects_in_a_vec() {
        let all: Vec<Box<dyn Scheduler>> = vec![Box::new(Fixed(1)), Box::new(Leitner)];
        let names: Vec<&str> = all.iter().map(|s| s.name()).collect();
        assert_eq!(names, ["fixed", "leitner"]);
    }

    #[test]
    fn generics() {
        assert_eq!(most_common(&[Good, Again, Good, Easy]), Some(Good));
        assert_eq!(most_common(&["a", "b", "b"]), Some("b"));
        assert_eq!(most_common::<u8>(&[]), None);
        assert_eq!(
            numbered(&[Good, Easy].map(|r| format!("{r:?}"))),
            "1. Good\n2. Easy\n"
        );
        assert_eq!(numbered(&[Card::new("a", "b")]), "1. a  ->  b\n");
    }
}
